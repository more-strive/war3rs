//! R5.6 贴图动画的 UV 仿射：只验数学与"缺省即恒等"，渲染路径的像素断言在
//! `model::tests` 与语料门里。

use w3assets::mdx::track::{Interp, Key};
use w3assets::mdx::{Mdx, TextureAnim, Track};

use super::uv::{layer_uv, UvXform};

fn track<V: Copy>(interp: Interp, keys: &[(u32, V)]) -> Track<V> {
    Track {
        interp,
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
    }
}

fn anim_with(t: Track<[f32; 3]>, r: Track<[f32; 4]>, s: Track<[f32; 3]>) -> TextureAnim {
    TextureAnim {
        translation: t,
        rotation: r,
        scaling: s,
    }
}

fn empty_mdx(texture_anims: Vec<TextureAnim>) -> Mdx {
    Mdx {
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
        texture_anims,
        trailing: 0,
    }
}

/// 没有动画 / 没有帧号 / 下标越界 —— 三条路都必须是**逐位恒等**，
/// 否则 R5.5 的像素断言会被这一刀推翻
#[test]
fn missing_animation_is_exact_identity() {
    let id = UvXform::IDENTITY;
    assert!(id.is_identity());
    assert_eq!(id.apply(0.37, 0.81), [0.37, 0.81]);
    assert_eq!(id.apply(1e6, -3.0), [1e6, -3.0]);

    let mdx = empty_mdx(vec![anim_with(
        track(Interp::Linear, &[(0, [0.5, 0.0, 0.0])]),
        Track::default(),
        Track::default(),
    )]);
    // 没有帧号（绑定姿势）
    assert!(layer_uv(&mdx, 0, None).is_identity());
    // 层没有动画
    assert!(layer_uv(&mdx, -1, Some(0.0)).is_identity());
    // 下标越界
    assert!(layer_uv(&mdx, 7, Some(0.0)).is_identity());
    // 有动画、有帧号 → 真的动
    assert!(!layer_uv(&mdx, 0, Some(0.0)).is_identity());
}

/// 平移是 UV 单位（1.0 = 一次平铺），不经枢轴
#[test]
fn translation_is_plain_uv_offset() {
    let anim = anim_with(
        track(Interp::Linear, &[(0, [0.25, -0.5, 0.0])]),
        Track::default(),
        Track::default(),
    );
    let x = UvXform::from_anim(&anim, 0.0);
    assert_eq!(x.apply(0.0, 0.0), [0.25, -0.5]);
    assert_eq!(x.apply(0.5, 0.5), [0.75, 0.0]);
}

/// 缩放绕贴图中心（0.5, 0.5）：中心不动，四角向内收
#[test]
fn scaling_pivots_at_texture_center() {
    let anim = anim_with(
        Track::default(),
        Track::default(),
        track(Interp::Linear, &[(0, [0.5, 0.5, 1.0])]),
    );
    let x = UvXform::from_anim(&anim, 0.0);
    let c = x.apply(0.5, 0.5);
    assert!(
        (c[0] - 0.5).abs() < 1e-6 && (c[1] - 0.5).abs() < 1e-6,
        "中心必须不动：{c:?}"
    );
    assert_eq!(x.apply(0.0, 0.0), [0.25, 0.25]);
    assert_eq!(x.apply(1.0, 1.0), [0.75, 0.75]);
}

/// 旋转取四元数绕 Z 的分量：+90° 把 (0,0) 送到 (1,0)（绕中心转）
#[test]
fn rotation_uses_quaternion_z_angle() {
    let s = std::f32::consts::FRAC_1_SQRT_2;
    let anim = anim_with(
        Track::default(),
        track(Interp::Linear, &[(0, [0.0, 0.0, s, s])]),
        Track::default(),
    );
    let x = UvXform::from_anim(&anim, 0.0);
    let c = x.apply(0.5, 0.5);
    assert!(
        (c[0] - 0.5).abs() < 1e-5 && (c[1] - 0.5).abs() < 1e-5,
        "中心不动：{c:?}"
    );
    let p = x.apply(0.0, 0.0);
    assert!(
        (p[0] - 1.0).abs() < 1e-5 && p[1].abs() < 1e-5,
        "90° 后 (0,0)→(1,0)：{p:?}"
    );
}

/// 四元数不单位长也要按角度算（插值后常见），差一个 2 倍就会把转速搞错
#[test]
fn non_unit_quaternion_is_normalized() {
    let a = anim_with(
        Track::default(),
        track(Interp::Linear, &[(0, [0.0, 0.0, 1.0, 1.0])]),
        Track::default(),
    );
    let b = anim_with(
        Track::default(),
        track(
            Interp::Linear,
            &[(
                0,
                [
                    0.0,
                    0.0,
                    std::f32::consts::FRAC_1_SQRT_2,
                    std::f32::consts::FRAC_1_SQRT_2,
                ],
            )],
        ),
        Track::default(),
    );
    let (x, y) = (UvXform::from_anim(&a, 0.0), UvXform::from_anim(&b, 0.0));
    assert_eq!(x, y, "同一角度的两种写法必须给出同一变换");
}

/// 批量改写只碰 UV：几何/深度/光照/alpha 一律不动
#[test]
fn apply_to_touches_only_uv() {
    let anim = anim_with(
        track(Interp::Linear, &[(0, [0.1, 0.2, 0.0])]),
        Track::default(),
        Track::default(),
    );
    let x = UvXform::from_anim(&anim, 0.0);
    let mut v = vec![super::tri::Vertex {
        x: 3.0,
        y: 4.0,
        z: 0.5,
        u: 0.25,
        v: 0.75,
        shade: 0.8,
        a: 0.6,
    }];
    x.apply_to(&mut v);
    assert!((v[0].u - 0.35).abs() < 1e-6 && (v[0].v - 0.95).abs() < 1e-6);
    assert_eq!((v[0].x, v[0].y, v[0].z), (3.0, 4.0, 0.5));
    assert_eq!((v[0].shade, v[0].a), (0.8, 0.6));
}
