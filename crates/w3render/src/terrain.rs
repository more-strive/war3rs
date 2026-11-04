//! 地形底图烘焙：把 w3e 的高度/水面网格压成一张 RGBA 位图。
//!
//! # 为什么不用暴雪贴图
//!
//! 真贴图在 MPQ 里是 BLP（自定义调色板 + 可选 DXT），解码头不小，而且
//! **本项目的目的是验证"服务端权威 + 客户端只见可见信息"这条链路**，
//! 不是复刻画面。一张按高度着色的底图已经足以让人看清走位、河道和坡地，
//! 还能让 `--no-default-features` 的 headless 测试直接断言像素。
//!
//! # 与 w3cli `map render` 的关系
//!
//! 那条路径要求 wpm/shd/doo/mmp 四层齐全，缺一层就报错——对离线出图合适，
//! 对**实时客户端**不行：保护图（DotA 6.83d 就是）本来就缺这些层，
//! 客户端不该因为拿不到装饰物而黑屏。本模块只读 w3e（必需段），
//! 其余层缺席时底图照出，只是少了细节。
//!
//! 采样器（程序配色双线性 / 真贴图四角混合）在 [`sampler`] 子模块；
//! 测试随模块（`terrain/tests.rs`）。

use w3formats::w3e::Terrain;

use crate::camera::Bounds;
use crate::color::{ground_color, tile_color, water_color, Rgba};
use crate::terrain_art::TileArt;

mod sampler;
#[cfg(test)]
mod tests;

use sampler::{ArtSampler, Sampler};

/// 烘焙参数
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BakeOptions {
    /// 每个地块边长的像素数。8 → 128×128 的地图得 1024²，约 4 MiB
    pub px_per_tile: u32,
    /// 是否叠加坡度光照（关掉可让视觉回归测试的断言更稳）
    pub shading: bool,
}

impl Default for BakeOptions {
    fn default() -> Self {
        Self {
            px_per_tile: 8,
            shading: true,
        }
    }
}

/// 烘焙结果：可直接上传为 GPU 贴图，也可直接写成 PNG
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainImage {
    pub width: u32,
    pub height: u32,
    /// 行主序 RGBA，**行 0 = 地图最北**（与屏幕 y 向下一致）
    pub rgba: Vec<u8>,
    /// 这张图覆盖的世界范围，用于把世界坐标换成 UV
    pub bounds: Bounds,
}

impl TerrainImage {
    pub fn pixel(&self, x: u32, y: u32) -> Rgba {
        let i = ((y as usize * self.width as usize) + x as usize) * 4;
        Rgba::rgba(
            self.rgba[i],
            self.rgba[i + 1],
            self.rgba[i + 2],
            self.rgba[i + 3],
        )
    }

    /// 世界坐标 → 贴图 UV（0..1，v=0 在北边）。
    ///
    /// Bevy 的 sprite 默认锚点在中心，贴图需要按这个映射放到世界矩形上。
    pub fn world_to_uv(&self, w: [f32; 2]) -> [f32; 2] {
        let b = &self.bounds;
        [
            ((w[0] - b.min[0]) / b.width().max(f32::EPSILON)).clamp(0.0, 1.0),
            ((b.max[1] - w[1]) / b.height().max(f32::EPSILON)).clamp(0.0, 1.0),
        ]
    }
}

/// 高度分布诊断：`(min, p1, p99, max)`。
///
/// 底图色调取决于这四者的关系：p1..p99 才是真正被映射到调色板的区间，
/// 打出来能一眼判断"地形平"还是"归一化错了"。
pub fn height_stats(t: &Terrain) -> (f32, f32, f32, f32) {
    let (p1, p99) = sampler::stretched_range(t);
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for c in &t.cells {
        lo = lo.min(c.z_world());
        hi = hi.max(c.z_world());
    }
    (lo, p1, p99, hi)
}

/// 烘焙底图（程序配色）。`terrain` 必须是已解析的 w3e（`Map::load` 保证）。
pub fn bake(terrain: &Terrain, opts: BakeOptions) -> TerrainImage {
    bake_inner(terrain, opts, None)
}

/// 烘焙底图（真贴图版）：有图槽位直接铺暴雪地形贴图，缺图槽位回退程序配色。
///
/// 类型过渡走**四角混合**（见 [`sampler::ArtSampler`]）；后处理（荒芜调色/坡度光照/
/// 水面）与程序配色版完全一致——贴图管"长什么样"，高度与标志管"哪里高、哪里是水"
pub fn bake_with_art(terrain: &Terrain, art: &TileArt, opts: BakeOptions) -> TerrainImage {
    bake_inner(terrain, opts, Some(art))
}

fn bake_inner(terrain: &Terrain, opts: BakeOptions, art: Option<&TileArt>) -> TerrainImage {
    let ppt = opts.px_per_tile.clamp(1, 64);
    let width = (terrain.tile_width() as u32).saturating_mul(ppt).max(1);
    let height = (terrain.tile_height() as u32).saturating_mul(ppt).max(1);
    let bounds = Bounds::of_terrain(terrain);
    let s = Sampler::new(terrain);

    // 真贴图：预缩放变体库 + 四角混合采样器；无美术时为 None（整图程序配色）
    let atlas = art.map(|a| a.mini_atlas(ppt));
    let art_sampler = atlas
        .as_ref()
        .map(|a| ArtSampler::new(terrain, a, ppt as usize));

    // 水深归一化基准：取地图里最深处，避免用魔法数
    let mut deepest: f32 = 0.0;
    for c in &terrain.cells {
        if c.is_water() {
            deepest = deepest.max(c.water_z_world() - c.z_world());
        }
    }
    let deepest = deepest.max(0.05);

    let mut rgba = vec![0u8; width as usize * height as usize * 4];
    let (inv_w, inv_h) = (1.0 / width as f32, 1.0 / height as f32);

    for py in 0..height {
        // 图像行 0 在北 → 世界 y 从 max 递减
        let v = (py as f32 + 0.5) * inv_h;
        let wy = bounds.max[1] - v * bounds.height();
        for px in 0..width {
            let u = (px as f32 + 0.5) * inv_w;
            let wx = bounds.min[0] + u * bounds.width();
            let p = [wx, wy];

            let smp = s.sample(p);
            // 基色三档：真贴图（含缺图类型混程序色相）> 程序配色。
            // 程序配色内部高度与类型各出一半（真实地图的平地高度几乎一致，
            // 只靠高度整张图会糊成一块单色；只用类型又会丢掉"哪里高"）
            let mut c = art_sampler
                .as_ref()
                .and_then(|s| s.base_color(p))
                .unwrap_or_else(|| Rgba::lerp(ground_color(smp.h01), tile_color(smp.tile), 0.62));
            if smp.blight > 0.5 {
                // 荒芜地：往灰褐压一点，DotA 的野区靠这个区分
                c = Rgba::lerp(c, Rgba::rgb(0x6a, 0x62, 0x48), 0.35);
            }
            if opts.shading {
                c = c.shaded(s.shade(p));
            }
            if smp.water > 0.01 {
                let wc = water_color(smp.depth / deepest).shaded(if opts.shading {
                    // 水面自己也有深浅，压低一点避免和陆地抢视线
                    0.95
                } else {
                    1.0
                });
                c = Rgba::lerp(c, wc, smp.water.clamp(0.0, 1.0));
            }

            let i = ((py as usize * width as usize) + px as usize) * 4;
            rgba[i] = c.r;
            rgba[i + 1] = c.g;
            rgba[i + 2] = c.b;
            rgba[i + 3] = 255;
        }
    }

    TerrainImage {
        width,
        height,
        rgba,
        bounds,
    }
}
