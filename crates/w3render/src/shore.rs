//! 岸浪（R5.3）：沿水陆边界摆开 `Water.slk` 指定的三个**纯粒子**模型。
//!
//! # 这是什么
//!
//! R4.6 把水面换成了真贴图，R5.2 把粒子接进了 3D 摆放——两条合起来就够画
//! 岸浪了：原版水边的白浪**不是贴图条带，也不是网格**，是三个零 geoset、
//! 零材质的 MDX，里面只有 PRE2 发射器（实测 `Shoreline0.mdx` 1890 B、
//! `ShorelineInsideCorner0.mdx` 1159 B、`ShorelineOutsideCorner0.mdx` 1478 B，
//! 三者 `geosets == 0`）。
//!
//! # 装载链
//!
//! 1. `TerrainArt\Water.slk` 的行键 `{tileset}Sha`
//! 2. `shoreDir` + `shoreSFile` / `shoreICFile` / `shoreOCFile` + 各自 `Var`
//! 3. 路径规约 `{shoreDir}\{name}\{name}{i}.mdx`（`i` 从 0 到 `Var-1`；
//!    `Var=1` 时**只有 `…0.mdx`**——已用 MPQ `(listfile)` 实证，别去找 `…1`）
//! 4. 模型自带两条贴图 `Textures\ShorelineParticleXY.blp` /
//!    `Textures\White_64_Foam1.blp`，`replaceable_id == 0`（不随队伍色变）
//!
//! # 摆放规则（**推断档**，不是内存逆向）
//!
//! 地块级判水：一个地块的 4 个角点里有任意一个是水，就算水地块——这条与
//! 渲染侧 [`crate::terrain3d::geom`] 画水面的条件**逐字一致**，所以浪口
//! 一定压在水面外沿上，不会出现「没水的地方起浪」。
//!
//! - **直线段**：相邻两个地块一水一陆 → 在公共边中点摆
//!   [`ShoreKind::Straight`]，朝向沿边（东西向 yaw 0、南北向 yaw π/2）。
//! - **拐角**：地块顶点周围 4 个地块里水占 1 个 → [`ShoreKind::Inside`]
//!   （水湾内凹的角，陆地在三个象限）；水占 3 个 → [`ShoreKind::Outside`]
//!   （陆角伸进水里）。水占 2 个（对角相交）是单点掐断，不摆——那种形状
//!   原版也不会给浪。
//! - **高度**：取附近**水角点**的 `water_z_world()` 均值，即水面本身。
//! - **不摆的地方**：地图外边界（图外没有地块数据，凭空起浪更假）；
//!   整张图没有水的图（直接零段）。
//!
//! 内/外角的命名按「水占几个象限」定。两个模型的区别实测只有**粒子数与
//! 锥角**（`Inside` 1 个发射器 rate 0.4 / 锥角 15°，`Outside` 2 个发射器
//! 锥角 30°），没有节点、没有朝向数据——所以朝哪边摆观感一样，本模块按
//! 象限对角线给 yaw 只是为了"有据可依"。

use w3assets::mdx::Mdx;
use w3formats::blp::Blp;
use w3formats::slk::Slk;
use w3formats::w3e::{Terrain, TILE_SIZE};

use crate::model::ModelTexture;

/// 装载失败的原因。降级照旧（不画浪），病历要留
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShoreMiss {
    /// 级联里没有 `TerrainArt\Water.slk`
    NoTable,
    /// 表里没有这个 tileset 的行（冰冠/外域这类原版就没定义水）
    NoRow,
    /// 行在，但 `shoreDir` / 三个文件名缺一个
    NoColumn,
    /// 三个模型一个都没读到
    NoModel,
}

impl ShoreMiss {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoTable => "没有 Water.slk",
            Self::NoRow => "表里没这个 tileset 的水",
            Self::NoColumn => "行里缺 shore* 列",
            Self::NoModel => "三个岸浪模型都读不到",
        }
    }
}

impl std::fmt::Display for ShoreMiss {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 三种浪型。`as usize` 就是模型槽位下标
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShoreKind {
    /// 平直岸线（`shoreSFile`）
    Straight = 0,
    /// 水湾内角（`shoreICFile`）
    Inside = 1,
    /// 陆角外角（`shoreOCFile`）
    Outside = 2,
}

impl ShoreKind {
    pub const ALL: [Self; 3] = [Self::Straight, Self::Inside, Self::Outside];

    pub fn label(self) -> &'static str {
        match self {
            Self::Straight => "直线",
            Self::Inside => "内角",
            Self::Outside => "外角",
        }
    }

    /// SLK 里对应的两列：文件名列 + 变体数列
    fn columns(self) -> (&'static str, &'static str) {
        match self {
            Self::Straight => ("shoreSFile", "shoreSVar"),
            Self::Inside => ("shoreICFile", "shoreICVar"),
            Self::Outside => ("shoreOCFile", "shoreOCVar"),
        }
    }
}

/// 一段浪的位置 + 朝向
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShoreSeg {
    pub at: [f32; 3],
    /// 弧度，与 [`crate::model::place::Placement`] 同约定（0 = 模型 +X 朝东）
    pub yaw: f32,
    pub kind: ShoreKind,
}

/// 一个装好的岸浪模型（MDX + 逐贴图槽的解码结果）
#[derive(Debug, Clone)]
pub struct ShoreModel {
    pub mdx: Mdx,
    pub textures: Vec<Option<ModelTexture>>,
}

/// 装好的岸浪美术：模型 + 这一张图上的全部摆放点
#[derive(Debug, Clone)]
pub struct ShoreArt {
    id: String,
    /// 下标 = [`ShoreKind`]；`None` = 该型没有模型（缺文件/解析失败）
    models: Vec<Option<ShoreModel>>,
    segs: Vec<ShoreSeg>,
    /// `shoreDir` 原文，报错时对照 SLK
    dir: String,
}

impl ShoreArt {
    /// 按地图 tileset 装岸浪。`fetch` 是级联读取器（与 `TileArt`/`WaterArt` 同一个）
    pub fn load(
        tileset: u8,
        terrain: &Terrain,
        fetch: impl Fn(&str) -> Option<Vec<u8>>,
    ) -> Result<Self, ShoreMiss> {
        let table = fetch(r"TerrainArt\Water.slk")
            .and_then(|b| Slk::parse(&b).ok())
            .map(|s| s.by_key())
            .ok_or(ShoreMiss::NoTable)?;
        let id = format!("{}Sha", (tileset as char).to_ascii_uppercase());
        let row = table.get(&id).ok_or(ShoreMiss::NoRow)?;
        let cell = |k: &str| row.get(k).map(|c| c.as_str().to_owned());
        let dir = cell("shoreDir")
            .filter(|s| !s.is_empty())
            .ok_or(ShoreMiss::NoColumn)?;

        let mut models = vec![None, None, None];
        for kind in ShoreKind::ALL {
            let (name_col, var_col) = kind.columns();
            let Some(name) = cell(name_col).filter(|s| !s.is_empty()) else {
                continue;
            };
            // `Var` 是**变体数**：1 表示只有 `…0.mdx`。整组挑完再退，
            // 不在一组里东拼西凑（同一段浪忽大忽小比缺浪更扎眼）
            let var = row
                .get(var_col)
                .and_then(|c| c.as_f64())
                .unwrap_or(1.0)
                .max(1.0) as u32;
            for i in 0..var.min(8) {
                let path = format!(r"{dir}\{name}\{name}{i}.mdx");
                let Some(bytes) = fetch(&path) else { continue };
                let Ok(mdx) = Mdx::parse(&bytes) else {
                    continue;
                };
                let textures = decode_textures(&mdx, &fetch);
                models[kind as usize] = Some(ShoreModel { mdx, textures });
                break;
            }
        }
        if models.iter().all(|m| m.is_none()) {
            return Err(ShoreMiss::NoModel);
        }
        Ok(Self {
            id,
            models,
            segs: segments(terrain),
            dir,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    /// `shoreDir` 原文（`Doodads\LordaeronSummer\Water` 之类）
    pub fn dir(&self) -> &str {
        &self.dir
    }

    pub fn segments(&self) -> &[ShoreSeg] {
        &self.segs
    }

    pub fn model(&self, kind: ShoreKind) -> Option<&ShoreModel> {
        self.models[kind as usize].as_ref()
    }

    /// 地图钟 → 该模型内部时间。
    ///
    /// 岸浪三个模型只有 `Stand 2` / `Stand 3` 两条序列，**没有 0 时刻的帧**：
    /// 两个发射器的可见性轨道从 3633 ms 才起。拿地图钟直接当模型时间，
    /// 等于永远停在序列开头，可见性被夹到 0——浪只剩一个孤零零的粒子。
    /// 所以按序列循环折进去（与装饰物的风摆相位同一条做法）。
    pub fn time_at(&self, kind: ShoreKind, ms: f32) -> f32 {
        let Some(m) = self.model(kind) else {
            return ms;
        };
        let seq = m
            .mdx
            .sequences
            .iter()
            .find(|s| s.end > s.start)
            .or_else(|| m.mdx.sequences.first());
        match seq {
            Some(s) if s.end > s.start => {
                let len = (s.end - s.start) as f32;
                s.start as f32 + ms.rem_euclid(len)
            }
            _ => ms,
        }
    }

    /// 三种浪型里装上了几种
    pub fn model_count(&self) -> usize {
        self.models.iter().flatten().count()
    }

    /// 有多少段因为该型没模型而画不出来
    pub fn uncovered(&self) -> usize {
        self.segs
            .iter()
            .filter(|s| self.models[s.kind as usize].is_none())
            .count()
    }
}

/// 模型自带贴图（路径直给，`replaceable_id == 0`）。读不到就留 `None`，
/// 让 `place::draw` 退回纯色——缺一张贴图不该让整段浪消失
fn decode_textures(
    mdx: &Mdx,
    fetch: &impl Fn(&str) -> Option<Vec<u8>>,
) -> Vec<Option<ModelTexture>> {
    mdx.textures
        .iter()
        .map(|t| {
            if t.replaceable_id != 0 {
                return None;
            }
            let bytes = fetch(&t.path)?;
            let blp = Blp::parse(&bytes).ok()?;
            let tex = blp.decode(0).ok()?;
            Some(ModelTexture::new(tex.width, tex.height, tex.rgba))
        })
        .collect()
}

/// 一张图上的全部岸浪摆放点。
///
/// 纯几何、不碰归档——所以能拿合成地形单测（见本文件 `tests`），
/// 真语料的形状一致性在 `tests/terrain3d_corpus.rs`。
pub fn segments(t: &Terrain) -> Vec<ShoreSeg> {
    let w = t.tile_width();
    let h = t.tile_height();
    if w == 0 || h == 0 {
        return Vec::new();
    }
    // 地块级判水：4 个角点里任意一个是水（与水面绘制同一条口径）
    let water: Vec<bool> = (0..h)
        .flat_map(|r| (0..w).map(move |c| (c, r)))
        .map(|(c, r)| {
            t.cell(c, r).is_water()
                || t.cell(c + 1, r).is_water()
                || t.cell(c, r + 1).is_water()
                || t.cell(c + 1, r + 1).is_water()
        })
        .collect();
    let at = |c: usize, r: usize| water[r * w + c];

    let mut out = Vec::new();

    // 直线段：南北相邻的地块之间（东西向的边）
    for r in 0..h.saturating_sub(1) {
        for c in 0..w {
            if at(c, r) == at(c, r + 1) {
                continue;
            }
            // 水位取**水那一侧地块**的角点：公共边上的两个点可能全是陆角
            // （浪压在水的北沿时，边上的点恰恰都在岸上）
            let wet = if at(c, r) { (c, r) } else { (c, r + 1) };
            let Some(z) = cell_level(t, wet.0, wet.1) else {
                continue;
            };
            let (x, y) = t.world_xy(c, r + 1);
            out.push(ShoreSeg {
                at: [x + TILE_SIZE * 0.5, y, z],
                // 发射区沿模型**局部 Y** 铺开（`length=100`、`width=0`），
                // 所以模型的长边要顺着岸线：东西向的岸 → yaw 90°
                yaw: std::f32::consts::FRAC_PI_2,
                kind: ShoreKind::Straight,
            });
        }
    }
    // 直线段：东西相邻的地块之间（南北向的边）
    for r in 0..h {
        for c in 0..w.saturating_sub(1) {
            if at(c, r) == at(c + 1, r) {
                continue;
            }
            let wet = if at(c, r) { (c, r) } else { (c + 1, r) };
            let Some(z) = cell_level(t, wet.0, wet.1) else {
                continue;
            };
            let (x, y) = t.world_xy(c + 1, r);
            out.push(ShoreSeg {
                at: [x, y + TILE_SIZE * 0.5, z],
                yaw: 0.0,
                kind: ShoreKind::Straight,
            });
        }
    }

    // 拐角：地块顶点周围 4 个地块的水数。1 → 内角、3 → 外角，2 是直过/对角掐断
    for j in 1..h {
        for i in 1..w {
            let quad = [at(i - 1, j - 1), at(i, j - 1), at(i - 1, j), at(i, j)];
            let n = quad.iter().filter(|x| **x).count();
            let kind = match n {
                1 => ShoreKind::Inside,
                3 => ShoreKind::Outside,
                _ => continue,
            };
            // 想要的方向：内角看**水**那一格，外角看**陆**那一格（浪绕着它拐）
            let want = kind == ShoreKind::Inside;
            let Some(idx) = quad.iter().position(|x| *x == want) else {
                continue;
            };
            let (dx, dy) = match idx {
                0 => (-1.0f32, -1.0f32),
                1 => (1.0, -1.0),
                2 => (-1.0, 1.0),
                _ => (1.0, 1.0),
            };
            let Some(z) = level(t, &corner_points(t, i, j)) else {
                continue;
            };
            let (x, y) = t.world_xy(i, j);
            // 与 `Placement::matrix` 同一条理由放行 sin/cos/atan2：
            // 渲染不承担位级确定性义务
            #[allow(clippy::disallowed_methods)]
            let yaw = dy.atan2(dx);
            out.push(ShoreSeg {
                at: [x, y, z],
                yaw,
                kind,
            });
        }
    }
    out
}

/// 顶点周围 3×3 的角点（水位取这些点里"是水"的那些）
fn corner_points(t: &Terrain, i: usize, j: usize) -> Vec<(usize, usize)> {
    let mut v = Vec::with_capacity(9);
    for r in j.saturating_sub(1)..=(j + 1).min(t.height - 1) {
        for c in i.saturating_sub(1)..=(i + 1).min(t.width - 1) {
            v.push((c, r));
        }
    }
    v
}

/// 一个地块 4 个角点里水角点的水面高度均值
fn cell_level(t: &Terrain, c: usize, r: usize) -> Option<f32> {
    level(t, &[(c, r), (c + 1, r), (c, r + 1), (c + 1, r + 1)])
}

/// 一组角点里水角点的水面高度均值。一个水角点都没有 → `None`（不摆）
fn level(t: &Terrain, pts: &[(usize, usize)]) -> Option<f32> {
    let (mut acc, mut n) = (0.0f32, 0u32);
    for &(c, r) in pts {
        let p = t.cell(c, r);
        if p.is_water() {
            acc += p.water_z_world();
            n += 1;
        }
    }
    (n > 0).then(|| acc / n as f32)
}

#[cfg(test)]
mod tests;
