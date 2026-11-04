//! 地形 3D 单测：几何、UV 方向、水面、荒芜、取景。
//!
//! 这些断言不依赖游戏安装目录——用合成地形就能把"哪个角接哪块贴图"钉死，
//! 真语料的形状一致性在 `tests/terrain3d_corpus.rs`。

use w3formats::w3e::TilePoint;

use super::geom::{normal_at, tile_blight};
use super::*;
use crate::terrain_art::BLOCK_PX;

fn tp(height: i16, water_raw: u16, texture: u8, variation: u8) -> TilePoint {
    TilePoint {
        ground_height: height,
        water_raw,
        texture_flags: texture,
        variations: variation,
        layer_cliff: 0,
    }
}

/// 平地 `w×h` 个 tilepoint（= (w-1)×(h-1) 个地块）
fn flat(w: usize, h: usize) -> Terrain {
    Terrain {
        format_version: 11,
        base_tileset: b'C',
        custom_tileset: false,
        ground_tilesets: vec![*b"Cdrt"],
        cliff_tilesets: vec![],
        width: w,
        height: h,
        offset_left: 0.0,
        offset_bottom: 0.0,
        cells: vec![tp(0x2000, 0, 0, 0); w * h],
    }
}

/// UV 方向：区块的**北边**贴页顶、**东边**贴块右。
/// 反了的话整张地形会上下颠倒，而俯视图里河流形状对称度不低，肉眼很难抓
#[test]
fn ground_quad_maps_north_to_block_top() {
    let t = flat(2, 2);
    let q = ground_quad(&t, 0, 0, ([0.1, 0.2], [0.9, 0.8]), 0.0, 1.0, false);

    // 西南角：世界 (0, 0)，取块左下
    assert_eq!(q[0].p, [0.0, 0.0, 0.0]);
    assert!((q[0].uv[0] - 0.1).abs() < 1e-6, "{:?}", q[0].uv);
    assert!((q[0].uv[1] - 0.8).abs() < 1e-6, "{:?}", q[0].uv);

    // 东南角：x 到东边界，仍取块下边
    assert_eq!(q[1].p, [TILE_SIZE, 0.0, 0.0]);
    assert!((q[1].uv[0] - 0.9).abs() < 1e-6);
    assert!((q[1].uv[1] - 0.8).abs() < 1e-6);

    // 西北角：y 到北边界，取块上边
    assert_eq!(q[2].p, [0.0, TILE_SIZE, 0.0]);
    assert!((q[2].uv[1] - 0.2).abs() < 1e-6);

    // 东北角：两个边界都是右/上
    assert_eq!(q[3].p, [TILE_SIZE, TILE_SIZE, 0.0]);
    assert!((q[3].uv[0] - 0.9).abs() < 1e-6);
    assert!((q[3].uv[1] - 0.2).abs() < 1e-6);
}

/// 高度取自 tilepoint 的 `z_world`（`/32` 换算），不是原始值
#[test]
fn corner_height_uses_world_units() {
    let mut t = flat(2, 2);
    t.cells[0].ground_height = 0x2000 + 320; // +10 世界单位
    let q = ground_quad(&t, 0, 0, ([0.0, 0.0], [1.0, 1.0]), 0.0, 1.0, false);
    assert!((q[0].p[2] - 10.0).abs() < 1e-3, "{:?}", q[0].p);
    assert_eq!(q[3].p[2], 0.0);
}

/// 法线朝低处倾斜：西高东低的地面，法线 x 分量为正（指向东、朝上）
#[test]
fn normal_tilts_away_from_uphill() {
    let mut t = flat(3, 2);
    t.cells[0].ground_height = 0x2000 + 640; // 西侧高 20 世界单位
    let n = normal_at(&t, 1, 0);
    assert!(n[0] > 1e-3, "坡面法线应朝东偏，实际 {n:?}");
    assert!(n[2] > 0.0, "法线必须朝上，实际 {n:?}");
    // 平地：法线就是正上方
    let flat_n = normal_at(&flat(3, 3), 1, 1);
    assert!((flat_n[2] - 1.0).abs() < 1e-5, "{flat_n:?}");
}

/// 水面是独立一层：高度取水面、不是水底
#[test]
fn water_layer_floats_above_the_bed() {
    let mut t = flat(2, 2);
    for c in &mut t.cells {
        c.texture_flags = 0x40; // 水
        c.ground_height = 0x2000; // 水底 0
        c.water_raw = 0x2000 + 3200; // 水面 +100
    }
    let q = water_quad(&t, 0, 0, deepest_water(&t)).expect("全水地块该有水面");
    for gv in &q.corners {
        assert!((gv.p[2] - 100.0).abs() < 1e-2, "{:?}", gv.p);
    }
    // 干地没有水面
    assert!(water_quad(&flat(2, 2), 0, 0, 1.0).is_none());
}

/// 岸边的角用水底高度：水面顺着岸线收窄，而不是给整块陆地糊一层水膜
#[test]
fn water_follows_the_shoreline() {
    let mut t = flat(2, 2);
    t.cells[0].texture_flags = 0x40;
    t.cells[0].water_raw = 0x2000 + 1600; // 水面 +50
    let q = water_quad(&t, 0, 0, 50.0).expect("有个角是水，就该画水面");
    assert!((q.corners[0].p[2] - 50.0).abs() < 1e-2, "西南角是水面");
    assert_eq!(q.corners[3].p[2], 0.0, "东北角是陆地，该用水底高度");
}

/// 荒芜地块单独成批：四角多数决，3 个荒芜角才算
#[test]
fn blight_uses_majority_of_corners() {
    let mut t = flat(2, 2);
    for i in [0, 1, 2] {
        t.cells[i].texture_flags |= 0x20;
    }
    assert!(tile_blight(&t, 0, 0), "3/4 角荒芜应判荒芜");
    t.cells[2].texture_flags &= !0x20;
    assert!(!tile_blight(&t, 0, 0), "2/4 角荒芜不算");
}

/// 端到端：一张四象限四色的贴图，正俯视渲染后四个象限各自对上。
///
/// 这条把「v 翻转」「u 翻转」「块内 UV 偏移」三个坑一起钉死——
/// 只断言"画面不是空白"的测试，翻转了也照样过。
#[test]
fn top_down_render_keeps_texture_orientation() {
    // 页 256²（4×4 块），variation=0 → 块 (0,0)，即页左上 64×64。
    // 块内四象限分别是 红 / 绿 / 蓝 / 黄，对应 西北 / 东北 / 西南 / 东南
    const PAGE: u32 = 256;
    let mut px = vec![0u8; (PAGE * PAGE * 4) as usize];
    let quad = [
        (0, 0, [255, 0, 0]),
        (32, 0, [0, 255, 0]),
        (0, 32, [0, 0, 255]),
        (32, 32, [255, 255, 0]),
    ];
    for (ox, oy, c) in quad {
        for y in oy..oy + 32 {
            for x in ox..ox + 32 {
                let i = ((y * PAGE + x) * 4) as usize;
                px[i] = c[0];
                px[i + 1] = c[1];
                px[i + 2] = c[2];
                px[i + 3] = 255;
            }
        }
    }
    assert_eq!(PAGE, BLOCK_PX * 4, "页尺寸与变体块边长要对得上");

    let art = crate::terrain_art::TileArt::from_raw_pages(vec![Some((PAGE, PAGE, px))]);
    let t = flat(2, 2);
    let opts = Options {
        width: 256,
        height: 256,
        yaw_deg: 90.0,   // 东朝右
        pitch_deg: 89.0, // 正俯视（90 是奇点，方向轴的叉积退化）
        ..Default::default()
    };
    let (img, stats) = render(&t, Some(&art), &opts);
    assert_eq!(stats.ground_triangles, 2);
    assert_eq!(stats.textured_tiles, 1);

    // 地块在画面里居中占满（斜投影下略缩），取 ±10% 处采样
    let at = |fx: f32, fy: f32| {
        img.pixel(
            (img.width as f32 * fx) as u32,
            (img.height as f32 * fy) as u32,
        )
    };
    let near = |a: Rgba, b: [u8; 3]| {
        (a.r as i32 - b[0] as i32).abs() < 40
            && (a.g as i32 - b[1] as i32).abs() < 40
            && (a.b as i32 - b[2] as i32).abs() < 40
    };
    assert!(
        near(at(0.40, 0.40), [255, 0, 0]),
        "西北应是红，实际 {:?}",
        at(0.40, 0.40)
    );
    assert!(
        near(at(0.60, 0.40), [0, 255, 0]),
        "东北应是绿，实际 {:?}",
        at(0.60, 0.40)
    );
    assert!(
        near(at(0.40, 0.60), [0, 0, 255]),
        "西南应是蓝，实际 {:?}",
        at(0.40, 0.60)
    );
    assert!(
        near(at(0.60, 0.60), [255, 255, 0]),
        "东南应是黄，实际 {:?}",
        at(0.60, 0.60)
    );
}

/// 无美术时回退程序配色：照样出几何，只是没有贴图
#[test]
fn render_without_art_falls_back_to_solid() {
    let t = flat(3, 3);
    let opts = Options {
        width: 128,
        height: 128,
        ..Default::default()
    };
    let (img, stats) = render(&t, None, &opts);
    assert_eq!(stats.fallback_tiles, 4);
    assert_eq!(stats.textured_tiles, 0);
    assert_eq!(stats.ground_triangles, 8);
    // 中央必然有地面像素（背景是近黑，地块色是绿的）
    let mid = img.pixel(64, 64);
    assert!(mid.g > 40, "中央该有地面色，实际 {mid:?}");
}

/// 取景：整张地图的八个角投影后都落在画布内
#[test]
fn framing_fits_the_whole_map() {
    let t = flat(5, 5);
    for (yaw, pitch) in [(35.0, 52.0), (90.0, 89.0), (0.0, 20.0)] {
        let opts = Options {
            width: 300,
            height: 300,
            yaw_deg: yaw,
            pitch_deg: pitch,
            ..Default::default()
        };
        let view = View::new(yaw, pitch);
        let frame = framing(&t, &view, &opts);
        for x in [0.0, 4.0 * TILE_SIZE] {
            for y in [0.0, 4.0 * TILE_SIZE] {
                let p = view.project([x, y, 0.0]);
                let (sx, sy) = (p[0] * frame.scale + frame.ox, frame.oy - p[1] * frame.scale);
                assert!(
                    (-1.0..=301.0).contains(&sx) && (-1.0..=301.0).contains(&sy),
                    "yaw {yaw} pitch {pitch}: ({x},{y}) 落到 ({sx:.1},{sy:.1}) 出框"
                );
            }
        }
    }
}
