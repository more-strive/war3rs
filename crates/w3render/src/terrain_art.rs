//! 地形真贴图：把 `Terrain.slk` + 地形 BLP 变体库接进烘焙。
//!
//! # 变体库布局（实测自 War3xlocal.mpq 的贴图）
//!
//! 地形贴图不是"一张图 = 一种地表"：每个 BLP 是**变体库**——
//! 256×256 的页由 4×4 个 64×64 变体块拼成（砖块贴图上砖缝就是尺子），
//! 512×256 是两页横拼，共 8×4=32 块，恰好对上 tilepoint 的
//! `ground_variation` 0..=31。每个地图地块（128 世界单位）整块显示
//! 其中一个 64×64 变体，变体号取自地块西南角 tilepoint。
//!
//! # 缺图回退
//!
//! `TileArt` 与 w3e 的 `ground_tilesets` 同序，逐槽可缺（`None`）——
//! 缺图的地表在烘焙时自动回退程序配色。这样 headless 测试与残缺安装
//! 都不会被美术卡住，美术是增益不是门槛（与单位图标的纪律一致）。

use w3formats::blp::Blp;
use w3formats::slk::Slk;

/// 单个变体块边长（像素）。所有地形贴图页都是它的整数倍拼格
pub const BLOCK_PX: u32 = 64;
/// 变体号上限（含）：与 tilepoint `ground_variation` 的 5 位字段对齐
pub const VARIATIONS: u8 = 32;

/// 一张解码好的地形贴图页（变体库）
#[derive(Debug, Clone, PartialEq)]
struct TexPage {
    w: u32,
    h: u32,
    rgba: Vec<u8>,
}

impl TexPage {
    /// 变体块在页内的左上角像素坐标。
    ///
    /// 变体按"从左到右、从上到下"线性排列（256² 页 = 16 个，512²×256 = 32 个）；
    /// 超出库容的变体号回绕——引擎对超范围变体也是取模语义
    fn block_origin(&self, variation: u8) -> (u32, u32) {
        let cols = (self.w / BLOCK_PX).max(1);
        let rows = (self.h / BLOCK_PX).max(1);
        let v = (variation as u32) % (cols * rows);
        (v % cols * BLOCK_PX, v / cols * BLOCK_PX)
    }

    /// 预缩放：把 `variation` 指向的 64×64 块箱式滤波成 `out`（ppt×ppt）。
    ///
    /// 烘焙时一个地块只占 ppt 像素（8 → 64px 压到 8px），逐像素双线性会
    /// 点采样出aliasing；先整块缩好、逐像素查表才是又快又稳的做法
    fn prescale(&self, variation: u8, ppt: u32, out: &mut [u8]) {
        debug_assert_eq!(out.len(), (ppt as usize) * (ppt as usize) * 4);
        let (bx, by) = self.block_origin(variation);
        for dy in 0..ppt {
            // 目标像素对应源块的行列窗口（整型箱窗，非整除时末格窄一点，肉眼无感）
            let y0 = by + dy * BLOCK_PX / ppt;
            let y1 = by + (dy + 1) * BLOCK_PX / ppt;
            for dx in 0..ppt {
                let x0 = bx + dx * BLOCK_PX / ppt;
                let x1 = bx + (dx + 1) * BLOCK_PX / ppt;
                let (mut r, mut g, mut b, mut n) = (0u32, 0u32, 0u32, 0u32);
                for y in y0..y1.max(y0 + 1) {
                    for x in x0..x1.max(x0 + 1) {
                        let i = ((y.min(self.h - 1) as usize * self.w as usize)
                            + x.min(self.w - 1) as usize)
                            * 4;
                        r += self.rgba[i] as u32;
                        g += self.rgba[i + 1] as u32;
                        b += self.rgba[i + 2] as u32;
                        n += 1;
                    }
                }
                let o = ((dy as usize * ppt as usize) + dx as usize) * 4;
                out[o] = (r / n) as u8;
                out[o + 1] = (g / n) as u8;
                out[o + 2] = (b / n) as u8;
                out[o + 3] = 255; // 地形贴图不透
            }
        }
    }
}

/// 一张地图的地表贴图集：与 `Terrain::ground_tilesets` 同序
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TileArt {
    pages: Vec<Option<TexPage>>,
}

impl TileArt {
    /// 空集：全部回退程序配色（`bake` 不带美术时的等价物）
    pub fn empty() -> Self {
        Self { pages: Vec::new() }
    }

    /// 从级联读图：`fetch` 给出"后开优先"的路径查找（缺什么返回 None 即可）。
    ///
    /// 依赖 `TerrainArt\Terrain.slk`（tileID → dir/file 列）；slk 或任一
    /// 贴图缺席只影响对应槽位，不报错——调用方拿 `has`/`len` 决定怎么汇报
    pub fn load(tilesets: &[[u8; 4]], fetch: impl Fn(&str) -> Option<Vec<u8>>) -> Self {
        let table = fetch(r"TerrainArt\Terrain.slk")
            .and_then(|b| Slk::parse(&b).ok())
            .map(|s| s.by_key());
        let pages = tilesets
            .iter()
            .map(|code| {
                let code = String::from_utf8_lossy(code).into_owned();
                let row = table.as_ref()?.get(&code)?;
                let dir = row.get("dir")?.as_str();
                let file = row.get("file")?.as_str();
                let path = format!(r"{dir}\{file}.blp");
                let tex = Blp::parse(&fetch(&path)?).ok()?.decode(0).ok()?;
                Some(TexPage {
                    w: tex.width,
                    h: tex.height,
                    rgba: tex.rgba,
                })
            })
            .collect();
        Self { pages }
    }

    /// 槽位是否有图
    pub fn has(&self, tile_index: u8) -> bool {
        self.pages
            .get(tile_index as usize)
            .is_some_and(|p| p.is_some())
    }

    /// 有图的槽位数
    pub fn art_count(&self) -> usize {
        self.pages.iter().filter(|p| p.is_some()).count()
    }

    /// 测试构造：直接塞整页（省去手搓 BLP 字节），槽位与 tilesets 同序
    #[cfg(test)]
    pub(crate) fn from_raw_pages(pages: Vec<Option<(u32, u32, Vec<u8>)>>) -> Self {
        Self {
            pages: pages
                .into_iter()
                .map(|p| p.map(|(w, h, rgba)| TexPage { w, h, rgba }))
                .collect(),
        }
    }

    /// 预缩放进烘焙查表：`(地表索引, 变体) → ppt×ppt RGBA`，无图槽位为 None。
    /// 与烘焙的 px_per_tile 绑定，所以作为 `bake_with_art` 的第一步而不是加载期做
    pub(crate) fn mini_atlas(&self, ppt: u32) -> Vec<Option<Vec<u8>>> {
        let mut out = Vec::with_capacity(self.pages.len() * VARIATIONS as usize);
        for page in &self.pages {
            match page {
                Some(p) => {
                    for v in 0..VARIATIONS {
                        let mut buf = vec![0u8; ppt as usize * ppt as usize * 4];
                        p.prescale(v, ppt, &mut buf);
                        out.push(Some(buf));
                    }
                }
                None => out.extend(std::iter::repeat_n(None, VARIATIONS as usize)),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page_with_blocks(w_blocks: u32, h_blocks: u32) -> TexPage {
        // 每个变体块填单一颜色：块(列,行) = (col*16, row*8, 0)，肉眼可辨也机器可断言
        let (w, h) = (w_blocks * BLOCK_PX, h_blocks * BLOCK_PX);
        let mut rgba = vec![0u8; (w * h * 4) as usize];
        for row in 0..h_blocks {
            for col in 0..w_blocks {
                for y in row * BLOCK_PX..(row + 1) * BLOCK_PX {
                    for x in col * BLOCK_PX..(col + 1) * BLOCK_PX {
                        let i = ((y * w + x) * 4) as usize;
                        rgba[i] = (col * 16) as u8;
                        rgba[i + 1] = (row * 8) as u8;
                        rgba[i + 2] = 0;
                        rgba[i + 3] = 255;
                    }
                }
            }
        }
        TexPage { w, h, rgba }
    }

    #[test]
    fn block_origin_linear_layout() {
        let p = page_with_blocks(4, 4); // 256²，16 变体
        assert_eq!(p.block_origin(0), (0, 0));
        assert_eq!(p.block_origin(5), (64, 64)); // col 1, row 1
        assert_eq!(p.block_origin(15), (192, 192));
        // 32 变体页（512×256 = 8×4）：v=16 落到第二列排头
        let wide = page_with_blocks(8, 4);
        assert_eq!(wide.block_origin(16), (0, 128));
        // 超范围变体回绕
        assert_eq!(wide.block_origin(32), wide.block_origin(0));
    }

    #[test]
    fn prescale_averages_block_color() {
        let p = page_with_blocks(4, 4);
        let mut buf = vec![0u8; 8 * 8 * 4]; // ppt=8：64px 压 8px
        p.prescale(5, 8, &mut buf);
        // 变体 5 = 块(1,1) → (16, 8, 0)，箱式滤波后仍应是纯色
        for px in buf.as_chunks::<4>().0 {
            assert_eq!((px[0], px[1], px[2], px[3]), (16, 8, 0, 255));
        }
    }

    #[test]
    fn mini_atlas_keeps_gaps_for_missing_pages() {
        let art = TileArt {
            pages: vec![Some(page_with_blocks(4, 4)), None],
        };
        let atlas = art.mini_atlas(4);
        assert_eq!(atlas.len(), 2 * VARIATIONS as usize);
        assert!(atlas[0].is_some() && atlas[31].is_some());
        assert!(atlas[VARIATIONS as usize..].iter().all(|m| m.is_none()));
    }

    #[test]
    fn load_with_empty_fetch_falls_back_everywhere() {
        let art = TileArt::load(&[*b"Cdrt", *b"Arck"], |_| None);
        assert_eq!(art.art_count(), 0);
        assert!(!art.has(0));
    }
}
