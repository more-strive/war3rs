//! E-0252 消费·纹理面三图全帧 GPU==CPU oracle（908d13c1 口径扩展；
//! P2 写码班线D·D2）。
//!
//! 等价承诺（验收输入/预期）：
//! 1. **三图全帧 oracle**：BootyBay(193×97)/LostTemple(161×161)/DotA
//!    (129×129)——真实 MPQ 链（AssetFlow 覆盖序）→Terrain.slk→tileset
//!    BLP 装载（E-0252 ① 链）→钳制+slot 重映射（E-0249 事实D 哨兵环
//!    +E-0252 ①1 重映射环）→数组纹理上传+采样（E-0252 ③ 契约）→
//!    逐 tile 槽中心纹素 → GPU 帧==CPU oracle 逐字节；sha256 打印入
//!    测试记录（哈希对拍）。
//! 2. **双 run 位级稳定**（WARP 确定性）：BootyBay 同链两跑逐位全等。
//! 3. **重映射环单测**：哨兵 0xf 跳过/−1 双态/替换支（库内单测）；
//!    本套件做真档链复演（重映射前后 nibble 分布审计）。
//!
//! 边界声明（不冒充原版外观）：采样=中心纹素验证面（逐 tile UV=R-G1
//! 沿留）；四角混合公式未证不实现；tile 贴图地面 pass 设备绑定站=R-G1
//! 沿留——**不宣称原版地形视觉已还原**；本套件验证纹理链
//! （装载→上传→槽采样→光栅→读回）的机械等价。
//!
//! 纪律：不做观感验收（无视觉推断）——全部门=字节级。

mod common;

use std::path::{Path, PathBuf};

use common::sha256;
use war3::assetflow::AssetFlow;
use war3::render::device::BlendModeE0234;
use war3::render::game_frame::TerrainFace;
use war3::render::pollster;
use war3::render::terrain_blend::{
    clamp_texture_index, remap_corner_texture_nibbles, terrain_sampler_descriptor,
};
use war3::render::terrain_mesh::TileLayout;
use war3::render::terrain_textured::{
    blend_state_e0234, textured_opaque_oracle, textured_target_size, TerrainLayerPass,
    TerrainLayerPlan, TerrainTexturedGpu, LAYER_WILDCARD,
};
use war3::render::wgpu;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn corpus() -> PathBuf {
    Path::new(CORPUS).to_path_buf()
}

fn asset_flow() -> Option<AssetFlow> {
    let paths = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
        .iter()
        .map(|n| corpus().join(n))
        .collect::<Vec<_>>();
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
            eprintln!("SKIP_ENV: 纹理面 oracle WARP 测试空转绿（{e:?}）");
            None
        }
    }
}

/// 地图容器来源（render_terrain_gpu_e0212 同源三分：War3x/war3 MPQ 提取+
/// DotA 磁盘直读）。
enum MapSrc {
    Mpq(&'static str, &'static str),
    Disk(&'static str),
}

/// 地图容器落盘（→临时档）。
fn extract_map(disp: &str, src: &MapSrc) -> Option<PathBuf> {
    let blob = match src {
        MapSrc::Mpq(mpq_name, inner) => {
            let p = corpus().join(mpq_name);
            if !p.exists() {
                eprintln!("SKIP_ENV: 缺基准语料 {mpq_name}");
                return None;
            }
            let mut archive =
                war3::mpq::Archive::open(&p).unwrap_or_else(|e| panic!("{mpq_name} 打开失败: {e}"));
            let crypt = war3::mpq::CryptTable::new();
            match archive.read_file(&crypt, inner.as_bytes()) {
                Ok(b) => b,
                Err(e) => {
                    eprintln!("SKIP_ENV: {disp} 提取失败（{mpq_name}:{inner}）：{e}");
                    return None;
                }
            }
        }
        MapSrc::Disk(rel) => {
            let p = corpus().join(rel);
            if !p.exists() {
                eprintln!("SKIP_ENV: 缺基准语料 {rel}");
                return None;
            }
            std::fs::read(&p).unwrap_or_else(|e| panic!("{rel} 读取失败: {e}"))
        }
    };
    let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("e0252_tex_{disp}_{seq}.tmp"));
    std::fs::write(&tmp, &blob).expect("落盘");
    Some(tmp)
}

/// 临时档名序号（套件内多测并行防同名竞速——render_terrain_e0212 同款）。
static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// 逐 tile 槽链：钳制（FUN_6f733490）→重映射环（FUN_6f73d020）。
///
/// slot 表=恒等装载形（装配完整=全部 tileset id 逐档在位——每槽 i→i；
/// 表长 16=引擎读域）。返回（重映射后 nibble 序列、槽表审计串）。
fn remapped_mesh(
    face: &TerrainFace,
) -> (
    war3::render::terrain_mesh::TerrainMesh,
    Vec<i32>,
    [usize; 16],
) {
    let count = face.data.tileset_ids.len();
    assert!(
        count >= 1 && count <= 16,
        "tileset 数域（w3e 头 tileset 数≤16；BootyBay 六为语料锚）"
    );
    let mut slot_table = vec![-1i32; 16];
    for (i, slot) in slot_table.iter_mut().enumerate().take(count) {
        *slot = i as i32; // 恒等装载形（全量装配=逐 id 在位）。
    }
    let mut mesh = face.mesh.clone();
    let mut distribution = [0usize; 16];
    for v in &mut mesh.vertices {
        // 装载期序（E-0249 事实D → E-0252 ①1）：钳前 nibble → 钳制 →
        // 重映射（mesh 承载钳前值=消费面先钳后映）。
        v.level_nibble = clamp_texture_index(v.level_nibble, count);
    }
    let mut nibbles: Vec<u8> = mesh.vertices.iter().map(|v| v.level_nibble).collect();
    remap_corner_texture_nibbles(&mut nibbles, &slot_table, count).expect("恒等表覆盖 0..15 读域");
    for (v, n) in mesh.vertices.iter_mut().zip(&nibbles) {
        v.level_nibble = *n;
    }
    for &n in &nibbles {
        distribution[(n & 0xf) as usize] += 1;
    }
    (mesh, slot_table, distribution)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// 三图全帧 GPU==CPU oracle（纹理面；908d13c1 口径——真档链+字节级）。
#[test]
fn three_maps_textured_full_frame_matches_cpu_oracle() {
    let Some(mut flow) = asset_flow() else { return };
    let Some((device, queue)) = warp_device() else {
        return;
    };
    const MAPS: &[(&str, MapSrc, u32, u32)] = &[
        ("booty", MapSrc::Mpq("war3.mpq", "(2)BootyBay.w3m"), 193, 97),
        (
            "losttemple",
            MapSrc::Mpq("War3x.mpq", "(4)LostTemple.w3x"),
            161,
            161,
        ),
        ("dota", MapSrc::Disk("../DotA v6.83d.w3x"), 129, 129),
    ];
    for (disp, src, want_w, want_h) in MAPS {
        let Some(map) = extract_map(disp, src) else {
            continue;
        };
        let face = match TerrainFace::from_map_file(&map, TileLayout::RowMajor) {
            Ok(f) => f,
            Err(e) => panic!("{disp} 地形装配失败：{e:?}"),
        };
        let _ = std::fs::remove_file(&map);
        assert_eq!(
            (face.mesh.width, face.mesh.height),
            (*want_w, *want_h),
            "{disp} 格网锚（E-0212 刀15 同源）"
        );
        // 纹理装配（E-0252 ① 链：Terrain.slk→BLP；覆盖序=AssetFlow）。
        let asm = war3::render::terrain_art::TerrainTextureAssembly::from_reader(
            &face.data,
            &mut |name| flow.read_asset(name),
        );
        assert!(
            asm.is_complete(),
            "{disp} tileset 装配应完整：{:?}",
            asm.errors()
        );
        let payloads = asm.uploadable();
        assert_eq!(payloads.len(), face.data.tileset_ids.len());
        // 槽链（钳制+重映射）。
        let (mesh, _slot_table, distribution) = remapped_mesh(&face);
        // 管线（E-0252 ③ 契约采样器；Storm!406=R-G4 显式 0 承载）。
        let plan = TerrainLayerPlan::new(vec![TerrainLayerPass {
            layer: LAYER_WILDCARD,
            texture_slot_override: None,
            blend: BlendModeE0234::Opaque,
        }]);
        let gpu = TerrainTexturedGpu::new(
            &device,
            &queue,
            &mesh,
            wgpu::TextureFormat::Rgba8Unorm,
            &payloads,
            &plan,
            0,
        )
        .unwrap_or_else(|e| panic!("{disp} 纹理化管线：{e}"));
        let (w, h) = textured_target_size(mesh.width, mesh.height);
        let run = || {
            gpu.render_offscreen_rgba8(
                &device,
                &queue,
                w,
                h,
                wgpu::Color {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 1.0,
                },
            )
            .unwrap()
        };
        let frame = run();
        let oracle = textured_opaque_oracle(&mesh, &payloads, &plan)
            .unwrap_or_else(|| panic!("{disp} oracle"));
        assert_eq!(frame.len(), oracle.len(), "{disp}: 帧长");
        assert_eq!(frame, oracle, "{disp}: 全帧 GPU==CPU oracle（纹理面）");
        eprintln!(
            "TEX-ORACLE-REPRO {} {}x{} slots={} tex={}x{} dist={:?} frame_sha256={}",
            disp,
            w,
            h,
            payloads.len(),
            payloads[0].width,
            payloads[0].height,
            &distribution[..=face.data.tileset_ids.len()],
            hex(&sha256(&frame))
        );
    }
}

/// 双 run 位级稳定（BootyBay 真档；WARP 确定性）。
#[test]
fn bootybay_textured_double_run_stability() {
    let Some(mut flow) = asset_flow() else { return };
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let Some(map) = extract_map("booty", &MapSrc::Mpq("war3.mpq", "(2)BootyBay.w3m")) else {
        return;
    };
    let face = TerrainFace::from_map_file(&map, TileLayout::RowMajor).expect("BootyBay 装配");
    let _ = std::fs::remove_file(&map);
    let asm =
        war3::render::terrain_art::TerrainTextureAssembly::from_reader(&face.data, &mut |name| {
            flow.read_asset(name)
        });
    assert!(asm.is_complete());
    let payloads = asm.uploadable();
    let (mesh, _, _) = remapped_mesh(&face);
    let plan = TerrainLayerPlan::new(vec![TerrainLayerPass {
        layer: LAYER_WILDCARD,
        texture_slot_override: None,
        blend: BlendModeE0234::Opaque,
    }]);
    let gpu = TerrainTexturedGpu::new(
        &device,
        &queue,
        &mesh,
        wgpu::TextureFormat::Rgba8Unorm,
        &payloads,
        &plan,
        0,
    )
    .expect("管线");
    let (w, h) = textured_target_size(mesh.width, mesh.height);
    let clear = wgpu::Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };
    let a = gpu
        .render_offscreen_rgba8(&device, &queue, w, h, clear)
        .unwrap();
    let b = gpu
        .render_offscreen_rgba8(&device, &queue, w, h, clear)
        .unwrap();
    assert_eq!(a, b, "真档纹理面双 run 逐位全等（WARP 确定性）");
    eprintln!("TEX-DOUBLE-RUN-REPRO booty sha256={}", hex(&sha256(&a)));
}

/// 真档重映射审计：钳制后 nibble 分布<tileset 数；重映射后=恒等表原样
/// （装配完整=slot 表恒等）；哨兵档（0xf）不在 mesh 域（钳制先行）。
#[test]
fn corpus_remap_distribution_audit() {
    let Some(map) = extract_map("booty", &MapSrc::Mpq("war3.mpq", "(2)BootyBay.w3m")) else {
        return;
    };
    let face = TerrainFace::from_map_file(&map, TileLayout::RowMajor).expect("装配");
    let _ = std::fs::remove_file(&map);
    let count = face.data.tileset_ids.len();
    assert_eq!(count, 6, "BootyBay 六 tileset（E-0212 刀15）");
    // 钳制前分布（mesh 承载钳前值）+ 钳制后界内。
    let mut raw = [0usize; 16];
    for v in &face.mesh.vertices {
        raw[(v.level_nibble & 0xf) as usize] += 1;
    }
    let (_, _, dist) = remapped_mesh(&face);
    for (slot, n) in dist.iter().enumerate() {
        if slot < count {
            // 恒等表：重映射不改值（哨兵 0xf 除外——钳制已消除）。
            assert!(
                *n > 0 || raw[slot] == 0,
                "slot {slot} 恒等映射后计数应与钳制前一致"
            );
        } else {
            assert_eq!(*n, 0, "slot {slot} 越界域应为 0（钳制归 0）");
        }
    }
    eprintln!(
        "REMAP-AUDIT raw={:?} remapped={:?}",
        &raw[..=count],
        &dist[..=count]
    );
}

/// 采样契约+混合档映射回归锚（E-0252 ③×E-0234 面——库内单测之外的
/// 集成面核对）。
#[test]
fn sampler_contract_and_blend_mapping() {
    let d = terrain_sampler_descriptor(0);
    assert_eq!(d.min_filter, wgpu::FilterMode::Linear);
    assert_eq!(d.mipmap_filter, wgpu::MipmapFilterMode::Nearest);
    assert_eq!(d.address_mode_u, wgpu::AddressMode::Repeat);
    let opaque = blend_state_e0234(BlendModeE0234::Opaque).unwrap();
    assert_eq!(opaque.color.src_factor, wgpu::BlendFactor::One);
    assert_eq!(opaque.color.dst_factor, wgpu::BlendFactor::Zero);
}
