//! 地形 BLP 原始多 mip 链验收（2026-12-26；E-0252 ① per-mip 回调 `FUN_6f197ed0` ×
//! E-0046/E-0051/E-0112 mip 链 × E-0135 上传校验；零新 REA job）。
//!
//! 验收面：
//! 1. 合成调色板 BLP（3 级 mip）逐级解码：尺寸/字节确定，无双跑漂移。
//! 2. 9 张 DotA 地表 BLP 真档装配：每槽 `declared_mip_count`/`mip_count`、逐级尺寸、
//!    逐级字节长与代表性原始 mip 段 SHA-256 资源锚（与 `.local/terrain-seam-analysis/inspect_mips.py` 同源）。
//! 3. 缺段/截断/级尺寸冲突 → 结构化 `TerrainTextureError::MipChain`，不静默回退 mip0。
//! 4. 地形 geoset GPU 纹理 `mip_level_count`==实际载荷级数（`texture_mip_level_count`），
//!    级数不完整载荷构造期结构化拒（`MipChainInvalid`）。
//! 5. 地形采样器：`mipmap_filter=Nearest`、`min/mag=Linear`、双轴 `Repeat`、LOD 0..32；
//!    两个片元入口 `textureSample`（无 `textureSampleLevel(..., 0.0)`）。
//!
//! 不宣称原版地形视觉已还原；仅验证 mip 链装载→上传→采样契约的机械等价。

mod common;

use std::path::{Path, PathBuf};

use common::sha256;
use war3::assetflow::AssetFlow;
use war3::blp::{Header, MIP_SLOTS};
use war3::render::device::BlendModeE0234;
use war3::render::pollster;
use war3::render::terrain_art::{
    decode_blp_mip_chain, TerrainArtTable, TerrainMipIssue, TerrainMipLevel,
    TerrainTextureAssembly, TerrainTextureError, TerrainTexturePayload, TERRAIN_SLK_PATH,
};
use war3::render::terrain_blend::terrain_sampler_descriptor;
use war3::render::terrain_geoset::{
    build_terrain_geoset, CornerGrid, GeosetBlendPlan, GeosetBuildInput, GeosetRasterView,
    GroundTileRow, TerrainGeoset,
};
use war3::render::terrain_geoset_gpu::{
    geoset_sampler_descriptor, GeosetSampler, TerrainGeosetGpu, TerrainGeosetGpuError,
    GEOSET_FRAGMENT_ENTRIES, GEOSET_SHADER_SRC,
};
use war3::render::wgpu;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 9 张 DotA 地表 BLP（tileID / 512 宽与否 / mip 级数 / 原始文件 SHA-256）。
const DOTA_TILES: &[(&str, bool, u32, &str)] = &[
    (
        "Cdrt",
        true,
        10,
        "d7fe0125746a1862309faa6649c43625bb09fd99340db3d3ee57a490c38e9254",
    ),
    (
        "Cdrd",
        true,
        10,
        "45b17a3c5da5a4a2f6b7b80957aabd1257aa9f6aa217a078caf30de349d02ae7",
    ),
    (
        "Cvin",
        false,
        9,
        "14e8071d4b04b430a1f09a1f440cdd7683628bf30bfa0cb9faf89b4da857ac19",
    ),
    (
        "Cgrs",
        true,
        10,
        "9078f92bf78425ffde1199d5a3d43b1c28ae526ad99a9d00f35ddbab0d00e64f",
    ),
    (
        "Clvg",
        false,
        9,
        "8347d13965776246f60d22f6a58f24bd53f743bf147e285a9a96d97784e4ddb1",
    ),
    (
        "Zvin",
        false,
        9,
        "839b6d2ffc2909c103b648c6ad04b40fa6a570053b05cfa09d41c211fbf5f83a",
    ),
    (
        "Zbks",
        false,
        9,
        "fd2a55a0fed3b3958f5a191c005a08b5361c516f928d472ff5dea4fceaacd710",
    ),
    (
        "Ndrd",
        false,
        9,
        "a3d7aad6fa9b00f91791295dd39429015c5ddd463cf9a8e8dd75673811e98fa9",
    ),
    (
        "Arck",
        true,
        10,
        "d0f06a93494ebdea9296e8425df39c4985e51f2b3039a7d91e4e500c6e48f93b",
    ),
];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn corpus_ready() -> bool {
    ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
        .iter()
        .all(|n| Path::new(CORPUS).join(n).is_file())
}

fn asset_flow() -> Option<AssetFlow> {
    if !corpus_ready() {
        eprintln!("SKIP_ENV: 缺安装根四档");
        return None;
    }
    let paths: Vec<PathBuf> = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
        .iter()
        .map(|n| Path::new(CORPUS).join(n))
        .collect();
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
            assert_eq!(
                adapter.get_info().device_type,
                wgpu::DeviceType::Cpu,
                "要求 WARP 软件适配器"
            );
            let (device, queue) =
                pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                    .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            eprintln!("SKIP_ENV: 地形 mip WARP 测试空转绿（{e:?}）");
            None
        }
    }
}

/// 合成调色板 BLP（type=1, tag=5 RGB565, alpha=0；gate=1；3 级 mip 4×4/2×2/1×1）。
fn synthetic_palette_blp(gate: u32, last_len: u32) -> Vec<u8> {
    let mut buf = vec![0u8; 0x49C];
    buf[0..4].copy_from_slice(&0x3150_4c42u32.to_le_bytes());
    buf[4..8].copy_from_slice(&1u32.to_le_bytes());
    buf[8..12].copy_from_slice(&0u32.to_le_bytes());
    buf[0x0C..0x10].copy_from_slice(&4u32.to_le_bytes());
    buf[0x10..0x14].copy_from_slice(&4u32.to_le_bytes());
    buf[0x14..0x18].copy_from_slice(&5u32.to_le_bytes());
    buf[0x18..0x1C].copy_from_slice(&gate.to_le_bytes());
    // 256 项调色板：B,G,R,A；第 i 项 = (i, i, i, 0)
    for i in 0..256usize {
        let p = 0x9C + i * 4;
        let v = i as u8;
        buf[p..p + 4].copy_from_slice(&[v.wrapping_mul(3), v, v.wrapping_add(17), 0]);
    }
    let lens = [16u32, 4, last_len];
    let mut off = 0x49Cusize;
    for (i, len) in lens.iter().enumerate() {
        buf[0x1C + i * 4..0x20 + i * 4].copy_from_slice(&(off as u32).to_le_bytes());
        buf[0x5C + i * 4..0x60 + i * 4].copy_from_slice(&len.to_le_bytes());
        off += *len as usize;
    }
    buf.resize(off, 0);
    // mip 段索引内容
    for (i, start) in [(0usize, 0u8), (1, 20), (2, 200)] {
        let off = u32::from_le_bytes(buf[0x1C + i * 4..0x20 + i * 4].try_into().unwrap()) as usize;
        for k in 0..lens[i] as usize {
            buf[off + k] = start.wrapping_add(k as u8);
        }
    }
    buf
}

#[test]
fn synthetic_multimip_chain_decodes_all_levels() {
    let blp = synthetic_palette_blp(1, 1);
    let (w, h, rgba0, mips, declared, issues) = decode_blp_mip_chain(&blp).expect("合成三 mip");
    assert_eq!((w, h), (4, 4));
    assert_eq!(declared, 3, "mip_level_cap(4,4)=3");
    assert!(issues.is_empty(), "合成链应完整：{issues:?}");
    assert_eq!(rgba0.len(), 4 * 4 * 4);
    assert_eq!(mips.len(), 2);
    assert_eq!((mips[0].level, mips[0].width, mips[0].height), (1, 2, 2));
    assert_eq!(mips[0].rgba.len(), 2 * 2 * 4);
    assert_eq!((mips[1].level, mips[1].width, mips[1].height), (2, 1, 1));
    assert_eq!(mips[1].rgba.len(), 4);
    // 双跑逐位相等（确定性）。
    let (_, _, rgba0b, mipsb, _, issuesb) = decode_blp_mip_chain(&blp).unwrap();
    assert_eq!(rgba0, rgba0b);
    assert_eq!(mips, mipsb);
    assert!(issuesb.is_empty());
    let mut p = TerrainTexturePayload::single_mip(0, "T0", "synthetic", w, h, rgba0);
    p.mips = mips;
    p.declared_mip_count = declared;
    assert_eq!(p.mip_count(), 3);
    assert_eq!(p.mip_dims(), vec![(0, 4, 4), (1, 2, 2), (2, 1, 1)]);
    assert_eq!(p.mip_slices().len(), 3);
}

#[test]
fn missing_or_gated_mip_is_structured_not_mip0_fallback() {
    // 末级段长 0 ⇒ 缺段（gate=1 应得 3 级，但实际只有 2 级可解）。
    let blp = synthetic_palette_blp(1, 0);
    let (_, _, _, mips, declared, issues) = decode_blp_mip_chain(&blp).unwrap();
    assert_eq!(declared, 3);
    assert_eq!(mips.len(), 1, "只解到 mip1");
    assert!(
        issues
            .iter()
            .any(|i| matches!(i, TerrainMipIssue::MissingMip { level: 2, .. })),
        "缺段须结构化记录：{issues:?}"
    );

    // gate=0：原版仅 mip0（E-0051 勘误③），declared=1、无非 0 级。
    let gated = synthetic_palette_blp(0, 1);
    let (_, _, _, mips, declared, issues) = decode_blp_mip_chain(&gated).unwrap();
    assert_eq!(declared, 1, "gate=0 仅 mip0");
    assert!(mips.is_empty());
    assert!(issues.is_empty(), "gate=0 不是错误，是原版单级契约");
}

#[test]
fn dota_nine_terrain_blps_have_original_mip_chains() {
    let Some(mut flow) = asset_flow() else { return };
    let slk = flow.read_asset(TERRAIN_SLK_PATH).expect("Terrain.slk");
    let table = TerrainArtTable::parse(&slk).expect("SLK");
    let ids: Vec<[u8; 4]> = DOTA_TILES
        .iter()
        .map(|(id, _, _, _)| *id.as_bytes().first_chunk::<4>().unwrap())
        .collect();
    let mut raw: Vec<Vec<u8>> = Vec::new();
    for (id, _, _, pin_sha) in DOTA_TILES {
        let art = table
            .get(id.as_bytes().first_chunk().unwrap())
            .expect("tile");
        let data = flow.read_asset(&art.blp_path).expect("BLP");
        assert_eq!(hex(&sha256(&data)), *pin_sha, "{id} 文件 SHA-256 锚");
        raw.push(data);
    }
    let read_loop = |raw: &[Vec<u8>], slk: &[u8]| {
        let mut i = 0usize;
        TerrainTextureAssembly::from_ids(&ids, &mut |name| {
            if name == TERRAIN_SLK_PATH {
                Ok(slk.to_vec())
            } else if i < raw.len() {
                let data = raw[i].clone();
                i += 1;
                Ok(data)
            } else {
                Err(std::io::Error::other("unexpected read"))
            }
        })
    };
    let asm = read_loop(&raw, &slk);
    assert_eq!(asm.slots.len(), 9);
    assert!(asm.is_complete(), "9 槽真档应完整：{:?}", asm.errors());
    for (slot, (id, wide, levels, _)) in asm.slots.iter().zip(DOTA_TILES) {
        let p = slot.result.as_ref().expect("payload");
        assert_eq!(p.tile_id, *id);
        assert_eq!(p.declared_mip_count, *levels, "{id} 声明级数");
        assert_eq!(p.mip_count(), *levels, "{id} 实际级数");
        assert!(p.mip_issues.is_empty(), "{id} 不应有 mip 问题");
        let (w0, h0) = if *wide { (512, 256) } else { (256, 256) };
        assert_eq!((p.width, p.height), (w0, h0), "{id} mip0 尺寸");
        assert_eq!(p.rgba.len(), w0 as usize * h0 as usize * 4);
        for lv in 1..*levels {
            let m = &p.mips[(lv - 1) as usize];
            assert_eq!(m.level, lv);
            let ew = (w0 >> lv).max(1);
            let eh = (h0 >> lv).max(1);
            assert_eq!((m.width, m.height), (ew, eh), "{id} mip{lv} 实际尺寸");
            assert_eq!(
                m.rgba.len(),
                ew as usize * eh as usize * 4,
                "{id} mip{lv} 字节长"
            );
        }
        // 双跑逐位相等。
        let (_, _, r0, ms, dec, iss) = decode_blp_mip_chain(&raw[slot.slot]).unwrap();
        assert_eq!(
            (r0.len(), ms.len() as u32, dec, iss.len()),
            (p.rgba.len(), p.mip_count() - 1, *levels, 0)
        );
    }
    // 原始 mip 段 SHA-256 资源锚（说明：mip 段是 JPEG 拼合流，段字节即 BLP 内
    // 原始字节，与 inspect_mips.py 的 `seg_sha` 同口径；mip1 段在 512×256 与
    // 256×256 两种尺寸下的头和负载按文件原样保留）。
    let raw_by_id = |id: &str| -> &[u8] {
        let idx = DOTA_TILES.iter().position(|(i, _, _, _)| *i == id).unwrap();
        &raw[idx]
    };
    for (id, level, pin) in [
        (
            "Cdrt",
            1usize,
            "7694245f3c12237acb30c0e98c5a753822139c50ab04889c035dcc6f92a9d771",
        ),
        (
            "Cgrs",
            1,
            "3fa4298f17b541e9efd257ae7f8ed9141317e4ad5937b68de79b95d4e71c0e31",
        ),
        (
            "Clvg",
            1,
            "7d30c3747c588ba203b6688d7c3e36d11592ee81aee50865d9ca6bae3b13dfcc",
        ),
    ] {
        let blob = raw_by_id(id);
        let h = Header::parse(blob).unwrap();
        let off = h.mip_offsets[level] as usize;
        let len = h.mip_lengths[level] as usize;
        assert_eq!(
            hex(&sha256(&blob[off..off + len])),
            pin,
            "{id} mip{level} 段"
        );
    }
    // 双跑整装配逐位相等。
    let asm2 = read_loop(&raw, &slk);
    assert_eq!(asm, asm2, "真档装配双跑逐位相等");
}

/// 构造引用 tile 0 的最小 geoset（2×2 角点，1 格）。
fn synthetic_geoset() -> TerrainGeoset {
    let grid = CornerGrid::new(
        2,
        2,
        vec![0xe0u8; 4],
        vec![0u8; 4],
        vec![0u8; 4],
        vec![
            [0.0, 0.0, 0.0],
            [128.0, 0.0, 0.0],
            [0.0, 128.0, 0.0],
            [128.0, 128.0, 0.0],
        ],
        vec![[0.0, 0.0, 1.0]; 4],
    )
    .expect("corner grid");
    let tiles = vec![GroundTileRow {
        id: *b"Cdrt",
        variant_flag: false,
    }];
    build_terrain_geoset(&GeosetBuildInput {
        grid: &grid,
        tiles: &tiles,
        special_cells: &[false],
        uv_shift: 0,
    })
    .expect("geoset")
}

fn mul_mip_payload(slot: usize) -> TerrainTexturePayload {
    let mut p = TerrainTexturePayload::single_mip(
        slot,
        "T0",
        "none\\T0.blp",
        4,
        4,
        [200u8, 100, 50, 255].repeat(16),
    );
    p.mips.push(TerrainMipLevel {
        level: 1,
        width: 2,
        height: 2,
        rgba: [100, 50, 25, 255].repeat(4),
    });
    p.mips.push(TerrainMipLevel {
        level: 2,
        width: 1,
        height: 1,
        rgba: vec![50, 25, 12, 255],
    });
    p.declared_mip_count = 3;
    p
}

#[test]
fn geoset_gpu_uploads_all_mips_and_rejects_incomplete_chain() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let geoset = synthetic_geoset();
    let view = GeosetRasterView {
        origin: [0.0, 0.0],
        pixels_per_cell: 4,
    };
    let vp = view.view_proj(&geoset);
    let payload = mul_mip_payload(0);
    let plan = GeosetBlendPlan {
        fmt0: BlendModeE0234::Opaque,
        fmt2: BlendModeE0234::Opaque,
    };
    let mk = |textures: &[TerrainTexturePayload]| {
        TerrainGeosetGpu::new(
            &device,
            &queue,
            &geoset,
            wgpu::TextureFormat::Rgba8Unorm,
            textures,
            &plan,
            GeosetSampler::VerificationNearest,
            &vp,
        )
    };
    let gpu = mk(std::slice::from_ref(&payload)).expect("3 mip 载荷应可构建");
    assert_eq!(gpu.texture_mip_level_count(0), 3, "GPU 上传级数=mip 链级数");
    assert_eq!(gpu.texture_mip_level_count(9), 0, "未绑定槽=0");

    // 声明级数 ≠ 实际级数 → 结构化拒。
    let mut bad = payload.clone();
    bad.declared_mip_count = 4;
    let err = mk(&[bad]).err().expect("级数不符须拒");
    assert!(
        matches!(err, TerrainGeosetGpuError::MipChainInvalid { slot: 0, .. }),
        "得到 {err:?}"
    );
    // mip_issues 非空 → 结构化拒（不静默回退 mip0）。
    let mut bad2 = payload.clone();
    bad2.mip_issues
        .push(TerrainMipIssue::MissingMip { level: 1, gate: 1 });
    let err = mk(&[bad2]).err().expect("mip_issues 须拒");
    assert!(matches!(err, TerrainGeosetGpuError::MipChainInvalid { .. }));
    // 次级 mip 字节长错 → 结构化拒。
    let mut bad3 = payload.clone();
    bad3.mips[1].rgba.truncate(3);
    let err = mk(&[bad3]).err().expect("次级 mip 尺寸错须拒");
    assert!(matches!(err, TerrainGeosetGpuError::MipChainInvalid { .. }));
}

#[test]
fn geoset_sampler_and_shader_contract() {
    // 生产采样器：E-0252 ③ 默认 flags（min LINEAR_MIPMAP_NEAREST → Linear+Nearest，
    // mag Linear，双轴 REPEAT，mip 链开 LOD 0..32）。
    let d = geoset_sampler_descriptor(GeosetSampler::Terrain { storm406_bits: 0 });
    assert_eq!(d.min_filter, wgpu::FilterMode::Linear);
    assert_eq!(d.mag_filter, wgpu::FilterMode::Linear);
    assert_eq!(d.mipmap_filter, wgpu::MipmapFilterMode::Nearest);
    assert_eq!(d.address_mode_u, wgpu::AddressMode::Repeat);
    assert_eq!(d.address_mode_v, wgpu::AddressMode::Repeat);
    assert_eq!(d.address_mode_w, wgpu::AddressMode::Repeat);
    assert_eq!(d.lod_min_clamp, 0.0);
    assert_eq!(d.lod_max_clamp, 32.0);
    // 与 terrain_blend 单源一致。
    let shared = terrain_sampler_descriptor(0);
    assert_eq!(shared.min_filter, d.min_filter);
    assert_eq!(shared.mag_filter, d.mag_filter);
    assert_eq!(shared.mipmap_filter, d.mipmap_filter);
    assert_eq!(shared.address_mode_u, d.address_mode_u);
    assert_eq!(shared.address_mode_v, d.address_mode_v);
    assert_eq!(shared.lod_max_clamp, d.lod_max_clamp);
    // 验证面 NEAREST 保持 lod 0 钳（CPU oracle 纹素确定）。
    let v = geoset_sampler_descriptor(GeosetSampler::VerificationNearest);
    assert_eq!(v.min_filter, wgpu::FilterMode::Nearest);
    assert_eq!(v.lod_max_clamp, 0.0);

    // 两个片元入口：隐式导数采样，无固定 mip0。
    assert_eq!(GEOSET_FRAGMENT_ENTRIES, ["fs", "fs_alpha_test"]);
    let src = GEOSET_SHADER_SRC;
    assert_eq!(
        src.matches("textureSample(tex, samp, in.uv)").count(),
        2,
        "两个片元入口都应隐式采样"
    );
    assert!(
        !src.contains("textureSampleLevel(tex, samp, in.uv, 0.0)"),
        "不得固定采样 mip 0"
    );
    // alpha-test 阈值与 fog 行为不变。
    assert!(
        src.contains("bitcast<f32>(0x3c808081u)"),
        "alpha-test 阈值 4/255"
    );
    assert!(
        src.contains("fn shade(texel: vec4f, depth: f32)"),
        "fog shade 保留"
    );
    assert!(src.contains("fog_rgb(texel.rgb"), "fog 行为保留");
}

#[test]
fn terrain_texture_error_mipchain_reaches_assembly_errors() {
    let Some(mut flow) = asset_flow() else { return };
    let slk = flow.read_asset(TERRAIN_SLK_PATH).unwrap();
    let table = TerrainArtTable::parse(&slk).unwrap();
    let art = table.get(b"Cdrt").unwrap();
    let mut blob = flow.read_asset(&art.blp_path).unwrap();
    // 把 mip2 段长清零 → 缺段。
    blob[0x5C + 2 * 4..0x60 + 2 * 4].copy_from_slice(&0u32.to_le_bytes());
    let asm = TerrainTextureAssembly::from_ids(&[*b"Cdrt"], &mut |name| {
        if name == TERRAIN_SLK_PATH {
            Ok(slk.clone())
        } else {
            Ok(blob.clone())
        }
    });
    assert!(!asm.is_complete());
    assert!(asm.uploadable().is_empty(), "不静默回退 mip0");
    let errs = asm.errors();
    assert_eq!(errs.len(), 1);
    assert!(
        matches!(errs[0].1, TerrainTextureError::MipChain(_)),
        "得到 {:?}",
        errs[0].1
    );
    // 表头校验：MIP_SLOTS=16 是原版表长。
    assert_eq!(MIP_SLOTS, 16);
}
