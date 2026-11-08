//! RGBA → Bevy 桥：贴图/颜色的换算与共用资源。
//!
//! 一个关注点：把 crate 内部的像素表示（[`Rgba`]/[`TerrainImage`]/
//! BLP `Texture`）换成 Bevy 的 `Image`/`Color`，以及所有窗口系统共用的
//! 圆盘贴图/美术句柄表资源。全部 `pub(super)`——只给 app 子树用。

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::color::Rgba;
use crate::scene::model::impostor;
use crate::terrain::TerrainImage;

/// 圆形遮罩贴图（64×64 白色 + alpha）。一次生成、所有圆形实体共用，
/// 靠 Sprite 的 color 染色——比给每个单位各生成一张图省得多。
#[derive(Resource)]
pub(crate) struct CircleTex(pub(crate) Handle<Image>);

/// 单位美术句柄表。顺序与 [`crate::scene::Scene::arts`] 的下标一致
/// （同一张 BTreeMap），setup 里一次建好，之后每帧只按 `Sprite::art`
/// 下标取用
#[derive(Resource)]
pub(crate) struct ArtTex(pub(crate) Vec<Handle<Image>>);

/// 生成抗锯齿的白色圆盘。边缘按到圆心的距离做 1px 过渡，
/// 否则放大后是一圈肉眼可见的锯齿。
pub(super) fn circle_image(px: u32) -> Image {
    let mut data = vec![0u8; (px * px * 4) as usize];
    let r = px as f32 * 0.5;
    for y in 0..px {
        for x in 0..px {
            let dx = x as f32 + 0.5 - r;
            let dy = y as f32 + 0.5 - r;
            let d = (dx * dx + dy * dy).sqrt();
            let a = ((r - d).clamp(0.0, 1.0) * 255.0) as u8;
            let i = ((y * px + x) * 4) as usize;
            data[i..i + 4].copy_from_slice(&[255, 255, 255, a]);
        }
    }
    Image::new(
        Extent3d {
            width: px,
            height: px,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    )
}

/// 贴地标记的 z：地形在 -100，单位在 [-2, 0]，取中间——
/// 标记必须压在所有单位之下，否则"画在地上的圈"会盖住单位
pub(super) const MARKER_Z: f32 = -50.0;

/// impostor 光栅 → GPU 图（R3）。直 alpha sRGB 字节直传——与 BLP/
/// [`image_from_rgba`] 同通道约定，不做任何中间转换
pub(super) fn impostor_image(rgba: Vec<u8>) -> Image {
    Image::new(
        Extent3d {
            width: impostor::CANVAS_W,
            height: impostor::CANVAS_H,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    )
}

/// 实体 z：y 越小（越靠南）越大，后画，压住北边的。系数只要远小于 1 即可，
/// 只为排序，不参与任何几何计算。
pub(super) fn z_of(world_y: f32) -> f32 {
    -world_y * 0.001
}

/// 把 [`Rgba`] 换成 Bevy 颜色。用 sRGB 字节直传：
/// 底图是 sRGB 编码的，中间任何一次"当线性处理"都会让画面发白。
pub(super) fn to_color(c: Rgba) -> Color {
    Color::srgba_u8(c.r, c.g, c.b, c.a)
}

/// 带 alpha 的转换（选中圆盘、落点标记都要半透明）
pub(super) fn to_color_a(c: Rgba, alpha: f32) -> Color {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color::srgba_u8(c.r, c.g, c.b, a)
}

pub(crate) fn image_from_rgba(t: &TerrainImage) -> Image {
    Image::new(
        Extent3d {
            width: t.width,
            height: t.height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        t.rgba.clone(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    )
}

/// 单位贴图（BLP 解码出的 RGBA）→ Bevy Image，同样走 sRGB 直传
pub(super) fn image_from_texture(t: &w3formats::blp::Texture) -> Image {
    Image::new(
        Extent3d {
            width: t.width,
            height: t.height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        t.rgba.clone(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    )
}
