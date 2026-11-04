//! 地形烘焙回归（原 terrain.rs 内嵌测试随 §4.1 拆分迁出，行为零变化）。

use super::*;
use w3formats::w3e::{TilePoint, TILE_SIZE};

/// 造一张 4×4 地块的小图：西半边平地，东半边抬高，中间一条水沟
fn toy_terrain() -> Terrain {
    let (w, h) = (5usize, 5usize); // tilepoint = 地块 + 1
    let mut cells = Vec::with_capacity(w * h);
    for row in 0..h {
        for col in 0..w {
            let raised = col >= 2;
            let water = col == 2;
            let ground_height = if raised { 0x2400 } else { 0x2000 };
            let water_raw = if water { 0x2100 } else { 0 };
            let mut tp = TilePoint {
                ground_height,
                water_raw,
                texture_flags: 0,
                variations: 0,
                layer_cliff: 0,
            };
            if water {
                tp.texture_flags |= 0x40; // tp_flag::WATER
            }
            if row == 0 && col == 0 {
                tp.texture_flags |= 0x20; // BLIGHT，验证调色分支被走到
            }
            cells.push(tp);
        }
    }
    Terrain {
        format_version: 11,
        base_tileset: b'A',
        custom_tileset: false,
        ground_tilesets: vec![*b"Adrt"],
        cliff_tilesets: vec![],
        width: w,
        height: h,
        offset_left: 0.0,
        offset_bottom: 0.0,
        cells,
    }
}

#[test]
fn image_size_follows_px_per_tile() {
    let t = toy_terrain();
    let img = bake(&t, BakeOptions::default());
    assert_eq!((img.width, img.height), (32, 32)); // 4 地块 × 8
    let img4 = bake(
        &t,
        BakeOptions {
            px_per_tile: 4,
            shading: false,
        },
    );
    assert_eq!((img4.width, img4.height), (16, 16));
}

#[test]
fn rgba_buffer_matches_dimensions() {
    let t = toy_terrain();
    let img = bake(&t, BakeOptions::default());
    assert_eq!(img.rgba.len(), (img.width * img.height * 4) as usize);
    // 全不透明
    assert!(img.rgba.chunks(4).all(|p| p[3] == 255));
}

#[test]
fn row_zero_is_north() {
    // 高地必须在图像右侧（col 2..4），这是 x 方向；y 方向本轮不做区分，
    // 改为断言 world_to_uv 的 v 轴翻转
    let t = toy_terrain();
    let img = bake(&t, BakeOptions::default());
    let south = img.world_to_uv([0.0, t.offset_bottom]);
    let north = img.world_to_uv([0.0, t.offset_bottom + 4.0 * TILE_SIZE]);
    assert!((south[1] - 1.0).abs() < 1e-5, "南边界 v 应为 1");
    assert!(north[1].abs() < 1e-5, "北边界 v 应为 0");
}

#[test]
fn raised_half_is_brighter_than_low_half() {
    let t = toy_terrain();
    let img = bake(
        &t,
        BakeOptions {
            px_per_tile: 8,
            shading: false, // 关光照，只比高度色
        },
    );
    let low = img.pixel(2, 16).r as i32;
    let high = img.pixel(30, 16).r as i32;
    assert!(high > low, "高地({high}) 应比低地({low}) 亮");
}

#[test]
fn water_column_is_bluish() {
    let t = toy_terrain();
    let img = bake(&t, BakeOptions::default());
    // col 2 是水沟，像素 x ≈ 16..24
    let p = img.pixel(19, 16);
    assert!(p.b > p.g && p.b > p.r, "水应当偏蓝: {p:?}");
}

#[test]
fn flat_map_does_not_produce_nan() {
    // 全部同高：归一化除零是这里最容易出的 panic/NaN 源
    let mut t = toy_terrain();
    for c in &mut t.cells {
        c.ground_height = 0x2000;
        c.water_raw = 0;
        c.texture_flags = 0;
    }
    let img = bake(&t, BakeOptions::default());
    // 整型缓冲区表达不了 NaN：它经 `as u8` 会塌成 0，表现为纯黑像素。
    // 所以这里查"没有任何像素的 RGB 全是 0"（alpha 恒为 255，不能拿它当依据）
    let black = img
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| p[0] == 0 && p[1] == 0 && p[2] == 0)
        .count();
    assert_eq!(black, 0, "平地不该出现纯黑像素（NaN 会塌成 0）");
    assert!(img.rgba[0] > 0, "平地底色不应为黑");
}

#[test]
fn bake_is_deterministic() {
    let t = toy_terrain();
    let a = bake(&t, BakeOptions::default());
    let b = bake(&t, BakeOptions::default());
    assert_eq!(a, b);
}

/// 真贴图路径：有图槽位出贴图色，水面照盖，无图槽位回退程序配色
#[test]
fn bake_with_art_uses_texture_where_present() {
    use crate::terrain_art::TileArt;
    use w3formats::w3e::TilePoint;

    // 4×4 地块：西半干、东半成片水（比 toy_terrain 的 1 格水沟采得到强水色）
    let (w, h) = (5usize, 5usize);
    let cells = (0..h * w)
        .map(|i| {
            let col = i % w;
            let mut tp = TilePoint {
                ground_height: 0x2000,
                water_raw: 0,
                texture_flags: 0,
                variations: 0,
                layer_cliff: 0,
            };
            if col >= 2 {
                tp.texture_flags = 0x40; // WATER
                tp.water_raw = 0x2100;
            }
            tp
        })
        .collect();
    let t = Terrain {
        format_version: 11,
        base_tileset: b'A',
        custom_tileset: false,
        ground_tilesets: vec![*b"Adrt", *b"Adrd"],
        cliff_tilesets: vec![],
        width: w,
        height: h,
        offset_left: 0.0,
        offset_bottom: 0.0,
        cells,
    };

    // 造一张 256² 页：16 个变体块各自纯色（变体 0 = 亮红）
    let (pw, ph) = (256u32, 256u32);
    let mut rgba = vec![0u8; (pw * ph * 4) as usize];
    for row in 0..4 {
        for col in 0..4 {
            for y in row * 64..(row + 1) * 64 {
                for x in col * 64..(col + 1) * 64 {
                    let i = ((y * pw + x) * 4) as usize;
                    rgba[i] = 0xD0;
                    rgba[i + 1] = (col * 40) as u8;
                    rgba[i + 2] = (row * 40) as u8;
                    rgba[i + 3] = 255;
                }
            }
        }
    }
    let art = TileArt::from_raw_pages(vec![Some((pw, ph, rgba)), None]); // 槽 1 故意缺图

    let opts = BakeOptions {
        px_per_tile: 8,
        shading: false,
    };
    let with_art = bake_with_art(&t, &art, opts);
    let plain = bake(&t, opts);

    // 干地（tile col 0）：应显出贴图红色块（变体 0 → RGB(0xD0,0,0)）
    let dry = with_art.pixel(3, 16);
    assert!(
        dry.r > 0xB0 && dry.g < 0x30 && dry.b < 0x30,
        "贴图色 {dry:?}"
    );
    assert_ne!(dry, plain.pixel(3, 16), "与程序配色应有分别");

    // 成片水中央（tile col 3）：水面盖过红贴图，蓝主导
    let water = with_art.pixel(27, 16);
    assert!(water.b > water.r, "水面盖过贴图 {water:?}");
}

/// 供混合测试：整页同色（每个变体块都是 (r,g,b)）
fn solid_page(r: u8, g: u8, b: u8) -> (u32, u32, Vec<u8>) {
    (
        256,
        256,
        std::iter::repeat_n([r, g, b, 255], 256 * 256)
            .flatten()
            .collect(),
    )
}

/// 供混合测试：西列类型 0（红）、东列类型 1（蓝），边界在 tilepoint 列 2。
/// `layer_east` 给东半层高，`ramp` 在边界列立 RAMP 标志
fn boundary_terrain(layer_east: u8, ramp: bool) -> Terrain {
    use w3formats::w3e::TilePoint;
    let (w, h) = (5usize, 5usize);
    let cells = (0..h * w)
        .map(|i| {
            let col = i % w;
            let east = col >= 2;
            let mut tp = TilePoint {
                ground_height: if east && layer_east > 0 {
                    0x2000 + 0x80 * layer_east as i16
                } else {
                    0x2000
                },
                water_raw: 0,
                texture_flags: east as u8, // 低 4 位 = 类型索引
                variations: 0,
                layer_cliff: if east { layer_east } else { 0 },
            };
            if ramp && (col == 1 || col == 2) {
                tp.texture_flags |= 0x10; // RAMP
            }
            tp
        })
        .collect();
    Terrain {
        format_version: 11,
        base_tileset: b'A',
        custom_tileset: false,
        ground_tilesets: vec![*b"Adrt", *b"Adrd"],
        cliff_tilesets: vec![],
        width: w,
        height: h,
        offset_left: 0.0,
        offset_bottom: 0.0,
        cells,
    }
}

fn boundary_art() -> crate::terrain_art::TileArt {
    use crate::terrain_art::TileArt;
    TileArt::from_raw_pages(vec![
        Some(solid_page(0xD0, 0, 0)), // 类型 0 = 红
        Some(solid_page(0, 0, 0xD0)), // 类型 1 = 蓝
    ])
}

/// 四角混合：类型边界上应出现红→蓝的连续渐变，两侧深处纯净
#[test]
fn corner_blend_smooths_type_boundary() {
    let t = boundary_terrain(0, false);
    let art = boundary_art();
    let img = bake_with_art(
        &t,
        &art,
        BakeOptions {
            px_per_tile: 8,
            shading: false,
        },
    );
    // 两侧深处纯净
    let west = img.pixel(4, 16);
    let east = img.pixel(28, 16);
    assert!(west.r > 0xB0 && west.b < 0x20, "西侧应纯红 {west:?}");
    assert!(east.b > 0xB0 && east.r < 0x20, "东侧应纯蓝 {east:?}");
    // 跨边界（px 8→20）红色单调衰减：软过渡而非硬切
    let rs: [u8; 5] = [8, 12, 16, 20, 24].map(|px| img.pixel(px, 16).r);
    assert!(
        rs.windows(2).all(|w| w[0] >= w[1]) && rs[0] > rs[4],
        "红分量应随 x 单调不增且两侧有别: {rs:?}"
    );
    // 边界正中应两侧色素都有（真正的混合区）
    let mid = img.pixel(12, 16);
    assert!(mid.r > 0x10 && mid.b > 0x10, "边界中点应是红蓝混合 {mid:?}");
}

/// 崖壁闸门：层高跳变处不混合，边界保持硬切（立面不糊）
#[test]
fn cliff_edge_stays_hard() {
    let t = boundary_terrain(1, false); // 东半抬一层，无坡道
    let art = boundary_art();
    let img = bake_with_art(
        &t,
        &art,
        BakeOptions {
            px_per_tile: 8,
            shading: false,
        },
    );
    // 边界两侧都应纯净：px 15（西侧最后一格）纯红、px 16（东侧第一格）纯蓝
    let west = img.pixel(15, 16);
    let east = img.pixel(16, 16);
    assert!(west.r > 0xB0 && west.b < 0x20, "崖西应纯红 {west:?}");
    assert!(east.b > 0xB0 && east.r < 0x20, "崖东应纯蓝 {east:?}");
}

/// 坡道例外：RAMP 是连接两层的斜面，闸门必须放开让过渡混起来
#[test]
fn ramp_allows_blend_across_layers() {
    let t = boundary_terrain(1, true);
    let art = boundary_art();
    let img = bake_with_art(
        &t,
        &art,
        BakeOptions {
            px_per_tile: 8,
            shading: false,
        },
    );
    let mid = img.pixel(12, 16);
    assert!(mid.r > 0x10 && mid.b > 0x10, "坡道上应是红蓝混合 {mid:?}");
}

/// 混合路径缺图分两档：单类型硬取缺图 → 整像素回退程序配色
/// （与 `bake` 逐字节一致）；多类型混合缺图角 → `tile_color` 色相顶上，
/// 过渡保持连续（缺口不成硬缝）。此前只有硬取档被测过
#[test]
fn blend_with_missing_art_fills_hue_not_hard_seam() {
    let t = boundary_terrain(0, false); // 同层，边界混开
    let art = TileArt::from_raw_pages(vec![
        Some(solid_page(0xD0, 0, 0)), // 类型 0 = 红（有图）
        None,                         // 类型 1 缺图
    ]);
    let opts = BakeOptions {
        px_per_tile: 8,
        shading: false,
    };
    let img = bake_with_art(&t, &art, opts);
    let plain = bake(&t, opts);

    // 东侧深处单类型 → 硬取缺图 → 整像素回退，与程序配色逐字节一致
    assert_eq!(img.pixel(28, 16), plain.pixel(28, 16));

    // 边界中点：红贴图 × tile_color(1)（深土，红分量 0x5A）按角权重混——
    // 红被稀释（不再是纯红）但贡献仍在（明显高于程序配色的绿系），
    // 缺图角平滑参与而非把过渡撕成两半
    let mid = img.pixel(12, 16);
    assert!(mid.r > 0x80 && mid.r < 0xD0, "红应被稀释但仍有贡献 {mid:?}");
    assert_ne!(mid, plain.pixel(12, 16));
}
