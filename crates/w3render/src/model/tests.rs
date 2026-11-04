//! 模型渲染的单测：不依赖真资产（构造最小网格），只验"几何/采样/混合"三件事。
//!
//! 真资产对齐放在 `w3cli mdx render` 与 ART3D 的人工比对里——像素级金标准
//! 留给 R1 落地后按模型逐个钉，单测这里守的是"不会静默画错"。

use w3assets::mdx::material::{FilterMode, Layer, Material};
use w3assets::mdx::{Geoset, Mdx};

use super::*;

/// 一个正面朝 +X、边长 2 的方块（两个三角面），UV 铺满
fn quad() -> Geoset {
    Geoset {
        vertices: vec![
            [0.0, -1.0, -1.0],
            [0.0, 1.0, -1.0],
            [0.0, 1.0, 1.0],
            [0.0, -1.0, 1.0],
        ],
        normals: vec![[1.0, 0.0, 0.0]; 4],
        face_type_groups: vec![4],
        face_groups: vec![6],
        faces: vec![0, 1, 2, 0, 2, 3],
        vertex_groups: vec![0; 4],
        matrix_groups: vec![1],
        matrix_indices: vec![0],
        material_id: 0,
        selection_group: 0,
        selection_flags: 0,
        bounds_radius: 2.0,
        min_extent: [0.0, -1.0, -1.0],
        max_extent: [0.0, 1.0, 1.0],
        uvs: vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
        trailing: 0,
    }
}

fn mdx_with(g: Geoset, filter: FilterMode, two_sided: bool) -> Mdx {
    Mdx {
        version: 800,
        header_offset: 0,
        chunks: Vec::new(),
        sequences: Vec::new(),
        textures: Vec::new(),
        global_sequences: Vec::new(),
        pivots: Vec::new(),
        nodes: Vec::new(),
        geosets: vec![g],
        materials: vec![Material {
            priority_plane: 0,
            flags: if two_sided {
                w3assets::mdx::material::flags::TWO_SIDED
            } else {
                0
            },
            layers: vec![Layer {
                filter_mode: filter,
                shading_flags: 0,
                texture_id: 0,
                texture_animation_id: -1,
                coord_id: 0,
                alpha: 1.0,
            }],
        }],
        trailing: 0,
    }
}

fn red_texture() -> ModelTexture {
    ModelTexture::new(2, 2, [255, 0, 0, 255].repeat(4))
}

/// 正面（相机在 +X）必须画得出来，且颜色来自贴图
#[test]
fn front_facing_quad_is_drawn() {
    let mdx = mdx_with(quad(), FilterMode::None, false);
    let texs = vec![Some(red_texture())];
    let (img, stats) = render_static(&mdx, &texs, &Options::default());

    assert_eq!(stats.triangles_drawn, 2);
    assert!(stats.layers_drawn >= 1);
    let center = img.pixel(img.width / 2, img.height / 2);
    assert!(center.r > 150, "中心像素应被红色贴图覆盖，实际 {center:?}");
    assert!(center.g < 80, "不应偏色，实际 {center:?}");
}

/// 背面剔除：不加双面标志时，从背后看应当空着——这条是防止"反正都能看见"
/// 把盾牌/披风的正反面问题掩盖掉
#[test]
fn back_face_is_culled_unless_two_sided() {
    let opts = Options {
        yaw_deg: 215.0,
        ..Options::default()
    };
    let mdx = mdx_with(quad(), FilterMode::None, false);
    let texs = vec![Some(red_texture())];
    let (img, _) = render_static(&mdx, &texs, &opts);
    let bg = opts.background;
    assert_eq!(img.pixel(img.width / 2, img.height / 2), bg, "背面应被剔除");

    let mdx2 = mdx_with(quad(), FilterMode::None, true);
    let (img2, _) = render_static(&mdx2, &texs, &opts);
    assert_ne!(
        img2.pixel(img2.width / 2, img2.height / 2),
        bg,
        "双面材质从背后也必须画出来"
    );
}

/// alpha 测试：透明像素不该被画（否则树叶/锁甲会糊成一片实心）
#[test]
fn alpha_test_discards_transparent_texels() {
    let clear = ModelTexture::new(2, 2, [0, 0, 0, 0].repeat(4));
    let mdx = mdx_with(quad(), FilterMode::Transparent, false);
    let (img, _) = render_static(&mdx, &[Some(clear)], &Options::default());
    let mid = img.pixel(img.width / 2, img.height / 2);
    assert_eq!(mid, Options::default().background, "全透明贴图不应留下像素");
}

/// 双线性 + repeat：同一张 2×2 图在 uv 平铺时应周期重复，而不是越界变黑
#[test]
fn texture_sampling_wraps() {
    let t = ModelTexture::new(2, 2, [255, 0, 0, 255].repeat(4));
    for u in [-1.5_f32, 0.25, 1.75, 12.5] {
        let c = t.sample(u, u);
        assert!(c.r > 200, "uv={u} 应采样到红色，实际 {c:?}");
    }
}

/// 光照系数不能让模型整体发黑：最暗也要有 0.5 以上的可见度
#[test]
fn shading_never_pitches_black() {
    let mut g = quad();
    g.normals = vec![[-1.0, 0.0, 0.0]; 4]; // 全部背光
    let mdx = mdx_with(g, FilterMode::None, true);
    let (img, _) = render_static(&mdx, &[Some(red_texture())], &Options::default());
    let mid = img.pixel(img.width / 2, img.height / 2);
    assert!(mid.r > 100, "背光面也应有可读亮度，实际 {mid:?}");
}
