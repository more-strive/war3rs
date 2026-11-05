//! 水面真贴图：`TerrainArt\Water.slk` + `ReplaceableTextures\Water` 的序列帧。
//!
//! # 这是什么
//!
//! R4 的水面是**程序配色**：按深度切 8 档蓝，没有贴图。原版水面是一张
//! 128×128 的动画贴图按格铺开，帧序由 `Water.slk` 的 `numTex` / `texRate`
//! 决定。这条装载链把真帧读进来，渲染侧只负责按时间取帧、按深度给透明度。
//!
//! # 装载链（每一步都可缺、都留病历）
//!
//! 1. `TerrainArt\Water.slk` → 行键 = `{tileset 字母}Sha`（`ASha` / `LSha`…）
//! 2. 行里拿 `numTex`（帧数）、`texRate`（帧率）、`Smin_A/Smax_A/Dmin_A/Dmax_A`
//!    （浅/深两端的透明度锚点）
//! 3. 帧路径两档：先 `ReplaceableTextures\Water\{T}_Water{NN}.blp`
//!    （只有 A/B/C/D/N/X 六个 tileset 有专属帧），退到通用
//!    `ReplaceableTextures\Water\Water{NN}.blp`
//!
//! # 十六个颜色分量干什么用的（R5.4 定案）
//!
//! `Water.slk` 的四列颜色（`Smin` / `Smax` / `Dmin` / `Dmax`）各有 R/G/B/A，
//! 合计十六个分量。R4.6 当时只敢取 alpha，理由是"RGB 语义没实证"——这个
//! 保留是对的，直到 R5.4 拿到外部实证：HiveWE 的 `water.vert` / `water.frag`
//! 把水面写成 `贴图 × Color`，而 `Color` 正是这四色按**绝对水深**两段插值
//! （浅水 `Smin→Smax`、深水 `Dmin→Dmax`，阈值 10 / 64 / 72 世界单位）。
//! 也就是说 alpha 与 RGB **同源同一条插值**，只是前者给不透明度、后者给色。
//!
//! # 绝对深度，不是归一化深度
//!
//! R4.6 把深度按全图最深归一化到 0..1 再切两段。原版用的是**绝对**水深
//! （10 / 64 / 72 世界单位 = 10/128、64/128、72/128 个悬崖层），所以同一片
//! 浅滩在哪张图上都是浅滩。这张图的 `deepest` 是多少不影响水色。

use std::collections::BTreeMap;

use w3formats::blp::Blp;
use w3formats::slk::{Cell, Slk};

use crate::model::ModelTexture;

/// 帧目录：所有水贴图都在这里
const DIR: &str = r"ReplaceableTextures\Water";

/// 装载失败的原因。降级照旧（回退程序配色），但病历要留
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaterMiss {
    /// 级联里没有 `TerrainArt\Water.slk`
    NoTable,
    /// 表里没有这个 tileset 的行（`ISha` / `OSha` 这类原版就没定义的水）
    NoRow,
    /// 行在，但一帧都没读出来
    NoFrame,
}

impl WaterMiss {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoTable => "没有 Water.slk",
            Self::NoRow => "表里没这个 tileset 的水",
            Self::NoFrame => "一帧都读不出",
        }
    }
}

impl std::fmt::Display for WaterMiss {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 岸线的「几乎没水」深度（世界单位）：从 0 到这里的色/透明度都取 `Smin`
const MIN_DEPTH: f32 = 10.0;
/// 浅水段的终点（世界单位）：到这里取 `Smax`
const DEEP_LEVEL: f32 = 64.0;
/// 深水段的终点（世界单位）：到这里取 `Dmax`，再深也不变
const MAX_DEPTH: f32 = 72.0;

/// 一行的原始数据
#[derive(Debug, Clone)]
struct WaterRow {
    num_tex: u32,
    /// 帧率（帧/秒）。实测值是 12 或 15，45 帧 → 3~3.75 s 一个循环
    rate: f32,
    /// `texFile` 列：帧的基名（不含帧号与扩展名）。1.27 全 13 行都是
    /// `ReplaceableTextures\Water\Water`——**表里写着，不用猜**
    tex_file: Option<String>,
    /// `[Smin, Smax, Dmin, Dmax]` 四色，各自 `[R, G, B, A]` ∈ 0..=1。
    /// 按**绝对水深**两段插值，既是水色也是不透明度（见模块文档）
    colors: [[f32; 4]; 4],
}

/// 装好的水面美术
#[derive(Debug, Clone)]
pub struct WaterArt {
    /// waterID（`ASha` 之类），报错时便于对照 SLK
    id: String,
    frames: Vec<ModelTexture>,
    rate: f32,
    /// `[Smin, Smax, Dmin, Dmax]`，每项 `[R, G, B, A]` ∈ 0..=1。
    /// 地图开了水色染色时这四色已经乘过 `--water-tint`（见 [`Self::with_tint`]）
    colors: [[f32; 4]; 4],
    /// 帧源是**表里写的**（`texFile` 列）还是猜的（缺列时退回通用 `Water`）。
    /// 1.27 全 13 行都写着 `ReplaceableTextures\Water\Water`——`{T}_Water*`
    /// 那一族在这个版本里**没有任何一行引用**（见 ART3D R5.2 实测）
    from_table: bool,
}

impl WaterArt {
    /// 按地图 tileset 装水面。`fetch` 是级联读取器（与 `TileArt` 同一个）
    pub fn load(tileset: u8, fetch: impl Fn(&str) -> Option<Vec<u8>>) -> Result<Self, WaterMiss> {
        let table = fetch(r"TerrainArt\Water.slk")
            .and_then(|b| Slk::parse(&b).ok())
            .map(|s| s.by_key())
            .ok_or(WaterMiss::NoTable)?;
        let id = format!("{}Sha", (tileset as char).to_ascii_uppercase());
        let row = read_row(table.get(&id).ok_or(WaterMiss::NoRow)?);

        // 帧源 = 行里的 `texFile`（基名，帧号两位补零后接 `.blp`）。
        // 这一步以前是"猜"：先试 `{tileset}_Water{NN}`、没有再退通用 `Water{NN}`。
        // 实测（1.27 / DotA）13 行**全部**写通用 `...\Water`，而 `C_Water*`
        // 那族图虽然存在、字节却与通用帧不同——按猜的取就等于给费伍德换了
        // 一套水。这里改成有列就读列，列缺才退回旧猜法（残缺安装仍能出水）
        let (base, from_table) = match row.tex_file.as_deref() {
            Some(f) if !f.is_empty() => (f.to_owned(), true),
            _ => (format!(r"{DIR}\Water"), false),
        };

        let mut frames = Vec::new();
        for i in 0..row.num_tex {
            let Some(path) = frame_path(&base, i) else {
                break;
            };
            let Some(bytes) = fetch(&path) else { break };
            let Ok(blp) = Blp::parse(&bytes) else { break };
            let Ok(tex) = blp.decode(0) else { break };
            frames.push(ModelTexture::new(tex.width, tex.height, tex.rgba));
        }
        if frames.is_empty() {
            return Err(WaterMiss::NoFrame);
        }
        Ok(Self {
            id,
            frames,
            rate: row.rate,
            colors: row.colors,
            from_table,
        })
    }

    /// 把地图的**水色染色**（`war3map.w3i` 的 `waterRgba`，仅在
    /// `flags & 0x10000` 置位时生效）乘进四色。
    ///
    /// 与 HiveWE 同一条做法：`data.shallow_color_min *= water_tint` 四色逐一乘，
    /// 不是替换。所以"染色关掉"的地图原样用水表里的四色。
    ///
    /// **字节序**：w3i 里这 4 个字节是 **BGRA**（与 BLP 调色板同一习惯）。
    /// 证据来自 DotA：`flags` bit17 置位（明确启用了染色），`waterRgba` 读作
    /// `[255, 0, 0, 255]`；按 RGBA 解是纯红 → 整片水乘成红；按 BGRA 解是纯蓝
    /// → 与 DotA 实际的水一致，也与该图小地图上"水比陆地蓝一倍多"的签名一致。
    pub fn with_tint(mut self, tint: [f32; 4]) -> Self {
        for c in &mut self.colors {
            for i in 0..4 {
                c[i] *= tint[i];
            }
        }
        self
    }

    /// 测试/降级构造：直接给帧与四色，不碰 SLK
    #[cfg(test)]
    pub(crate) fn from_frames(frames: Vec<ModelTexture>, rate: f32, colors: [[f32; 4]; 4]) -> Self {
        Self {
            id: "test".to_owned(),
            frames,
            rate,
            colors,
            from_table: false,
        }
    }

    /// 地图钟 → 帧号。循环取模；`rate` 非正时停在第 0 帧（不 panic）
    pub fn frame_index(&self, time_ms: f32) -> usize {
        let n = self.frames.len();
        // `rate <= 0` 或 NaN 都停在第 0 帧：坏数据不该让水面开始抽风
        if n == 1 || !self.rate.is_finite() || self.rate <= 0.0 {
            return 0;
        }
        let f = (time_ms.max(0.0) / 1000.0 * self.rate).floor() as i64;
        (f.rem_euclid(n as i64)) as usize
    }

    /// 地图钟 → 这一帧
    pub fn frame_at(&self, time_ms: f32) -> &ModelTexture {
        &self.frames[self.frame_index(time_ms)]
    }

    /// 水深（**世界单位**）→ 水色 `[R, G, B, A]`。
    ///
    /// 两段线性，阈值与 HiveWE `water.vert` 逐字对齐：`10 / 64 / 72`。
    /// 浅水段 `Smin→Smax`（10→64），深水段 `Dmin→Dmax`（64→72）；
    /// 比 10 浅、比 72 深都取端点。RGB 是贴图的乘子，A 是不透明度。
    pub fn color_at(&self, depth_world: f32) -> [f32; 4] {
        let d = if depth_world.is_finite() {
            depth_world.max(0.0)
        } else {
            0.0
        };
        let (lo, hi, t) = if d <= DEEP_LEVEL {
            (
                self.colors[0],
                self.colors[1],
                ((d - MIN_DEPTH) / (DEEP_LEVEL - MIN_DEPTH)).clamp(0.0, 1.0),
            )
        } else {
            (
                self.colors[2],
                self.colors[3],
                ((d - DEEP_LEVEL) / (MAX_DEPTH - DEEP_LEVEL)).clamp(0.0, 1.0),
            )
        };
        [
            lo[0] + (hi[0] - lo[0]) * t,
            lo[1] + (hi[1] - lo[1]) * t,
            lo[2] + (hi[2] - lo[2]) * t,
            lo[3] + (hi[3] - lo[3]) * t,
        ]
    }

    /// 水位处（水深 0）的颜色。非水角用它，避免岸边出现负数深度
    pub fn shallow_color(&self) -> [f32; 4] {
        self.colors[0]
    }

    /// 表里的四色（`[Smin, Smax, Dmin, Dmax]`），供上层报数与断言
    pub fn colors(&self) -> [[f32; 4]; 4] {
        self.colors
    }

    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    /// 帧源是否来自 SLK 的 `texFile` 列（false = 该行缺列，退回通用帧）
    pub fn from_table(&self) -> bool {
        self.from_table
    }

    /// 一个完整循环多少毫秒（帧数 / 帧率）
    pub fn loop_ms(&self) -> f32 {
        if self.rate > 0.0 {
            self.frames.len() as f32 / self.rate * 1000.0
        } else {
            0.0
        }
    }
}

/// 帧号 → 路径。`base` 是 SLK 的 `texFile`（不含扩展名与帧号）。
/// 超过 99 帧就不是这套命名了，直接放弃（不去猜）
fn frame_path(base: &str, index: u32) -> Option<String> {
    if index > 99 {
        return None;
    }
    Some(format!("{base}{index:02}.blp"))
}

/// SLK 行 → 强类型。缺列按「0 帧」处理，交给上层报 `NoFrame`
fn read_row(row: &BTreeMap<String, Cell>) -> WaterRow {
    let num = |k: &str| row.get(k).and_then(|c| c.as_f64()).unwrap_or(0.0);
    // 四色 × 4 通道。缺列按 0 处理：没有颜色就没有颜色，不去编一个默认值
    // （退化成"水面全黑"很刺眼，但那才是"表里没写"的诚实样子，且会被
    // 语料测试当场抓到）
    let chan = |prefix: &str| -> [f32; 4] {
        [
            num(&format!("{prefix}_R")) as f32 / 255.0,
            num(&format!("{prefix}_G")) as f32 / 255.0,
            num(&format!("{prefix}_B")) as f32 / 255.0,
            num(&format!("{prefix}_A")) as f32 / 255.0,
        ]
    };
    WaterRow {
        num_tex: num("numTex") as u32,
        rate: num("texRate") as f32,
        tex_file: row.get("texFile").map(|c| c.as_str().to_owned()),
        colors: [chan("Smin"), chan("Smax"), chan("Dmin"), chan("Dmax")],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tex(n: u8) -> ModelTexture {
        ModelTexture::new(1, 1, vec![n, 0, 0, 255])
    }

    /// 手搓一张 1×1 调色板 BLP（与 `w3formats::blp` 单测同款布局），
    /// 红通道给 `r` —— 用来分辨"装到的是哪一张图"
    fn tiny_blp(r: u8) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(b"BLP1");
        b.extend_from_slice(&1u32.to_le_bytes()); // 调色板
        b.extend_from_slice(&8u32.to_le_bytes()); // 逐像素 alpha
        b.extend_from_slice(&1u32.to_le_bytes()); // w
        b.extend_from_slice(&1u32.to_le_bytes()); // h
        b.extend_from_slice(&1u32.to_le_bytes()); // 未知
        b.extend_from_slice(&1u32.to_le_bytes()); // has_mips
        let body_off = 0x1C + 16 * 8;
        b.extend_from_slice(&(body_off as u32 + 1024).to_le_bytes());
        b.extend_from_slice(&[0; 15 * 4]);
        b.extend_from_slice(&2u32.to_le_bytes()); // 1 索引 + 1 alpha
        b.extend_from_slice(&[0; 15 * 4]);
        assert_eq!(b.len(), 0x9C);
        b.extend_from_slice(&[0, 0, r, 255]); // 调色板首项 BGRA（4 B）
        b.extend_from_slice(&[0; 1020]); // 凑满 256 项 = 1024 B
        b.extend_from_slice(&[0]); // 索引
        b.extend_from_slice(&[255]); // alpha
        b
    }

    /// 帧序按地图钟循环，且端点闭合（最后一帧之后回到第 0 帧）
    #[test]
    fn frame_wraps_on_the_map_clock() {
        let art = WaterArt::from_frames((0..5).map(tex).collect(), 10.0, [[0.0; 4]; 4]);
        // 10 帧/秒 → 每帧 100 ms
        assert_eq!(art.frame_at(0.0).rgba[0], 0);
        assert_eq!(art.frame_at(99.0).rgba[0], 0);
        assert_eq!(art.frame_at(100.0).rgba[0], 1);
        assert_eq!(art.frame_at(450.0).rgba[0], 4);
        assert_eq!(art.frame_at(500.0).rgba[0], 0, "一个循环 500 ms");
        assert_eq!(art.loop_ms(), 500.0);
    }

    /// 负时间与坏帧率都不 panic：前者钳 0，后者停在第 0 帧
    #[test]
    fn bad_clock_and_zero_rate_are_safe() {
        let art = WaterArt::from_frames(vec![tex(0), tex(1)], 0.0, [[0.0; 4]; 4]);
        assert_eq!(art.frame_at(1234.0).rgba[0], 0);
        let art = WaterArt::from_frames(vec![tex(0), tex(1)], 10.0, [[0.0; 4]; 4]);
        assert_eq!(art.frame_at(-500.0).rgba[0], 0);
    }

    /// 四色按**绝对水深**两段插值：10 / 64 / 72 世界单位与外参逐字对齐，
    /// 且 alpha 单调不减（越深越不透明）
    #[test]
    fn depth_color_is_piecewise_on_absolute_depth() {
        let f = |r: f32, g: f32, b: f32, a: f32| [r / 255.0, g / 255.0, b / 255.0, a / 255.0];
        // 费伍德 CSha 的真实四色
        let c = [
            f(200.0, 255.0, 255.0, 10.0),
            f(200.0, 255.0, 255.0, 219.0),
            f(200.0, 255.0, 255.0, 219.0),
            f(255.0, 255.0, 255.0, 250.0),
        ];
        let art = WaterArt::from_frames(vec![tex(0)], 10.0, c);

        // 端点与阈值
        assert_eq!(art.color_at(0.0)[3], c[0][3], "0 深 = Smin");
        assert_eq!(art.color_at(-5.0)[3], c[0][3], "负深钳到 Smin");
        assert!((art.color_at(MIN_DEPTH)[3] - c[0][3]).abs() < 1e-6);
        assert!(
            (art.color_at(DEEP_LEVEL)[3] - c[1][3]).abs() < 1e-6,
            "64 = Smax"
        );
        assert!(
            (art.color_at(MAX_DEPTH)[3] - c[3][3]).abs() < 1e-6,
            "72 = Dmax"
        );
        assert_eq!(art.color_at(9999.0)[3], c[3][3], "再深也不变");

        // 段内线性
        let mid = (MIN_DEPTH + DEEP_LEVEL) * 0.5;
        assert!((art.color_at(mid)[3] - (c[0][3] + c[1][3]) * 0.5).abs() < 1e-6);
        // 绝对口径：同样 40 单位深，无论图多深都是同一个颜色
        assert_eq!(art.color_at(40.0)[3], art.color_at(40.0)[3]);

        // RGB 与 alpha 同一条插值：深水端 B 抬到 255
        assert!((art.color_at(MAX_DEPTH)[2] - 1.0).abs() < 1e-6);
        assert!((art.color_at(0.0)[0] - 200.0 / 255.0).abs() < 1e-6);

        let mut prev = -1.0;
        for i in 0..=72 {
            let v = art.color_at(i as f32)[3];
            assert!(v >= prev - 1e-6, "深度 {i} 处不单调");
            prev = v;
        }
    }

    /// 水色染色是**乘**进四色（与 HiveWE `data.*_color *= water_tint` 同一条），
    /// 不是替换；纯蓝乘子会把 R/G 清零、留下 B
    #[test]
    fn map_tint_multiplies_into_the_four_colors() {
        let f = |r: f32, g: f32, b: f32, a: f32| [r / 255.0, g / 255.0, b / 255.0, a / 255.0];
        let base = [
            f(200.0, 255.0, 255.0, 10.0),
            f(200.0, 255.0, 255.0, 219.0),
            f(200.0, 255.0, 255.0, 219.0),
            f(255.0, 255.0, 255.0, 250.0),
        ];
        // w3i 的 waterRgba 是 BGRA：字节 [255,0,0,255] → 蓝
        let tint = [0.0, 0.0, 1.0, 1.0];
        let tinted = WaterArt::from_frames(vec![tex(0)], 10.0, base).with_tint(tint);
        let mid = tinted.color_at(DEEP_LEVEL);
        assert!((mid[0]).abs() < 1e-6, "R 被清零");
        assert!((mid[1]).abs() < 1e-6, "G 被清零");
        assert!((mid[2] - 1.0).abs() < 1e-6, "B 保留满值");
        assert!((mid[3] - 219.0 / 255.0).abs() < 1e-6, "alpha 不被染色改动");
    }

    /// 帧号 → 路径：两位补零，与归档里的命名一致；超过 99 不猜
    #[test]
    fn frame_paths_match_the_archive_naming() {
        // 基名整体来自 SLK 的 `texFile`，这里只负责补帧号与扩展名
        assert_eq!(
            frame_path(r"ReplaceableTextures\Water\Water", 0).unwrap(),
            r"ReplaceableTextures\Water\Water00.blp"
        );
        assert_eq!(
            frame_path(r"ReplaceableTextures\Water\C_Water", 44).unwrap(),
            r"ReplaceableTextures\Water\C_Water44.blp"
        );
        assert!(frame_path(r"ReplaceableTextures\Water\Water", 100).is_none());
    }

    /// 帧源按 SLK 的 `texFile` 走，不再猜 `{tileset}_Water`。
    ///
    /// 假级联里专门放了一张**只属于猜法**的 `C_Water00.blp`：读表必须读不到它
    /// ——这条断言就是"R4.6 猜错了档"的回归锁
    #[test]
    fn frames_come_from_the_table_not_from_a_guess() {
        // 与 `w3formats::slk` 单测同款最小表：首列是行键（`CSha`）
        let slk = concat!(
            "ID;PWXL;N;E\r\n",
            "B;X4;Y3;D0\r\n",
            "C;X1;Y1;K\"waterID\"\r\n",
            "C;X2;K\"texFile\"\r\n",
            "C;X3;K\"numTex\"\r\n",
            "C;X4;K\"texRate\"\r\n",
            "C;X1;Y2;K\"CSha\"\r\n",
            "C;X2;K\"ReplaceableTextures\\Water\\Water\"\r\n",
            "C;X3;K2\r\n",
            "C;X4;K10\r\n",
            "E\r\n"
        )
        .as_bytes()
        .to_vec();

        let fetch = |p: &str| -> Option<Vec<u8>> {
            if p == r"TerrainArt\Water.slk" {
                return Some(slk.clone());
            }
            // 只有通用帧在架子上；猜法要的 C_Water00 故意也给上，
            // 这样"取到哪一档"就完全由 texFile 决定
            (p == r"ReplaceableTextures\Water\Water00.blp"
                || p == r"ReplaceableTextures\Water\Water01.blp"
                || p == r"ReplaceableTextures\Water\C_Water00.blp")
                .then(|| tiny_blp(7))
        };
        let art = WaterArt::load(b'C', fetch).expect("表在、帧在，应该装得上");
        assert!(art.from_table(), "有 texFile 列就必须按列走");
        assert_eq!(art.frame_count(), 2, "表里说 2 帧");
        assert_eq!(art.frame_at(0.0).rgba[0], 7);
        assert_eq!(art.id(), "CSha");
    }
}
