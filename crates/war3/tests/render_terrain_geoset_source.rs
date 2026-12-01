//! w3e 装载形态→geoset 输入单一装配源验收（w42 第②轮；证据契约=
//! `.zcode/plans/worldrender-parity-ledger.md` w42 第②轮；E-0300 增补三 J2/
//! 增补四 O/P+第①轮逐角坐标真值链；零新 REA job）。
//!
//! 1. 混合档锚：`GeosetBlendPlan::e0300_o`（增补四 O 表=E-0234 m 表同源互证）；
//! 2. 装载钳制+终段 0xe0 形（FUN_6f733490 钳制+增补四 K 终段 asm 支）；
//! 3. 三图装配：结构锚（块数/层数直方图/水格数与 w41 声明输入一致——
//!    tile 号域不变）+真值链生效证明（z=full_z 含 cliff 门差异角>0、
//!    normal=刷新环非恒 (0,0,1)）+GPU==oracle **帧哈希=w41 声明输入钉值
//!    保持**（顶视 xy 位级不变；z/法线变化不入顶视光栅）；
//! 4. 错误面：原点非 128 网格显式拒（非整倍量化未证）。
//!
//! 声明输入（注册表口径）：特殊格=∅/变体旗=全 false/P=64/tile 表=
//! tileset_ids 序；cliff/water 角=普通角形（`CliffWaterNibbleRebuild` 沿留）。

#![allow(clippy::excessive_precision)]

mod common;
use common::sha256;
use std::path::{Path, PathBuf};

use war3::render::device::BlendModeE0234;
use war3::render::terrain::TerrainRenderData;
use war3::render::terrain_art::TerrainTextureAssembly;
use war3::render::terrain_geoset::{
    block_grid, build_terrain_geoset, cell_is_water, corner_tile_number, geoset_opaque_oracle,
    GeosetBlendPlan, GeosetBuildInput, GeosetRasterView, GroundTileRow, GEOSET_UNSUPPORTED,
};
use war3::render::terrain_geoset_gpu::{GeosetSampler, TerrainGeosetGpu};
use war3::render::terrain_geoset_source::corner_grid_from_w3e;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const CLEAR: [u8; 4] = [0x12, 0x34, 0x56, 0x78];

/// 三图（E-0282 C7 同选）；blocks/层数直方图/水格数=w41 声明输入探针钉值
/// （render_terrain_geoset_e0300 MAPS 常量同源）。
const MAPS: &[(&str, u32, [usize; 4], usize)] = &[
    ("(2)BootyBay.w3m", 1152, [13895, 3770, 726, 41], 2496),
    ("(12)IceCrown.w3m", 2304, [21896, 13608, 1336, 24], 2436),
    ("(3)Forestwalk.w3m", 1600, [16073, 7830, 1629, 68], 10),
];

/// w41 声明输入帧哈希钉值（声明输入 A；消费注记三）——顶视 xy 位级不变
/// ⇒ 本套件新真值链（z/法线）不改变光栅面的位级回归锚。
///
/// **E-0305 重钉（2026-11-29）**：三图帧哈希随 BLP JPEG 路四分量分量序修正而变（地形 cliff／
/// ground tile 贴图走 JPEG 路；解码由红蓝对调＋alpha 恒 255 改为文件域映射件）。单变量归因已验：
/// 换回旧映射件 ⇒ 旧钉值 `621ad552…`／`7b2bc8f7…`／`33b7bc06…` 全数复现；GPU==CPU oracle
/// （同一载荷）两口径下都成立——变的只是贴图载荷，不是光栅面。旧钉值不再有效。
const W41_FRAME_HASHES: &[&str] = &[
    "b249cb14eb875a8bed464536d25ec74a845690734e4516d9866c1f8d8b4eb387",
    "17fd8e4e423daa2c01d66620c04b5b1c4d537e0f515f2fde1d825ab0cce0a4fd",
    "a18ee1b36cac2e1cb9928658bf27d7d4ac0a36f9ba12cbae452145588fa68175",
];

fn corpus_ready() -> bool {
    Path::new(CORPUS).join("war3.mpq").exists()
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn map_file(name: &str, tag: &str) -> Option<PathBuf> {
    let src = Path::new(CORPUS).join("war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).ok()?;
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive.read_file(&crypt, name.as_bytes()).ok()?;
    let safe = name.replace(['(', ')'], "_");
    let tmp = std::env::temp_dir().join(format!("geosetsrc_{tag}_{safe}.w3m"));
    std::fs::write(&tmp, &blob).ok()?;
    Some(tmp)
}

fn asset_flow() -> Option<war3::assetflow::AssetFlow> {
    let paths = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
        .iter()
        .map(|n| Path::new(CORPUS).join(n))
        .collect::<Vec<_>>();
    war3::assetflow::AssetFlow::open(&paths).ok()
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
            Some(
                pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                    .expect("request_device"),
            )
        }
        Err(e) => {
            eprintln!("SKIP_ENV: geoset source WARP 测试空转绿（{e:?}）");
            None
        }
    }
}

#[test]
fn e0300_o_blend_plan_anchor() {
    let plan = GeosetBlendPlan::e0300_o();
    assert_eq!(plan.fmt0, BlendModeE0234::Opaque);
    assert_eq!(plan.fmt2, BlendModeE0234::Alpha);
    // 增补四 O 表钉值（glBlendFunc 实参位级）：fmt0=(ONE,ZERO)=E-0234 档 0、
    // fmt2=(0x302,0x303)=E-0234 档 1/2。
    assert_eq!(
        war3::render::device::blend_pair_e0234(plan.fmt0 as u32),
        Ok((0x1, 0x0))
    );
    assert_eq!(
        war3::render::device::blend_pair_e0234(plan.fmt2 as u32),
        Ok((0x302, 0x303))
    );
}

#[test]
fn corner_tile_byte_clamp_and_terminal_shape() {
    use war3::mapload::w3e::W3eTileV11;
    let mk = |flag: u8| W3eTileV11 {
        short_a: 0x2000,
        short_b: 0,
        flag_byte: flag,
        byte9: 0,
        byte10: 0,
    };
    // 装载钳制：tileset_count=6，nibble 6/15→0；nibble 0..5→原值。
    assert_eq!(
        war3::render::terrain_geoset_source::corner_tile_byte(6, &mk(6)),
        0xe0
    );
    assert_eq!(
        war3::render::terrain_geoset_source::corner_tile_byte(6, &mk(0xff)),
        0xe0
    );
    assert_eq!(
        war3::render::terrain_geoset_source::corner_tile_byte(6, &mk(4)),
        0xe4
    );
    // 终段 0xe0 支（E-0300 增补四 K：值≥ref 计数→rec[8]|=0xe0；普通角形）。
    assert_eq!(
        war3::render::terrain_geoset_source::corner_tile_byte(8, &mk(7)),
        0xe7
    );
}

#[test]
fn origin_off_grid_rejected() {
    use war3::mapload::w3e::W3eTileV11;
    let tiles = vec![
        W3eTileV11 {
            short_a: 0x2000,
            short_b: 0,
            flag_byte: 0,
            byte9: 0,
            byte10: 0,
        };
        4
    ];
    // 4 角=2×2 格网；原点 −100.5（非 128 网格）→显式拒。
    let e = corner_grid_from_w3e(2, 2, (-100.5, -6400.0), 1, &tiles, 15, &[], &mut Vec::new())
        .unwrap_err();
    assert!(
        matches!(
            e,
            war3::render::terrain_geoset_source::GeosetSourceError::OriginOffGrid(_)
        ),
        "{e}"
    );
    // 空维=DIV 除数 0 拒。
    let e =
        corner_grid_from_w3e(0, 2, (0.0, 0.0), 1, &tiles, 15, &[], &mut Vec::new()).unwrap_err();
    assert!(matches!(
        e,
        war3::render::terrain_geoset_source::GeosetSourceError::EmptyDims
    ));
}

/// 三图装配：结构锚+真值链生效+GPU==oracle（w41 帧哈希保持）。
#[test]
fn three_maps_source_truth_chain_oracle() {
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
    let plan = GeosetBlendPlan::e0300_o();
    // oracle 面仅全 Opaque 计划成立（α 档=设备读回面）——本套件 oracle 对拍
    // 用 opaque 版；e0300_o（fmt2=Alpha）以 GPU 构建存在性+声明锚承载。
    let oracle_plan = GeosetBlendPlan {
        fmt0: BlendModeE0234::Opaque,
        fmt2: BlendModeE0234::Opaque,
    };
    let mut pin_mismatches: Vec<String> = Vec::new();
    for (mi, (name, blocks, hist, water)) in MAPS.iter().enumerate() {
        let Some(map) = map_file(name, "src") else {
            eprintln!("skip-with-reason: {name} 提取失败");
            return;
        };
        let mut archive = war3::mapload::MapArchive::open(&map).expect("容器开档");
        let w3e = archive.read(b"war3map.w3e").expect("w3e 读取");
        let parsed = war3::mapload::parse_w3e_terrain(&w3e).expect("w3e 解析");
        let data = TerrainRenderData::from_w3e(&parsed, w3e.len()).expect("结构层");
        let (a, b) = parsed.tail10.expect("v11 原点");
        let origin = (f32::from_bits(a), f32::from_bits(b));
        let _ = std::fs::remove_file(&map);

        // 声明输入形（refs=[]⇒全角 0xe0|低）：w41 帧哈希钉值的回归口径；
        // 引擎真值重建面（契约 2 落码）见 render_terrain_cliff_types 套件。
        let grid = corner_grid_from_w3e(
            data.width,
            data.height,
            origin,
            data.tileset_ids.len(),
            &data.tiles,
            15,
            &[],
            &mut Vec::new(),
        )
        .expect("装配面构建");
        assert_eq!(
            (grid.cols, grid.rows),
            (data.width, data.height),
            "{name} 角网格维"
        );
        let (bc, br) = block_grid(grid.cols, grid.rows);
        assert_eq!(bc * br, *blocks, "{name} 块数（w41 钉值）");

        // 真值链生效证明 ①：z=full_z（含 cliff 门 'H'/'R' 加成）≠ w41 flat+level
        // 的角>0（位置域差异非零——第①轮真值链进入输入）。
        let flat_z = |i: usize| {
            f32::from_bits((u32::from(data.tiles[i].ground14()) | 0x22c_000) << 9) - 6144.0
                + f32::from(data.tiles[i].byte10 & 0xf) * 128.0
                - 256.0
        };
        let z_diff = grid
            .position
            .iter()
            .enumerate()
            .filter(|(i, p)| (p[2] - flat_z(*i)).abs() > f32::EPSILON)
            .count();
        // w43① 链式角型重钉：加成角计数=探针 addendum64 钉值（BootyBay 93
        // 〔'R'→+64〕；IceCrown/Forestwalk 0——字面 byte9 读法作废后无加成）。
        let expect_diff: usize = match *name {
            "(2)BootyBay.w3m" => 93,
            "(12)IceCrown.w3m" => 0,
            _ => 0,
        };
        assert_eq!(
            z_diff, expect_diff,
            "{name} cliff 门 z 加成角数（链式 full_z）"
        );
        // 真值链生效证明 ②：normal=刷新环——非恒 (0,0,1)（斜坡角存在）。
        let up = grid
            .normal
            .iter()
            .filter(|n| **n == [0.0, 0.0, 1.0])
            .count();
        assert!(
            up < grid.normal.len(),
            "{name} 法线非恒 (0,0,1)（刷新环生效：flat 角 {up}/{}）",
            grid.normal.len()
        );
        // 边界角=零初值（刷新环跳过支）。
        let w = grid.cols as usize;
        assert_eq!(grid.normal[0], [0.0, 0.0, 0.0], "{name} 边界角零初值");
        assert_eq!(
            grid.normal[grid.normal.len() - 1],
            [0.0, 0.0, 0.0],
            "{name} 边界角零初值"
        );
        let _ = w;

        // 结构锚（tile 号域=钳后 nibble 不变 ⇒ 与 w41 声明输入同构）。
        let (cx, cy) = (grid.cols - 1, grid.rows - 1);
        let mut h = [0usize; 4];
        let mut wtr = 0usize;
        for y in 0..cy {
            for x in 0..cx {
                let corner = |px: u32, py: u32| {
                    corner_tile_number(grid.tile_byte[grid.corner(px, py).unwrap()])
                };
                let mut s = vec![
                    corner(x, y),
                    corner(x + 1, y),
                    corner(x, y + 1),
                    corner(x + 1, y + 1),
                ];
                s.sort_unstable();
                s.dedup();
                h[s.len() - 1] += 1;
                if cell_is_water(&grid, x, y) {
                    wtr += 1;
                }
            }
        }
        assert_eq!(h, *hist, "{name} 层数直方图（w41 钉值）");
        assert_eq!(wtr, *water, "{name} 水格数（w41 钉值）");

        let asm = TerrainTextureAssembly::from_reader(&data, &mut |n| flow.read_asset(n));
        assert!(
            asm.is_complete(),
            "{name} tile 纹理完整：{:?}",
            asm.errors()
        );
        let payloads = asm.uploadable();
        let tiles: Vec<GroundTileRow> = data
            .tileset_ids
            .iter()
            .map(|&id| GroundTileRow {
                id,
                variant_flag: false,
            })
            .collect();
        let cells = (cx as usize) * (cy as usize);
        let geoset = build_terrain_geoset(&GeosetBuildInput {
            grid: &grid,
            tiles: &tiles,
            special_cells: &vec![false; cells],
            uv_shift: 0,
        })
        .expect("构建体");
        assert_eq!(geoset.blocks.len() as u32, *blocks, "{name} 构建块数");

        let view = GeosetRasterView {
            origin: [origin.0, origin.1],
            pixels_per_cell: 4,
        };
        let vp = view.view_proj(&geoset);
        let all = 0..geoset.emissions.len();
        // 验证面 GPU（全 Opaque 计划——oracle 可对拍；w41 帧哈希=该口径钉值）。
        let gpu = TerrainGeosetGpu::new(
            &device,
            &queue,
            &geoset,
            wgpu::TextureFormat::Rgba8Unorm,
            &payloads,
            &oracle_plan,
            GeosetSampler::VerificationNearest,
            &vp,
        )
        .unwrap_or_else(|e| panic!("{name} 管线：{e}"));
        // 证据面 GPU（e0300_o=fmt0 Opaque/fmt2 Alpha——增补四 O 落码；管线
        // 可建+离屏渲染成功；Alpha 档像素=设备读回面不 oracle 对拍）。
        let gpu_o = TerrainGeosetGpu::new(
            &device,
            &queue,
            &geoset,
            wgpu::TextureFormat::Rgba8Unorm,
            &payloads,
            &plan,
            GeosetSampler::Terrain {
                storm406_bits: 0x4e,
            },
            &vp,
        )
        .unwrap_or_else(|e| panic!("{name} e0300_o 管线：{e}"));
        let clear = wgpu::Color {
            r: f64::from(CLEAR[0]) / 255.0,
            g: f64::from(CLEAR[1]) / 255.0,
            b: f64::from(CLEAR[2]) / 255.0,
            a: f64::from(CLEAR[3]) / 255.0,
        };
        let _ = gpu_o
            .render_offscreen_rgba8(&device, &queue, &view, clear, all.clone())
            .expect("e0300_o 离屏渲染");
        // GPU==CPU oracle（顶视正交；z/法线真值链不入顶视光栅）。
        let frame = gpu
            .render_offscreen_rgba8(&device, &queue, &view, clear, all.clone())
            .expect("离屏渲染");
        let expect = geoset_opaque_oracle(&geoset, &payloads, &oracle_plan, &view, all, CLEAR)
            .expect("oracle");
        assert_eq!(frame, expect, "{name} 全帧 GPU==CPU oracle");
        // w41 帧哈希钉值（位级回归锚：z/法线真值链不改几何/UV 位面）。三图失配一次报齐
        // （逐图 assert 会在首图失配处中止，余图新值不可见——重钉须三值同批）。
        let got = &hex(&sha256(&frame));
        if got != W41_FRAME_HASHES[mi] {
            pin_mismatches.push(format!("{name}: got {got} pin {}", W41_FRAME_HASHES[mi]));
        }
    }
    assert!(
        pin_mismatches.is_empty(),
        "帧=w41 声明输入钉值（E-0305 重钉后）\n{}",
        pin_mismatches.join("\n")
    );
}

/// 注册表重映射锁死（w42 第②轮：17 项；w44② 契约 2 销案后 12 项；w44⑥ 增补八 E 节
/// 落码销案 CliffBand/WaterBand、新登 5 项→15；w44⑧ 增补九 G 销案表销案 4 项、
/// ShadowProjection 改述→11）。
#[test]
fn geoset_unsupported_registry_w42() {
    let names: Vec<&'static str> = GEOSET_UNSUPPORTED
        .iter()
        .map(|v| {
            // 变体无名字段——用 evidence 串首段做身份锚。
            let e = v.evidence();
            e.split('：').next().unwrap_or(e)
        })
        .collect();
    // 销案确认：旧项名串不再出现。
    for stale in [
        "体不在档）",
        "FUN_6f727010 返回值（raw e0300k 伪码 void）",
        // w44⑥：放置·变换·吸附·发射序已落——变换步矩阵原语洞条目销案。
        "增补五 R+消费注记六",
        "增补五 S+消费注记六",
    ] {
        assert!(
            !names.iter().any(|n| n.contains(stale)),
            "已销案项残留：{stale}"
        );
    }
    // w43① 增补五改述项在册（增补五 X 节；T 节项已由 W13 增补十一 F.5 与 W14/W15 增补十二 D 销案；
    // R/S 两项=w44⑥ 销案；W 节项=CliffWaterNibbleRebuild 已 w44② 契约 2 落码销案）。
    for want in ["E-0300 增补五 X"] {
        assert!(
            GEOSET_UNSUPPORTED
                .iter()
                .any(|v| v.evidence().contains(want)),
            "增补五改述项缺失：{want}"
        );
    }
    // w44⑧／w44⑫／w44⑭ 销案项不在册，ShadowProjection 同步 W10/W11 静态 GL 站闭合＋J6 残余。
    for gone in [
        "E-0300 增补八 E 节仍缺①",
        "E-0300 增补八 E 节仍缺③",
        "E-0300 增补八 E 节仍缺⑤⑥",
        "E-0300 增补八 E 节仍缺⑦⑧",
        "6f0c44a0",
        "余=+0x154/+0x158 装载写方",
        "余水体每块网格几何",
    ] {
        assert!(
            !GEOSET_UNSUPPORTED
                .iter()
                .any(|v| v.evidence().contains(gone)),
            "已销案项残留：{gone}"
        );
    }
    assert!(
        GEOSET_UNSUPPORTED
            .iter()
            .any(|v| v.evidence().contains("数据面已落") && v.evidence().contains("GL 站") && v.evidence().contains("J6")),
        "ShadowProjection 改述缺失"
    );
    // 增补五销案项不在册（SlotNormalFill/TileTableLetterPath/CliffTypeHeight/
    // WaterGeom）。
    for gone in [
        "增补四未决①",
        "增补四 L：'S' 三档",
        "增补四 M：展开序钉",
        "E-0300 增补五 W",
    ] {
        assert!(
            !GEOSET_UNSUPPORTED
                .iter()
                .any(|v| v.evidence().contains(gone)),
            "已销案项残留：{gone}"
        );
    }
    assert_eq!(GEOSET_UNSUPPORTED.len(), 8);
}
