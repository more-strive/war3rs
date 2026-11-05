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
//! # 为什么只取 alpha，不取 RGB
//!
//! `Water.slk` 里还有 `Smin_R/G/B` … `Dmax_R/G/B` 十六个颜色分量，但它们的
//! 语义（空间上的浅→深，还是时间上的帧间摆动）没实证。而贴图本身已经是成品
//! 水色（艾萨拉水是青绿），再乘一遍颜色只会脏。所以这里**只取 alpha 四个锚点**
//! ——那是明确的「水越深越不透明」。RGB 留档在 [`WaterRow`] 里不消费。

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

/// 一行的原始数据（RGB 留档不消费，见模块文档）
#[derive(Debug, Clone)]
struct WaterRow {
    num_tex: u32,
    /// 帧率（帧/秒）。实测值是 12 或 15，45 帧 → 3~3.75 s 一个循环
    rate: f32,
    /// `[Smin_A, Smax_A, Dmin_A, Dmax_A]`，0..=1
    alpha: [f32; 4],
}

/// 装好的水面美术
#[derive(Debug, Clone)]
pub struct WaterArt {
    /// waterID（`ASha` 之类），报错时便于对照 SLK
    id: String,
    frames: Vec<ModelTexture>,
    rate: f32,
    alpha: [f32; 4],
    /// 用了 tileset 专属帧（`A_Water00.blp`）还是通用帧（`Water00.blp`）
    layered: bool,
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

        // 两档：tileset 专属帧优先，其次通用帧。整组要么专属要么通用——
        // 混着用会在动画里跳画风，所以先探第 0 帧决定用哪一档
        let prefix = (tileset as char).to_ascii_uppercase();
        let layered = frame_path(&format!("{prefix}_Water"), 0)
            .and_then(|p| fetch(&p))
            .is_some();
        let stem = if layered {
            format!("{prefix}_Water")
        } else {
            "Water".to_owned()
        };

        let mut frames = Vec::new();
        for i in 0..row.num_tex {
            let Some(path) = frame_path(&stem, i) else {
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
            alpha: row.alpha,
            layered,
        })
    }

    /// 测试/降级构造：直接给帧，不碰 SLK
    #[cfg(test)]
    pub(crate) fn from_frames(frames: Vec<ModelTexture>, rate: f32, alpha: [f32; 4]) -> Self {
        Self {
            id: "test".to_owned(),
            frames,
            rate,
            alpha,
            layered: false,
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

    /// 深度（0 = 岸边，1 = 最深处）→ 不透明度。
    ///
    /// 四个锚点两段线性：浅端 `Smin→Smax`、深端 `Dmin→Dmax`。实测多数
    /// tileset 的 `Smax_A == Dmin_A`（艾萨拉 150→219），所以中段是连续的
    pub fn alpha_at(&self, depth01: f32) -> f32 {
        let t = depth01.clamp(0.0, 1.0);
        let [s0, s1, d0, d1] = self.alpha;
        if t <= 0.5 {
            s0 + (s1 - s0) * (t * 2.0)
        } else {
            d0 + (d1 - d0) * ((t - 0.5) * 2.0)
        }
    }

    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn layered(&self) -> bool {
        self.layered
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

/// 帧号 → 路径。超过 99 帧就不是这套命名了，直接放弃（不去猜）
fn frame_path(stem: &str, index: u32) -> Option<String> {
    if index > 99 {
        return None;
    }
    Some(format!(r"{DIR}\{stem}{index:02}.blp"))
}

/// SLK 行 → 强类型。缺列按「0 帧」处理，交给上层报 `NoFrame`
fn read_row(row: &BTreeMap<String, Cell>) -> WaterRow {
    let num = |k: &str| row.get(k).and_then(|c| c.as_f64()).unwrap_or(0.0);
    WaterRow {
        num_tex: num("numTex") as u32,
        rate: num("texRate") as f32,
        alpha: [
            num("Smin_A") as f32 / 255.0,
            num("Smax_A") as f32 / 255.0,
            num("Dmin_A") as f32 / 255.0,
            num("Dmax_A") as f32 / 255.0,
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tex(n: u8) -> ModelTexture {
        ModelTexture::new(1, 1, vec![n, 0, 0, 255])
    }

    /// 帧序按地图钟循环，且端点闭合（最后一帧之后回到第 0 帧）
    #[test]
    fn frame_wraps_on_the_map_clock() {
        let art = WaterArt::from_frames((0..5).map(tex).collect(), 10.0, [0.0; 4]);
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
        let art = WaterArt::from_frames(vec![tex(0), tex(1)], 0.0, [0.0; 4]);
        assert_eq!(art.frame_at(1234.0).rgba[0], 0);
        let art = WaterArt::from_frames(vec![tex(0), tex(1)], 10.0, [0.0; 4]);
        assert_eq!(art.frame_at(-500.0).rgba[0], 0);
    }

    /// 深度 → 不透明度：两段线性，且单调不减（越深越不透明）
    #[test]
    fn depth_alpha_is_piecewise_and_monotonic() {
        // 艾萨拉 ASha 的真实锚点：10 / 150 / 219 / 250
        let a = [10.0 / 255.0, 150.0 / 255.0, 219.0 / 255.0, 250.0 / 255.0];
        let art = WaterArt::from_frames(vec![tex(0)], 10.0, a);
        assert!((art.alpha_at(0.0) - a[0]).abs() < 1e-6);
        assert!((art.alpha_at(0.5) - a[1]).abs() < 1e-6, "半深 = Smax");
        assert!((art.alpha_at(1.0) - a[3]).abs() < 1e-6);
        assert!((art.alpha_at(0.25) - (a[0] + a[1]) * 0.5).abs() < 1e-6);
        let mut prev = -1.0;
        for i in 0..=20 {
            let v = art.alpha_at(i as f32 / 20.0);
            assert!(v >= prev - 1e-6, "深度 {i}/20 处不单调");
            prev = v;
        }
        // 越界钳制
        assert!((art.alpha_at(-1.0) - a[0]).abs() < 1e-6);
        assert!((art.alpha_at(9.0) - a[3]).abs() < 1e-6);
    }

    /// 帧号 → 路径：两位补零，与归档里的命名一致；超过 99 不猜
    #[test]
    fn frame_paths_match_the_archive_naming() {
        assert_eq!(
            frame_path("A_Water", 0).unwrap(),
            r"ReplaceableTextures\Water\A_Water00.blp"
        );
        assert_eq!(
            frame_path("Water", 44).unwrap(),
            r"ReplaceableTextures\Water\Water44.blp"
        );
        assert!(frame_path("Water", 100).is_none());
    }
}
