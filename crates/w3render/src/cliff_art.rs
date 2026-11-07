//! 崖面美术（S6 地形支柱第二刀）：`TerrainArt\CliffTypes.slk` → 崖贴图
//! 与模型路径族。
//!
//! 表结构（1.27 实测 26 行）：行键 `cliffID`（= 地图 `cliff_tilesets` 的
//! 4CC），列 `cliffModelDir` / `rampModelDir` / `texDir` / `texFile` /
//! `groundTile` 等。崖面模型**零 TEXS**——贴图由地图侧外绑：每行给出
//! `texDir\texFile`（DotA：CCgr→`ReplaceableTextures\Cliff\Cliff1`、
//! CCdi→`...\Cliff0`）。
//!
//! 模型文件名 = `Doodads\Terrain\{cliffModelDir}\{cliffModelDir}{形状}{变体}.mdx`；
//! 每形状的可用变体数**表里没有**——由 [`probe_variations`] 按级联
//! 实探（读 0..=9 直到 miss；实测 war3.mpq 每形 2..7 个）。

use std::collections::BTreeMap;

use w3formats::blp::Blp;
use w3formats::slk::{Cell, Slk};

use crate::model::ModelTexture;

/// 装载失败的原因。降级照旧（不出崖面），但病历要留
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliffMiss {
    /// 级联里没有 `TerrainArt\CliffTypes.slk`
    NoTable,
    /// 表里没有这个 cliffID 的行
    NoRow(String),
    /// 行在但贴图读不出/解不了码
    NoTexture(String),
}

impl CliffMiss {
    pub fn as_str(&self) -> &str {
        match self {
            Self::NoTable => "没有 CliffTypes.slk",
            Self::NoRow(_) => "表里没这个 cliffID",
            Self::NoTexture(_) => "崖贴图读不出",
        }
    }
    /// 相关 cliffID（报错对照用；NoTable 无）
    pub fn id(&self) -> Option<&str> {
        match self {
            Self::NoTable => None,
            Self::NoRow(id) | Self::NoTexture(id) => Some(id),
        }
    }
}

impl std::fmt::Display for CliffMiss {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// 一个地图崖纹理槽（与 `cliff_tilesets` 同序）
#[derive(Debug, Clone)]
struct CliffType {
    /// 模型目录（`Cliffs` / `CityCliffs`——文件名前缀同目录名）
    model_dir: String,
    /// 解码后的崖贴图（材质 0 外绑给零 TEXS 的崖面模型）
    texture: Option<ModelTexture>,
}

/// 装好的崖面美术
#[derive(Debug, Clone)]
pub struct CliffArt {
    slots: Vec<CliffType>,
}

/// 行里挑字符串列（`_` 是表里的「无值」占位，按空处理）
fn cell_str(row: &BTreeMap<String, Cell>, key: &str) -> String {
    row.get(key)
        .map(|c| c.as_str().to_owned())
        .filter(|s| !s.is_empty() && s != "_")
        .unwrap_or_default()
}

impl CliffArt {
    /// 按地图 `cliff_tilesets` 装崖贴图。`fetch` 是级联读取器（与
    /// `TileArt`/`WaterArt` 同一个）。缺行/缺图**只降级对应槽**（槽贴图
    /// None → 用别槽/跳过），不整包失败——残缺安装仍能出崖面
    pub fn load(cliff_tilesets: &[[u8; 4]], fetch: impl Fn(&str) -> Option<Vec<u8>>) -> Self {
        let table = fetch(r"TerrainArt\CliffTypes.slk")
            .and_then(|b| Slk::parse(&b).ok())
            .map(|s| s.by_key());
        let mut slots = Vec::with_capacity(cliff_tilesets.len());
        for code in cliff_tilesets {
            let id = String::from_utf8_lossy(code).into_owned();
            let Some(table) = table.as_ref() else {
                slots.push(CliffType {
                    model_dir: "Cliffs".to_owned(),
                    texture: None,
                });
                continue;
            };
            let Some(row) = table.get(&id) else {
                slots.push(CliffType {
                    model_dir: "Cliffs".to_owned(),
                    texture: None,
                });
                continue;
            };
            let model_dir = {
                let d = cell_str(row, "cliffModelDir");
                if d.is_empty() {
                    "Cliffs".to_owned()
                } else {
                    d
                }
            };
            let tex_path = format!(
                r"{}\{}.blp",
                cell_str(row, "texDir"),
                cell_str(row, "texFile")
            );
            let texture = fetch(&tex_path).and_then(|bytes| {
                let blp = Blp::parse(&bytes).ok()?;
                let tex = blp.decode(0).ok()?;
                Some(ModelTexture::new(tex.width, tex.height, tex.rgba))
            });
            slots.push(CliffType { model_dir, texture });
        }
        Self { slots }
    }

    /// 槽数（= 地图 cliff_tilesets 长度）
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// 槽的崖贴图（越界/缺装如实 None——调用方降级）
    pub fn texture(&self, ix: u8) -> Option<&ModelTexture> {
        self.slots
            .get(usize::from(
                ix.min(self.slots.len().saturating_sub(1) as u8),
            ))
            .and_then(|s| s.texture.as_ref())
    }

    /// 槽的模型目录（越界钳首槽；空表退通用 `Cliffs`）
    pub fn model_dir(&self, ix: u8) -> &str {
        if self.slots.is_empty() {
            return "Cliffs";
        }
        let i = usize::from(ix.min(self.slots.len().saturating_sub(1) as u8));
        &self.slots[i].model_dir
    }

    /// 形状 → 模型路径（变体号拼在尾部）
    pub fn model_path(&self, ix: u8, shape: &[u8; 4], variation: u8) -> String {
        let dir = self.model_dir(ix);
        format!(
            r"Doodads\Terrain\{dir}\{dir}{}{variation}.mdx",
            String::from_utf8_lossy(shape)
        )
    }

    /// 装载病历：逐槽 (cliffID, 缺什么)——w3cli 打印用
    pub fn misses(&self, cliff_tilesets: &[[u8; 4]]) -> Vec<(String, &'static str)> {
        cliff_tilesets
            .iter()
            .zip(&self.slots)
            .filter(|(_, s)| s.texture.is_none())
            .map(|(code, _)| (String::from_utf8_lossy(code).into_owned(), "崖贴图缺"))
            .collect()
    }
}

/// 探测某形状的可用变体数：读 `{dir}{shape}{0..=9}.mdx` 直到第一个 miss。
/// 返回至少 1（连 0 号都没有 = 模型族缺席，调用方按 0 个模型处理）
pub fn probe_variations(
    model_dir: &str,
    shape: &[u8; 4],
    fetch: impl Fn(&str) -> Option<Vec<u8>>,
) -> u8 {
    for v in 0u8..10 {
        let path = format!(
            r"Doodads\Terrain\{model_dir}\{model_dir}{}{v}.mdx",
            String::from_utf8_lossy(shape)
        );
        if fetch(&path).is_none() {
            return v;
        }
    }
    10
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// 极简 CliffTypes.slk（两行：CCgr/CCdi），水位表同款 SLK 语法
    fn slk() -> Vec<u8> {
        b"ID;PWXL;N;E\r\nB;Y3;X5;D0 0 2 4\r\nC;Y1;X1;K\"cliffID\"\r\nC;X2;K\"cliffModelDir\"\r\nC;X3;K\"texDir\"\r\nC;X4;K\"texFile\"\r\nC;Y2;X1;K\"CCgr\"\r\nC;X2;K\"Cliffs\"\r\nC;X3;K\"RT\\\\Cliff\"\r\nC;X4;K\"Cliff1\"\r\nC;Y3;X1;K\"CCdi\"\r\nC;X2;K\"Cliffs\"\r\nC;X3;K\"RT\\\\Cliff\"\r\nC;X4;K\"Cliff0\"\r\nE".to_vec()
    }

    #[test]
    fn loads_rows_and_builds_paths() {
        let files = BTreeMap::from([
            // 两张 1×1 假 BLP？——decode 要真 BLP，这里只给表，贴图缺省
            (r"TerrainArt\CliffTypes.slk", slk()),
        ]);
        let art = CliffArt::load(&[*b"CCgr", *b"CCdi"], |p| files.get(p).cloned());
        assert_eq!(art.len(), 2);
        // 贴图缺席如实 None；模型目录与路径仍可解析（模型路径不依赖贴图）
        assert!(art.texture(0).is_none());
        assert_eq!(art.model_dir(0), "Cliffs");
        assert_eq!(
            art.model_path(0, b"BBAA", 3),
            r"Doodads\Terrain\Cliffs\CliffsBBAA3.mdx"
        );
        // 病历逐槽点名
        let misses = art.misses(&[*b"CCgr", *b"CCdi"]);
        assert_eq!(misses.len(), 2);
        assert_eq!(misses[0].0, "CCgr");
    }

    #[test]
    fn index_clamps_and_empty_falls_back() {
        let files = BTreeMap::from([(r"TerrainArt\CliffTypes.slk", slk())]);
        let art = CliffArt::load(&[*b"CCgr"], |p| files.get(p).cloned());
        // nibble 越界（如 15）钳到槽内
        assert_eq!(art.model_dir(15), "Cliffs");
        // 空表：退通用目录
        let empty = CliffArt::load(&[], |p| files.get(p).cloned());
        assert_eq!(empty.model_dir(0), "Cliffs");
        assert!(empty.texture(0).is_none());
    }

    #[test]
    fn probe_counts_until_first_miss() {
        let files = BTreeMap::from([
            (r"Doodads\Terrain\Cliffs\CliffsBBAA0.mdx", vec![1u8]),
            (r"Doodads\Terrain\Cliffs\CliffsBBAA1.mdx", vec![1u8]),
        ]);
        assert_eq!(
            probe_variations("Cliffs", b"BBAA", |p| files.get(p).cloned()),
            2
        );
        // 全缺席 → 0
        assert_eq!(probe_variations("Cliffs", b"CCCA", |_| None), 0);
    }
}
