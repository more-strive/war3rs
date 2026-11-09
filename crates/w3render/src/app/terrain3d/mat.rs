//! GPU 资产装配（W7）：`GpuMesh` → bevy `Mesh`、贴图 → `Image`、unlit 材质，
//! 以及 [`Terrain3dRt`] 的 billboard/贴花材质缓存（键控去重——运行期
//! 不重复建材质，与 2D 档图像缓存同一条纪律）。

use bevy::asset::{Assets, Handle, RenderAssetUsages};
use bevy::image::Image;
use bevy::material::AlphaMode;
use bevy::pbr::StandardMaterial;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::color::Rgba;
use crate::model::ModelTexture;
use crate::terrain3d::gpu::{GpuBlend, GpuMesh};

use super::{Terrain3dRt, Tint3d};

/// GPU 网格数据 → bevy Mesh（POSITION/UV/COLOR 顶点色，U32 索引）
pub(super) fn mesh_of(gm: &GpuMesh) -> Mesh {
    let mut m = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    );
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, gm.positions.clone());
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, gm.uvs.clone());
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, gm.colors.clone());
    m.insert_indices(Indices::U32(gm.indices.clone()));
    m
}

/// 贴图 → bevy Image（sRGB 直传——与 app::tex 同通道约定）
pub(super) fn gpu_image(t: &ModelTexture) -> Image {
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

/// unlit 材质：贴图 × 顶点色 × 基色，AlphaMode 按 GPU 档，双面
pub(super) fn unlit_mat(
    tex: Option<Handle<Image>>,
    base: Color,
    mode: GpuBlend,
) -> StandardMaterial {
    StandardMaterial {
        base_color: base,
        base_color_texture: tex,
        unlit: true,
        cull_mode: None,
        alpha_mode: match mode {
            GpuBlend::Opaque => AlphaMode::Opaque,
            GpuBlend::Mask => AlphaMode::Mask(0.75),
            GpuBlend::Blend => AlphaMode::Blend,
            GpuBlend::Add => AlphaMode::Add,
        },
        // Transparent and additive MDX layers must not write depth.  Bevy's
        // default is depth-write=true, which lets an early transparent quad
        // occlude the terrain and leaves the characteristic black rectangle
        // when the texture's discarded pixels are sampled later.
        depth_write: matches!(mode, GpuBlend::Opaque | GpuBlend::Mask),
        ..default()
    }
}

/// Rgba + alpha → 颜色（2D 档 to_color_a 同款字节通道）
pub(super) fn rgba_alpha(c: Rgba, alpha: f32) -> Color {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color::srgba_u8(c.r, c.g, c.b, a)
}

/// 贴花 alpha 量化（1/16 步）——材质缓存键需要离散值，标记淡出的
/// 视觉步进在 60fps 下不可辨
pub(super) fn quant_alpha(a: f32) -> u8 {
    (a.clamp(0.0, 1.0) * 16.0).round() as u8
}

impl Terrain3dRt {
    pub(super) fn billboard_mat(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
        image: &Handle<Image>,
        tint: Tint3d,
    ) -> Handle<StandardMaterial> {
        let key = (image.clone(), tint.key());
        if let Some(h) = self.billboard_mats.get(&key) {
            return h.clone();
        }
        let h = materials.add(unlit_mat(
            Some(image.clone()),
            Color::srgba(1.0, 1.0, 1.0, tint.alpha()),
            GpuBlend::Blend,
        ));
        self.billboard_mats.insert(key, h.clone());
        h
    }

    pub(super) fn decal_mat(
        &mut self,
        materials: &mut Assets<StandardMaterial>,
        c: Rgba,
        alpha: f32,
    ) -> Handle<StandardMaterial> {
        let key = [c.r, c.g, c.b, c.a, quant_alpha(alpha)];
        if let Some(h) = self.decal_mats.get(&key) {
            return h.clone();
        }
        let h = materials.add(unlit_mat(
            Some(self.circle_image.clone()),
            rgba_alpha(c, alpha),
            GpuBlend::Blend,
        ));
        self.decal_mats.insert(key, h.clone());
        h
    }
}
