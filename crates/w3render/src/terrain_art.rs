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
//!
//! 降级不降可观测性：缺图原因逐槽留档（[`MissReason`]）——
//! "级联里没有"、"slk 没这行"、"文件坏了"各是各的，排障不必猜。

use std::collections::BTreeMap;

use w3formats::blp::Blp;
use w3formats::slk::{Cell, Slk};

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
    /// 变体按"从左到右、从上到下"线性排列（256² 页 = 16 个，512×256 = 32 个）；
    /// 超出库容的变体号取模回绕。**这是假设不是实证**：引擎对 5 位变体号
    /// 引用 16 块页时的行为没有查到规范，也可能是钳制——即便猜错，
    /// 后果只是选错变体块（同类型换块材质），类型与布局仍然正确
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

/// 槽位缺图的原因。装载失败一律静默降级，但**病历要留**：
/// 事后能区分"没装游戏"和"装坏了"，排障才不用瞎猜
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissReason {
    /// `TerrainArt\Terrain.slk` 缺失或不可解析（所有槽位同因）
    NoTable,
    /// slk 里没有该 tileID 的行，或行内缺 dir/file 列
    NoRow,
    /// 级联中找不到该 BLP
    FileMissing,
    /// BLP 解析失败（文件在，头不对）
    BlpParse,
    /// BLP 解码失败（头在，像素出不来）
    BlpDecode,
}

impl std::fmt::Display for MissReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NoTable => "Terrain.slk 缺失或不可解析",
            Self::NoRow => "Terrain.slk 无该地块行或缺 dir/file 列",
            Self::FileMissing => "级联中无该 BLP",
            Self::BlpParse => "BLP 解析失败（文件在，头不对）",
            Self::BlpDecode => "BLP 解码失败（头在，像素出不来）",
        })
    }
}

/// 一张地图的地表贴图集：与 `Terrain::ground_tilesets` 同序
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TileArt {
    pages: Vec<Option<TexPage>>,
    /// 与 `pages` 同形的缺图病历：`Some(reason)` = 该槽装载失败的原因。
    /// 非 `load` 构造（测试直塞）时为全 None——没有病历，不猜
    misses: Vec<Option<MissReason>>,
}

impl TileArt {
    /// 空集：全部回退程序配色（`bake` 不带美术时的等价物）
    pub fn empty() -> Self {
        Self {
            pages: Vec::new(),
            misses: Vec::new(),
        }
    }

    /// 从级联读图：`fetch` 给出"后开优先"的路径查找（缺什么返回 None 即可）。
    ///
    /// 依赖 `TerrainArt\Terrain.slk`（tileID → dir/file 列）；slk 或任一
    /// 贴图缺席只影响对应槽位，不报错——失败原因记进 `misses`，
    /// 调用方拿 `has`/`miss_reason` 决定怎么汇报
    pub fn load(tilesets: &[[u8; 4]], fetch: impl Fn(&str) -> Option<Vec<u8>>) -> Self {
        let table = fetch(r"TerrainArt\Terrain.slk")
            .and_then(|b| Slk::parse(&b).ok())
            .map(|s| s.by_key());
        let mut pages = Vec::with_capacity(tilesets.len());
        let mut misses = Vec::with_capacity(tilesets.len());
        for code in tilesets {
            let (page, reason) = match load_slot(code, table.as_ref(), &fetch) {
                Ok(p) => (Some(p), None),
                Err(r) => (None, Some(r)),
            };
            pages.push(page);
            misses.push(reason);
        }
        Self { pages, misses }
    }

    /// 槽位是否有图
    pub fn has(&self, tile_index: u8) -> bool {
        self.pages
            .get(tile_index as usize)
            .is_some_and(|p| p.is_some())
    }

    /// 槽位的缺图原因；有图、索引越界、或非 `load` 构造（无病历）时为 None
    pub fn miss_reason(&self, tile_index: u8) -> Option<MissReason> {
        self.misses.get(tile_index as usize).copied().flatten()
    }

    /// 有图的槽位数
    pub fn art_count(&self) -> usize {
        self.pages.iter().filter(|p| p.is_some()).count()
    }

    /// 测试构造：直接塞整页（省去手搓 BLP 字节），槽位与 tilesets 同序。
    /// 没走装载链，无缺图病历
    #[cfg(test)]
    pub(crate) fn from_raw_pages(pages: Vec<Option<(u32, u32, Vec<u8>)>>) -> Self {
        let misses = std::iter::repeat_n(None, pages.len()).collect();
        Self {
            pages: pages
                .into_iter()
                .map(|p| p.map(|(w, h, rgba)| TexPage { w, h, rgba }))
                .collect(),
            misses,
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

/// 单槽装载：`Err` 记下缺图原因——降级照旧，但病历要留。
/// 装载链的每一步失败各归各的原因，见 [`MissReason`]
fn load_slot(
    code: &[u8; 4],
    table: Option<&BTreeMap<String, BTreeMap<String, Cell>>>,
    fetch: &impl Fn(&str) -> Option<Vec<u8>>,
) -> Result<TexPage, MissReason> {
    let code = String::from_utf8_lossy(code).into_owned();
    let row = table
        .ok_or(MissReason::NoTable)?
        .get(&code)
        .ok_or(MissReason::NoRow)?;
    let dir = row.get("dir").ok_or(MissReason::NoRow)?.as_str();
    let file = row.get("file").ok_or(MissReason::NoRow)?.as_str();
    let path = format!(r"{dir}\{file}.blp");
    let bytes = fetch(&path).ok_or(MissReason::FileMissing)?;
    let blp = Blp::parse(&bytes).map_err(|_| MissReason::BlpParse)?;
    let tex = blp.decode(0).map_err(|_| MissReason::BlpDecode)?;
    Ok(TexPage {
        w: tex.width,
        h: tex.height,
        rgba: tex.rgba,
    })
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
            misses: vec![None, None],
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

    /// 最小可用 slk：表头三列 + 调用方给的行。by_key 以首列值为行键
    fn mini_slk(rows: &str) -> Vec<u8> {
        format!(
            "ID;PWXL 1.0;CODE;E\nC;X1;Y1;K\"tileID\"\nC;X2;Y1;K\"dir\"\nC;X3;Y1;K\"file\"\n{rows}E\n"
        )
        .into_bytes()
    }

    /// 手搓"能过 parse、解不出像素"的调色板 BLP：头与 mip 越界校验全过，
    /// 但文件在调色板区（0x9C 起 1024 字节）半路截断 → decode 失败。
    /// 补齐病历五档的最后一档
    fn truncated_palette_blp() -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(b"BLP1");
        b.extend_from_slice(&1u32.to_le_bytes()); // 存储 = 调色板
        b.extend_from_slice(&0u32.to_le_bytes()); // alpha flag
        b.extend_from_slice(&64u32.to_le_bytes()); // 宽
        b.extend_from_slice(&64u32.to_le_bytes()); // 高
        b.extend_from_slice(&0u32.to_le_bytes()); // unknown
        b.extend_from_slice(&1u32.to_le_bytes()); // has_mips
        let mut offs = [0u32; 16];
        let mut sizes = [0u32; 16];
        offs[0] = 156; // 0x9C：头刚结束、调色板刚开头——正好截在半路
        sizes[0] = 44; // 156+44=200 = 文件长，越界校验过
        for v in offs.iter().chain(&sizes) {
            b.extend_from_slice(&v.to_le_bytes());
        }
        b.extend(std::iter::repeat_n(0u8, sizes[0] as usize)); // mip 数据占位
        b
    }

    /// 缺图要留病历：每一步失败各归各的原因，排障不用猜
    #[test]
    fn load_records_miss_reasons() {
        let slk = mini_slk("C;X1;Y2;K\"Cdrt\"\nC;X2;Y2;K\"Terrain\"\nC;X3;Y2;K\"Dirt\"\n");

        // 连 slk 都没有：所有槽位同因 NoTable
        let art = TileArt::load(&[*b"Cdrt", *b"Zbks"], |_| None);
        assert_eq!(art.miss_reason(0), Some(MissReason::NoTable));
        assert_eq!(art.miss_reason(1), Some(MissReason::NoTable));

        // slk 在：Cdrt 行在但 BLP 缺 → FileMissing；Zbks 没这行 → NoRow
        let art = TileArt::load(&[*b"Cdrt", *b"Zbks"], |p| {
            (p == r"TerrainArt\Terrain.slk").then(|| slk.clone())
        });
        assert_eq!(art.miss_reason(0), Some(MissReason::FileMissing));
        assert_eq!(art.miss_reason(1), Some(MissReason::NoRow));

        // BLP 在但不是 BLP → BlpParse
        let art = TileArt::load(&[*b"Cdrt"], |p| {
            if p == r"TerrainArt\Terrain.slk" {
                Some(slk.clone())
            } else {
                Some(b"not a blp".to_vec())
            }
        });
        assert_eq!(art.miss_reason(0), Some(MissReason::BlpParse));

        // 头完整、调色板截断 → 过 parse 卡 decode → BlpDecode
        let blp = truncated_palette_blp();
        let art = TileArt::load(&[*b"Cdrt"], |p| {
            if p == r"TerrainArt\Terrain.slk" {
                Some(slk.clone())
            } else {
                Some(blp.clone())
            }
        });
        assert_eq!(art.miss_reason(0), Some(MissReason::BlpDecode));

        // 越界索引无病历
        assert_eq!(art.miss_reason(9), None);
    }
}
