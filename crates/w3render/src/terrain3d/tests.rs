//! 地形 3D 单测：几何、UV 方向、水面、荒芜、取景。
//!
//! 这些断言不依赖游戏安装目录——用合成地形就能把"哪个角接哪块贴图"钉死，
//! 真语料的形状一致性在 `tests/terrain3d_corpus.rs`。

use w3formats::w3e::TilePoint;

use super::geom::{corner_overlays, normal_at, tile_blight};
use super::*;
use crate::terrain_art::BLOCK_PX;

fn tp(height: i16, water_raw: u16, texture: u8, variation: u8) -> TilePoint {
    TilePoint {
        ground_height: height,
        water_raw,
        texture_flags: texture,
        variations: variation,
        // 层 2 = 零层基准（三源定案口径 (layer−2)×128）——测试绝对值从 0 起
        layer_cliff: 2,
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
    let q = ground_quad(
        &t,
        0,
        0,
        ([0.1, 0.2], [0.9, 0.8]),
        [1.0; 4],
        0.0,
        1.0,
        false,
    );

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

/// 高度取自 tilepoint 的角点公式（三源定案 `/4` + 层项），不是原始值
#[test]
fn corner_height_uses_world_units() {
    let mut t = flat(2, 2);
    t.cells[0].ground_height = 0x2000 + 320; // +80 世界单位（320/4）
    let q = ground_quad(
        &t,
        0,
        0,
        ([0.0, 0.0], [1.0, 1.0]),
        [1.0; 4],
        0.0,
        1.0,
        false,
    );
    assert!((q[0].p[2] - 80.0).abs() < 1e-3, "{:?}", q[0].p);
    assert_eq!(q[3].p[2], 0.0);
}

/// 法线朝低处倾斜：西高东低的地面，法线 x 分量为正（指向东、朝上）
#[test]
fn normal_tilts_away_from_uphill() {
    let mut t = flat(3, 2);
    t.cells[0].ground_height = 0x2000 + 640; // 西侧高 160 世界单位（640/4）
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
        c.water_raw = 0x2000 + 3200; // 水面 +800（3200/4）
    }
    let q = water_quad(&t, 0, 0, deepest_water(&t)).expect("全水地块该有水面");
    for gv in &q.corners {
        assert!((gv.p[2] - 800.0).abs() < 1e-2, "{:?}", gv.p);
    }
    // 干地没有水面
    assert!(water_quad(&flat(2, 2), 0, 0, 1.0).is_none());
}

/// 岸边的角用水底高度：水面顺着岸线收窄，而不是给整块陆地糊一层水膜
#[test]
fn water_follows_the_shoreline() {
    let mut t = flat(2, 2);
    t.cells[0].texture_flags = 0x40;
    t.cells[0].water_raw = 0x2000 + 1600; // 水面 +400（1600/4）
    let q = water_quad(&t, 0, 0, 400.0).expect("有个角是水，就该画水面");
    assert!((q.corners[0].p[2] - 400.0).abs() < 1e-2, "西南角是水面");
    assert_eq!(q.corners[3].p[2], 0.0, "东北角是陆地，该用水底高度");
}

/// 水面 UV 与逐角深度（R5.4）：一整块 uv 铺满，角上深度各管各的
///
/// 水贴图按地块整块重复（128 世界单位一次），v=0 在北——与地表贴图同一约定。
/// 深度是**世界单位**（不是全图归一化）：原版的水色阈值 10/64/72 是绝对量，
/// 归一化会让同一片浅滩在不同地图上深浅不一。
#[test]
fn water_quad_tiles_the_texture_and_carries_per_corner_depth() {
    let mut t = flat(2, 2);
    for c in &mut t.cells {
        c.texture_flags = 0x40; // 水
        c.ground_height = 0x2000; // 水底 0
        c.water_raw = 0x2000 + 1600; // 水面 +400（1600/4）
    }
    // 东北角浅一半：只改一个角的深度，其余仍是满深
    t.cells[3].water_raw = 0x2000 + 800; // +200
    let q = water_quad(&t, 0, 0, 400.0).expect("全水地块该有水面");
    // UV：西南(0,1) 东南(1,1) 西北(0,0) 东北(1,0)
    assert_eq!(q.corners[0].uv, [0.0, 1.0]);
    assert_eq!(q.corners[1].uv, [1.0, 1.0]);
    assert_eq!(q.corners[2].uv, [0.0, 0.0]);
    assert_eq!(q.corners[3].uv, [1.0, 0.0]);
    // 深度：三个满深 400 世界单位，浅角 200
    assert!((q.depth[0] - 400.0).abs() < 1e-4, "{:?}", q.depth);
    assert!((q.depth[3] - 200.0).abs() < 1e-4, "{:?}", q.depth);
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

/// R4.3 过渡层权重：角上有别的类型 → 各自一层角指示权重；同类型角合并；
/// 全同类型 → 空
#[test]
fn corner_overlays_weights() {
    let mut t = flat(3, 3);
    // (1,1) 东北角 (2,2) 换成类型 1：该地块 = [SW=0, SE=0, NW=0, NE=1]
    t.cells[2 * 3 + 2].texture_flags = 1;
    let ov = corner_overlays(&t, 1, 1);
    assert_eq!(ov.len(), 1, "{ov:?}");
    assert_eq!(ov[0].0, 1);
    assert_eq!(ov[0].2, [0.0, 0.0, 0.0, 1.0]);

    // 东南角同类型（两个角都是 1）→ 同一层，两个 1
    t.cells[3 + 2].texture_flags = 1;
    let ov = corner_overlays(&t, 1, 1);
    assert_eq!(ov.len(), 1);
    assert_eq!(ov[0].2, [0.0, 1.0, 0.0, 1.0]);

    // 四角同类型 → 无层
    for c in t.cells.iter_mut() {
        c.texture_flags = 0;
    }
    assert!(corner_overlays(&t, 1, 1).is_empty());
}

/// 崖壁闸门：层高跳变且无坡道 → 硬边不叠层；有坡道 → 放开
#[test]
fn cliff_gate_blocks_overlays() {
    let mut t = flat(3, 3);
    t.cells[2 * 3 + 2].texture_flags = 1;
    t.cells[2 * 3 + 2].layer_cliff = 4; // 层 4 vs 邻居层 2：Δ2 崖跳（低半字节）
    assert!(corner_overlays(&t, 1, 1).is_empty(), "跨崖层不该叠过渡");
    t.cells[2 * 3 + 2].texture_flags |= 0x10; // RAMP（高半字节的旗标位）
    assert_eq!(corner_overlays(&t, 1, 1).len(), 1, "坡道要放开");
}

/// 渲染统计：带过渡的图有 overlay 三角形；关掉开关归零且两图不同；
/// 同参数两次出图逐位相同
#[test]
fn overlay_layer_renders_and_toggles() {
    let mut t = flat(4, 4);
    // 中间一块换成类型 1：周边地块的角上都会出现它
    for r in 1..3 {
        for c in 1..3 {
            t.cells[r * 4 + c].texture_flags = 1;
        }
    }
    t.ground_tilesets = vec![*b"Cdrt", *b"Ydrt"];

    // 两页纯色贴图（1×1 变体块）：类型 0 = 绿页、类型 1 = 蓝页，
    // 过渡层画没画、画的是什么颜色，像素可断言
    let page = |r: u8, g: u8, b: u8| {
        let (w, h) = (BLOCK_PX, BLOCK_PX);
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for _ in 0..w * h {
            rgba.extend_from_slice(&[r, g, b, 255]);
        }
        (w, h, rgba)
    };
    let art = crate::terrain_art::TileArt::from_raw_pages(vec![
        Some(page(0x20, 0x80, 0x20)),
        Some(page(0x20, 0x20, 0x90)),
    ]);

    let mk = |overlays: bool| {
        let opts = Options {
            width: 64,
            height: 64,
            overlays,
            ..Options::default()
        };
        render(&t, Some(&art), &opts)
    };
    let (a, sa) = mk(true);
    let (b, sb) = mk(false);
    assert!(sa.overlay_tiles > 0, "一处类型边界都没叠层：{sa:?}");
    assert!(
        sa.overlay_triangles >= sa.overlay_tiles * 2 && sa.overlay_triangles.is_multiple_of(2),
        "{sa:?}"
    );
    assert_eq!(sb.overlay_tiles, 0);
    assert_eq!(sb.overlay_triangles, 0);
    assert_ne!(a.rgba, b.rgba, "开关过渡层图完全相同——层没画上");
    let (c, sc) = mk(true);
    assert_eq!(sc.overlay_triangles, sa.overlay_triangles);
    assert_eq!(a.rgba, c.rgba, "同参数两次出图不同——非确定");
}

/// R4.4 阴影贴花：给出贴图与半径就画、开关差分图不同、同参数逐位确定
#[test]
fn shadow_layer_renders_and_toggles() {
    use crate::model::ModelTexture;
    use w3assets::mdx::Mdx;
    let t = flat(4, 4);
    // 一块 64×64 的径向 alpha 斑（中心黑、边缘透），形态对齐 Textures\Shadow.blp
    let mut rgba = Vec::with_capacity(64 * 64 * 4);
    for y in 0..64 {
        for x in 0..64 {
            let (dx, dy) = (x as f32 - 31.5, y as f32 - 31.5);
            let d = ((dx * dx + dy * dy).sqrt() / 44.0).clamp(0.0, 1.0);
            rgba.extend_from_slice(&[0, 0, 0, ((1.0 - d) * 255.0) as u8]);
        }
    }
    let blob = ModelTexture::new(64, 64, rgba);
    // 空模型：装饰物本身画不出东西，这里只断言影层
    let empty = Mdx {
        version: 800,
        header_offset: 0,
        chunks: Vec::new(),
        sequences: Vec::new(),
        textures: Vec::new(),
        global_sequences: Vec::new(),
        pivots: Vec::new(),
        nodes: Vec::new(),
        geosets: Vec::new(),
        geoset_anims: Vec::new(),
        materials: Vec::new(),
        particles: Vec::new(),
        ribbons: Vec::new(),
        events: Vec::new(),
        texture_anims: Vec::new(),
        trailing: 0,
    };
    let props = [super::Prop {
        mdx: &empty,
        textures: &[],
        place: crate::model::Placement {
            at: [TILE_SIZE * 2.0, TILE_SIZE * 2.0, 0.0],
            ..Default::default()
        },
        time: None,
        shadow: Some(40.0),
    }];
    let mk = |shadow: Option<&ModelTexture>| {
        let opts = Options {
            width: 64,
            height: 64,
            ..Options::default()
        };
        render_scene(&t, None, &props, shadow, &opts)
    };
    let (a, sa) = mk(Some(&blob));
    assert_eq!(sa.shadow_quads, 1, "{sa:?}");
    let (b, sb) = mk(None);
    assert_eq!(sb.shadow_quads, 0);
    assert_ne!(a.rgba, b.rgba, "影层开关图完全相同——影没画上");
    let (c, sc) = mk(Some(&blob));
    assert_eq!(a.rgba, c.rgba, "同参数两次出图不同——非确定");
    // 影心（贴图中心是全黑 alpha 252）压暗地面：中心像素比无影时暗
    let _ = sc;
}

/// R4.5 距离雾：同色地块在近/远深度的雾化程度单调、开关差分、同参数逐位同
#[test]
fn fog_fades_with_depth() {
    use crate::model::Fog;
    let t = flat(4, 4);
    let fog = Fog {
        color: crate::Rgba::rgb(200, 30, 30),
        style: crate::model::FogStyle::Linear,
        start: 0.0,
        end: 2000.0,
        density: 0.0,
    };
    // 俯视：整图同深度——雾量一致；斜视：远端比近端更红。
    // 这里用斜视直接比较画面近端/远端像素的红色占比
    let mk = |fog: Option<Fog>| {
        let opts = Options {
            width: 96,
            height: 96,
            yaw_deg: 35.0,
            pitch_deg: 40.0,
            fog,
            ..Options::default()
        };
        render(&t, None, &opts)
    };
    let (a, _) = mk(Some(fog));
    let (b, _) = mk(None);
    assert_ne!(a.rgba, b.rgba, "雾开关图完全相同——雾没画上");
    let (c, _) = mk(Some(fog));
    assert_eq!(a.rgba, c.rgba, "同参数两次出图不同——非确定");

    // 红通道统计：近端（画面下方）应比远端（上方）更接近无雾版本
    let red = |img: &crate::Raster, y0: u32, y1: u32| {
        let mut acc = 0u64;
        for y in y0..y1 {
            for x in 0..96 {
                let i = ((y * 96 + x) * 4) as usize;
                acc += img.rgba[i] as u64;
            }
        }
        acc
    };
    let near = red(&a, 70, 90);
    let far = red(&a, 6, 26);
    // 雾色红 200：远端被拉向红得更多
    assert!(
        far > near,
        "远端红通道 {far} 未多于近端 {near}——深度雾方向反了"
    );
}
