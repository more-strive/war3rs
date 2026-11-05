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
        particles: Vec::new(),
        ribbons: Vec::new(),
        events: Vec::new(),
        texture_anims: Vec::new(),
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

// ---------------- 世界摆放（R4.1） ----------------

/// 两条路径必须给出同一张图。
///
/// `place::draw` 的自适应取景是照着 `render_static` 写的——这份重复**故意留着**
/// （那边还要管 `only_geoset`/包围盒统计，合成一个函数会把两边都搅浑），
/// 用这条断言把它们钉死：任何一边偷偷改了光照起点、混合趟序或 alpha 测试，
/// 这里立刻红。
#[test]
fn placement_matches_render_static() {
    let mdx = mdx_with(quad(), FilterMode::Blend, false);
    let texs = vec![Some(red_texture())];
    let opts = Options {
        width: 48,
        height: 48,
        ..Default::default()
    };
    let (want, want_stats) = render_static(&mdx, &texs, &opts);

    let view = View::new(opts.yaw_deg, opts.pitch_deg);
    let mut target = Target::new(opts.width, opts.height, opts.background);
    let (got_stats, _) = place::draw(
        &mut target,
        &view,
        None,
        &mdx,
        &texs,
        Placement::default(),
        None,
        opts.shade,
    );

    assert_eq!(want_stats.triangles_drawn, got_stats.triangles_drawn);
    assert_eq!(want_stats.layers_drawn, got_stats.layers_drawn);
    let mut worst = 0i32;
    for (a, b) in want.rgba.iter().zip(target.rgba.iter()) {
        worst = worst.max((*a as i32 - *b as i32).abs());
    }
    // 允许 1 的量化差：法线过一遍归一化会动最后的 ulp
    assert!(worst <= 1, "两条渲染路径不一致，最大通道差 {worst}");
}

/// 摆放的偏移必须真的把模型挪到屏幕上别处（而不是"算了一遍没用上"）
#[test]
fn placement_offset_moves_the_model_on_screen() {
    let mdx = mdx_with(quad(), FilterMode::None, true);
    let texs = vec![Some(red_texture())];
    // 相机在 +X 正对原点：right = +Y，于是 at 的 y 分量直接就是屏幕 x
    let view = View::new(0.0, 0.0);
    let screen = Screen {
        scale: 2.0,
        ox: 60.0,
        oy: 60.0,
    };
    let ink_x = |at: [f32; 3]| -> f32 {
        let mut target = Target::new(120, 120, Rgba::rgb(0, 0, 0));
        let place = Placement {
            at,
            yaw: 0.0,
            scale: 1.0,
        };
        place::draw(
            &mut target,
            &view,
            Some(screen),
            &mdx,
            &texs,
            place,
            None,
            true,
        );
        let mut sum = 0.0;
        let mut n = 0.0;
        for y in 0..target.height {
            for x in 0..target.width {
                if target.pixel(x, y) != Rgba::rgb(0, 0, 0) {
                    sum += x as f32;
                    n += 1.0;
                }
            }
        }
        assert!(n > 0.0, "模型没画出来（at = {at:?}）");
        sum / n
    };
    let (a, b) = (ink_x([0.0, 0.0, 0.0]), ink_x([0.0, 6.0, 0.0]));
    assert!(
        (b - a - 12.0).abs() < 1.5,
        "移动 6 世界单位 × 2 px/单位应右移 12 px，实际 {:.2}",
        b - a
    );
}

/// 缩放要作用在**世界**尺寸上：0.5 倍的模型投到同一取景只占 1/4 面积
#[test]
fn placement_scale_shrinks_the_footprint() {
    let mdx = mdx_with(quad(), FilterMode::None, true);
    let texs = vec![Some(red_texture())];
    let view = View::new(0.0, 0.0);
    let screen = Screen {
        scale: 20.0,
        ox: 128.0,
        oy: 128.0,
    };
    let area = |scale: f32| -> u32 {
        let mut target = Target::new(256, 256, Rgba::rgb(0, 0, 0));
        place::draw(
            &mut target,
            &view,
            Some(screen),
            &mdx,
            &texs,
            Placement {
                at: [0.0, 0.0, 0.0],
                yaw: 0.0,
                scale,
            },
            None,
            false,
        );
        (0..target.height)
            .flat_map(|y| (0..target.width).map(move |x| (x, y)))
            .filter(|(x, y)| target.pixel(*x, *y) != Rgba::rgb(0, 0, 0))
            .count() as u32
    };
    let (big, small) = (area(1.0), area(0.5));
    let ratio = small as f32 / big as f32;
    assert!(
        (0.20..=0.30).contains(&ratio),
        "0.5 倍缩放的覆盖面积应约为 1/4，实际 {ratio:.3}（{small}/{big}）"
    );
}

/// 整块出画就整块跳过——一张图上千个装饰物，这个短路决定了出图时间
#[test]
fn placement_off_screen_is_skipped() {
    let mdx = mdx_with(quad(), FilterMode::None, true);
    let texs = vec![Some(red_texture())];
    let view = View::new(0.0, 0.0);
    let mut target = Target::new(64, 64, Rgba::rgb(0, 0, 0));
    let (stats, _) = place::draw(
        &mut target,
        &view,
        Some(Screen {
            scale: 1.0,
            ox: 32.0,
            oy: 32.0,
        }),
        &mdx,
        &texs,
        Placement {
            // 相机在 +X 看向原点，往 +Y 推 500 世界单位就整块出画了
            at: [0.0, 500.0, 0.0],
            yaw: 0.0,
            scale: 1.0,
        },
        None,
        true,
    );
    assert_eq!(stats.triangles_drawn, 0);
    assert_eq!(stats.geosets_drawn, 0);
    // 画布一个像素都没动
    assert!(target
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .all(|p| *p == [0, 0, 0, 255]));
}

/// 绕 Z 转 180° 的模型，正面朝向要翻过来——不平移、不缩放，只转
#[test]
fn placement_yaw_flips_facing() {
    let mdx = mdx_with(quad(), FilterMode::None, false);
    let texs = vec![Some(red_texture())];
    // 相机在 +X 正对原点：不转时正面（法线 +X）可见
    let view = View::new(0.0, 0.0);
    let screen = Screen {
        scale: 20.0,
        ox: 64.0,
        oy: 64.0,
    };
    // 判据数**落笔的像素**而不是 `triangles_drawn`：后者统计的是"提交了多少面"，
    // 被背面剔除的面也算进去（`Target::triangle` 提前返回，计数已经加了）
    let ink = |yaw: f32| -> usize {
        let mut target = Target::new(128, 128, Rgba::rgb(0, 0, 0));
        place::draw(
            &mut target,
            &view,
            Some(screen),
            &mdx,
            &texs,
            Placement {
                at: [0.0, 0.0, 0.0],
                yaw,
                scale: 1.0,
            },
            None,
            true,
        );
        target
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| **p != [0, 0, 0, 255])
            .count()
    };
    // 单面四边形：正面画得出，转 180° 后背面剔除，一个像素都不该落笔
    assert!(ink(0.0) > 0, "正面没画出来");
    assert_eq!(ink(std::f32::consts::PI), 0, "转 180° 后背面不该被画");
}

// ---- R5.6 贴图动画（TXAN）在渲染路径上的落地 ----------------------------

/// 半红半蓝的贴图：UV 平移 0.25 就会让红蓝分界线挪位置
fn stripe_texture() -> ModelTexture {
    let mut px = Vec::new();
    for _y in 0..8 {
        for x in 0..8 {
            if x < 4 {
                px.extend_from_slice(&[255, 0, 0, 255]);
            } else {
                px.extend_from_slice(&[0, 0, 255, 255]);
            }
        }
    }
    ModelTexture::new(8, 8, px)
}

fn scroll_anim() -> w3assets::mdx::TextureAnim {
    use w3assets::mdx::track::{Interp, Key};
    use w3assets::mdx::{TextureAnim, Track};
    let keys = [(0u32, [0.0, 0.0, 0.0]), (1000, [0.5, 0.0, 0.0])];
    TextureAnim {
        translation: Track {
            interp: Interp::Linear,
            global_sequence: -1,
            keys: keys
                .iter()
                .map(|(f, v)| Key {
                    frame: *f,
                    value: *v,
                    in_tan: *v,
                    out_tan: *v,
                })
                .collect(),
        },
        rotation: Track::default(),
        scaling: Track::default(),
    }
}

/// 同一模型、同一相机，两个时刻的贴图必须不一样——这就是"水在流"的判据
#[test]
fn texture_animation_moves_the_uv() {
    let mut mdx = mdx_with(quad(), FilterMode::None, false);
    mdx.texture_anims.push(scroll_anim());
    mdx.materials[0].layers[0].texture_animation_id = 0;
    let texs = vec![Some(stripe_texture())];

    let at = |frame: Option<f32>| {
        let opts = Options {
            frame,
            ..Options::default()
        };
        render_static(&mdx, &texs, &opts)
    };
    let (a, sa) = at(Some(0.0));
    let (b, sb) = at(Some(500.0));
    assert_eq!(
        sa.layers_uv_animated, 0,
        "0 时刻平移为零，是恒等变换，不该计入"
    );
    assert_eq!(sb.layers_uv_animated, 1, "中段真的动了，必须计入统计");
    assert_ne!(
        a.rgba, b.rgba,
        "两个时刻出图一模一样说明 UV 根本没动（TXAN 没接上）"
    );

    // 绑定姿势（无帧号）必须与"动了 0.5 个平铺"的那帧不同，但和有动画的第 0 帧相同
    let (n, sn) = at(None);
    assert_eq!(sn.layers_uv_animated, 0, "没有帧号就不该有动画层");
    assert_eq!(n.rgba, a.rgba, "第 0 帧的平移是 0，应与绑定姿势逐像素相同");
}

/// 没有 TXAN 的模型：给不给帧号都长一样（这条守住"这一刀不许改别人的画面"）
#[test]
fn model_without_texture_animation_is_frame_invariant() {
    let mdx = mdx_with(quad(), FilterMode::None, false);
    let texs = vec![Some(stripe_texture())];
    let render = |frame: Option<f32>| {
        let opts = Options {
            frame,
            ..Options::default()
        };
        render_static(&mdx, &texs, &opts)
    };
    let (a, sa) = render(Some(0.0));
    let (b, _) = render(Some(900.0));
    assert_eq!(sa.layers_uv_animated, 0);
    assert_eq!(a.rgba, b.rgba);
}
