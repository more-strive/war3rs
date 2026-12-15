//! 在窗 HUD 的字形图集副本。E-0224 事实③（FUN_6f0da870）给出字形 UV 读面。
//! 工程约束来自 GlyphAtlas::place：旧字形不搬迁，只有末页可追加，之后才开新页。
//! GPU 纹理原地更新，保留已缓存的绑定。不推断原版的图集分配或设备上传策略。

use crate::font::raster::GlyphAtlas;
use crate::render::upload_rgba8_mips;

/// 一个实例与同一份追加式 CPU 图集、同一设备配对使用。
#[derive(Default)]
pub struct GpuGlyphAtlas {
    textures: Vec<wgpu::Texture>,
    placements: usize,
}

impl GpuGlyphAtlas {
    pub fn textures(&self) -> &[wgpu::Texture] {
        &self.textures
    }

    /// 字形发射后、绘制前同步。返回本次写入的页数，缓存命中时不克隆像素。
    pub fn sync(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        atlas: &GlyphAtlas,
    ) -> usize {
        if self.placements == atlas.len() {
            return 0;
        }
        let pages = atlas.pages();
        let old_count = self.textures.len();
        // 同一帧可能先填满旧末页再开新页，不能只更新当前末页。
        if let Some(texture) = self.textures.last() {
            let page = &pages[old_count - 1];
            queue.write_texture(
                texture.as_image_copy(),
                &page.pixels,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(page.width * 4),
                    rows_per_image: None,
                },
                texture.size(),
            );
        }
        for page in &pages[old_count..] {
            self.textures.push(upload_rgba8_mips(
                device,
                queue,
                page.width,
                page.height,
                &[(0, page.pixels.clone())],
            ));
        }
        self.placements = atlas.len();
        pages.len() - old_count.saturating_sub(1)
    }
}
