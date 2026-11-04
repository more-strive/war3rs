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
        geoset_anims: Vec::new(),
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
                texture_track: Default::default(),
                alpha_track: Default::default(),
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

// ---- R2.5：网格动画（GEOA）与层动画 ----

use w3assets::mdx::track::{Interp, Key, Track};
use w3assets::mdx::GeosetAnim;

/// 一条线性 alpha 轨
fn alpha_track(keys: &[(u32, f32)]) -> Track<f32> {
    Track {
        interp: Interp::Linear,
        global_sequence: -1,
        keys: keys
            .iter()
            .map(|&(frame, value)| Key {
                frame,
                value,
                in_tan: 0.0,
                out_tan: 0.0,
            })
            .collect(),
    }
}

fn geoset_anim(alpha: f32, color: [f32; 3], track: Track<f32>) -> GeosetAnim {
    GeosetAnim {
        alpha,
        flags: 0,
        color,
        geoset_id: 0,
        alpha_track: track,
        color_track: Track::default(),
    }
}

/// 网格动画把整块隐掉时：不画、不进取景、统计里记为隐去；
/// 而**轨道范围之外**必须回到静态值（这条守着"Stand 里血渍消失"的坑）
#[test]
fn geoset_anim_hides_block_only_inside_its_track_range() {
    let mut mdx = mdx_with(quad(), FilterMode::None, false);
    mdx.geoset_anims = vec![geoset_anim(
        1.0,
        [1.0, 1.0, 1.0],
        alpha_track(&[(0, 1.0), (500, 0.0)]),
    )];

    let at = |f: f32| Options {
        frame: Some(f),
        ..Options::default()
    };

    // 轨内末帧：完全透明 → 整块不画
    let (img, stats) = render_static(&mdx, &[Some(red_texture())], &at(500.0));
    assert_eq!(stats.geosets_hidden, 1);
    assert_eq!(stats.triangles_drawn, 0);
    assert_eq!(
        img.pixel(img.width / 2, img.height / 2),
        at(500.0).background
    );

    // 轨外：回到静态 alpha=1.0，照常画
    let (img, stats) = render_static(&mdx, &[Some(red_texture())], &at(5000.0));
    assert_eq!(stats.geosets_hidden, 0);
    assert_eq!(stats.triangles_drawn, 2);
    assert!(img.pixel(img.width / 2, img.height / 2).r > 150);

    // 绑定姿势（无帧号）用静态值
    let (_, stats) = render_static(&mdx, &[Some(red_texture())], &Options::default());
    assert_eq!(stats.triangles_drawn, 2);
}

/// GEOA 的染色是乘法调制：0.5 灰 → 红色分量减半
#[test]
fn geoset_anim_tints_color() {
    let mut mdx = mdx_with(quad(), FilterMode::None, false);
    mdx.geoset_anims = vec![geoset_anim(1.0, [0.5, 0.5, 0.5], Track::default())];
    // 关光照，单独量染色系数（否则量到的是光照×染色）
    let opts = Options {
        shade: false,
        ..Options::default()
    };
    let (img, _) = render_static(&mdx, &[Some(red_texture())], &opts);
    let mid = img.pixel(img.width / 2, img.height / 2);
    assert!(
        (100..=160).contains(&mid.r),
        "半灰染色应把红色压到一半，实际 {mid:?}"
    );
}

/// 不透明层在层 alpha 变小时必须走混合路径，而不是被 alpha 测试整块丢掉
#[test]
fn layer_alpha_fades_instead_of_vanishing() {
    let mut mdx = mdx_with(quad(), FilterMode::None, false);
    mdx.materials[0].layers[0].alpha_track = alpha_track(&[(0, 1.0), (1000, 0.0)]);
    let opts = Options {
        frame: Some(500.0),
        ..Options::default()
    };
    let (img, _) = render_static(&mdx, &[Some(red_texture())], &opts);
    let mid = img.pixel(img.width / 2, img.height / 2);
    assert_ne!(mid, opts.background, "半透明的层不该被 alpha 测试丢掉");
    assert!(mid.r < 200, "半透明层不该画出满亮红，实际 {mid:?}");
}
