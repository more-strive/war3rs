//! w3map —— 整图装载
//!
//! 分层：`w3mpq`（容器字节）→ `w3formats`（单段字节→结构）→ **本 crate**（一次装载
//! 全部段并聚合成一个 [`Map`]），供 M3 服务端在开局时直接消费。
//!
//! 装载策略：
//! - **必需段**（`war3map.w3i`/`war3map.w3e`）缺失或损坏 → [`Map::load`] 直接报错；
//! - **可选段**缺失属正常（保护图如 DotA 6.83d 没有 units.doo/w3r/imp/w3u/w3t，
//!   实体全由脚本生成），记入 [`LoadReport`]；**存在但解析失败**同样只记录不中断，
//!   由调用方决定严格性（`report.failures()`）。
//!
//! 坐标系约定（与 w3formats 一致）：原点在**西南**，x 向东、y 向北；
//! 地块(tile)=128 世界单位，寻路格=32。wpm/shd 网格与 w3e 地块网格**共原点**。

use w3formats::{
    doo::{DoodadFile, UnitFile},
    imp::ImportList,
    mmp::MinimapPreview,
    shd::ShadowMap,
    w3e::{Terrain, TILE_SIZE},
    w3i::MapInfo,
    w3o::{ObjKind, ObjectTable},
    w3r::RegionFile,
    wpm::PathingMap,
    wts::StringTable,
};
use w3mpq::{MpqError, VirtualFileSystem};

/// 寻路格/阴影格边长（世界单位；1 地块 = 4×4 格）
pub const CELL_SIZE: f32 = 32.0;

/// 七类对象修改表（w3o 族）。字段名即归档内文件名
#[derive(Debug, Clone, Default)]
pub struct ObjectTables {
    /// war3map.w3u 单位
    pub units: Option<ObjectTable>,
    /// war3map.w3t 物品
    pub items: Option<ObjectTable>,
    /// war3map.w3b 可破坏物
    pub destructibles: Option<ObjectTable>,
    /// war3map.w3d 装饰物
    pub doodads: Option<ObjectTable>,
    /// war3map.w3a 技能
    pub abilities: Option<ObjectTable>,
    /// war3map.w3h buff/效果
    pub buffs: Option<ObjectTable>,
    /// war3map.w3q 升级
    pub upgrades: Option<ObjectTable>,
}

/// 聚合后的整张地图。除 `info`/`terrain`/`strings` 外均可缺席（保护图常态）
#[derive(Debug, Clone)]
pub struct Map {
    /// war3map.w3i（必需）
    pub info: MapInfo,
    /// war3map.w3e（必需）
    pub terrain: Terrain,
    /// war3map.wpm
    pub pathing: Option<PathingMap>,
    /// war3map.shd
    pub shadows: Option<ShadowMap>,
    /// war3map.doo（装饰物）
    pub doodads: Option<DoodadFile>,
    /// war3mapUnits.doo（预置单位；DotA 这类脚本生成图没有）
    pub units: Option<UnitFile>,
    /// war3map.mmp
    pub minimap: Option<MinimapPreview>,
    /// war3map.w3r
    pub regions: Option<RegionFile>,
    /// war3map.imp
    pub imports: Option<ImportList>,
    /// war3map.wts（缺席为空表；`display_*` 已套用解析）
    pub strings: StringTable,
    /// w3o 族七张修改表
    pub objects: ObjectTables,
}

/// 单段的装载结局
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SegmentState {
    /// 成功解析
    Loaded,
    /// 归档内没有该文件（保护图常态）
    Absent,
    /// 文件在但解析/读取失败（附原因）
    Failed(String),
}

/// 装载清单：每段的结局。服务端可据此决定对异常图的严格性
#[derive(Debug, Clone, Default)]
pub struct LoadReport {
    pub segments: Vec<(&'static str, SegmentState)>,
}

impl LoadReport {
    fn note(&mut self, name: &'static str, state: SegmentState) {
        self.segments.push((name, state));
    }

    /// 有多少段成功装载
    pub fn loaded_count(&self) -> usize {
        self.segments
            .iter()
            .filter(|(_, s)| *s == SegmentState::Loaded)
            .count()
    }

    /// 缺席段名（顺序同装载序）
    pub fn absent(&self) -> Vec<&'static str> {
        self.segments
            .iter()
            .filter(|(_, s)| *s == SegmentState::Absent)
            .map(|(n, _)| *n)
            .collect()
    }

    /// 存在但失败的段（名字 + 原因）
    pub fn failures(&self) -> Vec<(&'static str, &str)> {
        self.segments
            .iter()
            .filter_map(|(n, s)| match s {
                SegmentState::Failed(why) => Some((*n, why.as_str())),
                _ => None,
            })
            .collect()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum MapError {
    #[error("必需段缺失：{0}")]
    Missing(&'static str),
    #[error("段读取失败：{file}：{source}")]
    Read {
        file: &'static str,
        #[source]
        source: MpqError,
    },
    #[error("段解析失败：{file}：{source}")]
    Parse {
        file: &'static str,
        #[source]
        source: w3formats::FormatError,
    },
}

/// 世界坐标包围盒（西南原点）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldBounds {
    pub left: f32,
    pub bottom: f32,
    pub right: f32,
    pub top: f32,
}

/// 整图可走性网格（[`Map::walkable_grid`] 的返回；模拟 arena 的直接原料）
#[derive(Debug, Clone)]
pub struct WalkGrid {
    /// 格宽/高（行主序，行 0 = 最南）
    pub width: usize,
    pub height: usize,
    /// 1 = 可走（CANT_WALK/BORDER 均清位）
    pub cells: Vec<u8>,
    /// 西南原点（= w3e 偏移，DotA 实测 (-8192,-8192)）
    pub left: f32,
    pub bottom: f32,
}

impl Map {
    /// 从任意 VFS（通常是 `w3mpq::Archive`）一次装载全部地图段。
    ///
    /// 返回聚合 [`Map`] 与逐段清单 [`LoadReport`]；仅必需段（w3i/w3e）失败才返回 Err。
    pub fn load(vfs: &dyn VirtualFileSystem) -> Result<(Map, LoadReport), MapError> {
        let mut report = LoadReport::default();

        // —— 必需段 ——
        let info = require(vfs, "war3map.w3i", &mut report, MapInfo::parse)?;
        let terrain = require(vfs, "war3map.w3e", &mut report, Terrain::parse)?;

        // —— 可选段：缺席正常，损坏只记录 ——
        let pathing = optional(vfs, "war3map.wpm", &mut report, PathingMap::parse);
        let (tw, th) = (terrain.tile_width(), terrain.tile_height());
        let shadows = optional(vfs, "war3map.shd", &mut report, |d| {
            ShadowMap::parse(d, tw, th)
        });
        let doodads = optional(vfs, "war3map.doo", &mut report, DoodadFile::parse);
        let units = optional(vfs, "war3mapUnits.doo", &mut report, UnitFile::parse);
        let minimap = optional(vfs, "war3map.mmp", &mut report, MinimapPreview::parse);
        let regions = optional(vfs, "war3map.w3r", &mut report, RegionFile::parse);
        let imports = optional(vfs, "war3map.imp", &mut report, ImportList::parse);

        // wts：解析器不失败（坏条目计入 skipped）；缺席用空表
        let strings = match vfs.read_file("war3map.wts") {
            Ok(data) => {
                let t = StringTable::parse(&data);
                report.note("war3map.wts", SegmentState::Loaded);
                t
            }
            Err(MpqError::NotFound(_)) => {
                report.note("war3map.wts", SegmentState::Absent);
                StringTable::default()
            }
            Err(e) => {
                report.note("war3map.wts", SegmentState::Failed(e.to_string()));
                StringTable::default()
            }
        };

        // w3o 族：文件名 → ObjKind 一一对应
        let objects = ObjectTables {
            units: load_object_table(vfs, "war3map.w3u", ObjKind::Units, &mut report),
            items: load_object_table(vfs, "war3map.w3t", ObjKind::Items, &mut report),
            destructibles: load_object_table(
                vfs,
                "war3map.w3b",
                ObjKind::Destructables,
                &mut report,
            ),
            doodads: load_object_table(vfs, "war3map.w3d", ObjKind::Doodads, &mut report),
            abilities: load_object_table(vfs, "war3map.w3a", ObjKind::Abilities, &mut report),
            buffs: load_object_table(vfs, "war3map.w3h", ObjKind::Buffs, &mut report),
            upgrades: load_object_table(vfs, "war3map.w3q", ObjKind::Upgrades, &mut report),
        };

        Ok((
            Map {
                info,
                terrain,
                pathing,
                shadows,
                doodads,
                units,
                minimap,
                regions,
                imports,
                strings,
                objects,
            },
            report,
        ))
    }

    /// 地图名（已套用 wts 解析 TRIGSTR 引用）
    pub fn display_name(&self) -> String {
        self.strings.resolve(&self.info.name)
    }

    /// 作者（已套用 wts）
    pub fn display_author(&self) -> String {
        self.strings.resolve(&self.info.author)
    }

    /// 地形覆盖的世界包围盒（w3e 原点 + 地块尺寸）
    pub fn bounds(&self) -> WorldBounds {
        let t = &self.terrain;
        WorldBounds {
            left: t.offset_left,
            bottom: t.offset_bottom,
            right: t.offset_left + t.tile_width() as f32 * TILE_SIZE,
            top: t.offset_bottom + t.tile_height() as f32 * TILE_SIZE,
        }
    }

    /// 世界坐标是否落在地形范围内
    pub fn contains(&self, wx: f32, wy: f32) -> bool {
        let b = self.bounds();
        wx >= b.left && wx < b.right && wy >= b.bottom && wy < b.top
    }

    /// 世界坐标 → 地块坐标（列自西、行自南）。越界返回 None
    pub fn tile_of(&self, wx: f32, wy: f32) -> Option<(usize, usize)> {
        let t = &self.terrain;
        let col = ((wx - t.offset_left) / TILE_SIZE).floor();
        let row = ((wy - t.offset_bottom) / TILE_SIZE).floor();
        if col < 0.0 || row < 0.0 {
            return None;
        }
        let (col, row) = (col as usize, row as usize);
        (col < t.tile_width() && row < t.tile_height()).then_some((col, row))
    }

    /// 世界坐标 → 寻路格坐标（格 32 单位，网格与 w3e 共原点）。
    /// 无 wpm 或越界返回 None。DotA 6.83d 实测验证过共原点（BORDER 环贴网格边缘）
    pub fn pathing_cell_of(&self, wx: f32, wy: f32) -> Option<(usize, usize)> {
        let p = self.pathing.as_ref()?;
        let t = &self.terrain;
        let col = ((wx - t.offset_left) / CELL_SIZE).floor();
        let row = ((wy - t.offset_bottom) / CELL_SIZE).floor();
        if col < 0.0 || row < 0.0 {
            return None;
        }
        let (col, row) = (col as usize, row as usize);
        (col < p.width && row < p.height).then_some((col, row))
    }

    /// 该世界坐标是否可步行（无 wpm / 越界 → None，调用方须当无效处理）。
    /// 禁走（CANT_WALK）与边界环（BORDER）均视为不可走
    pub fn is_walkable(&self, wx: f32, wy: f32) -> Option<bool> {
        use w3formats::wpm::pf_flag;
        let (cx, cy) = self.pathing_cell_of(wx, wy)?;
        let flags = self.pathing.as_ref()?.cell(cx, cy);
        Some(flags & (pf_flag::CANT_WALK | pf_flag::BORDER) == 0)
    }

    /// 整图可走性网格（模拟 arena 接线的中性出口——不引 w3sim，依赖图不动）。
    /// 谓词与 [`Self::is_walkable`] 同规（CANT_WALK | BORDER 均不可走）；
    /// 行主序、行 0 = 南、格 32 单位、原点 = w3e 偏移（与 wpm 共原点）——
    /// 与 sim 侧网格规格 1:1，消费方直接铺格子即可。无 wpm → None
    pub fn walkable_grid(&self) -> Option<WalkGrid> {
        let p = self.pathing.as_ref()?;
        use w3formats::wpm::pf_flag;
        let blocked = pf_flag::CANT_WALK | pf_flag::BORDER;
        Some(WalkGrid {
            width: p.width,
            height: p.height,
            cells: p.cells.iter().map(|f| u8::from(f & blocked == 0)).collect(),
            left: self.terrain.offset_left,
            bottom: self.terrain.offset_bottom,
        })
    }

    /// 世界坐标处地面高度（tilepoint 双线性插值；越界返回 None）。
    /// 角点取 [`w3formats::w3e::Terrain::z_world_at`]——含层项与坡道半层
    /// 抬升的三源定案口径。仅乘加运算，无超越函数，跨平台确定性成立
    pub fn z_at(&self, wx: f32, wy: f32) -> Option<f32> {
        let t = &self.terrain;
        let fx = (wx - t.offset_left) / TILE_SIZE;
        let fy = (wy - t.offset_bottom) / TILE_SIZE;
        if fx < 0.0 || fy < 0.0 || fx > (t.width - 1) as f32 || fy > (t.height - 1) as f32 {
            return None;
        }
        let gx = (fx as usize).min(t.width - 2);
        let gy = (fy as usize).min(t.height - 2);
        let (tx, ty) = (fx - gx as f32, fy - gy as f32);
        let z00 = t.z_world_at(gx, gy);
        let z10 = t.z_world_at(gx + 1, gy);
        let z01 = t.z_world_at(gx, gy + 1);
        let z11 = t.z_world_at(gx + 1, gy + 1);
        let z0 = z00 + (z10 - z00) * tx;
        let z1 = z01 + (z11 - z01) * tx;
        Some(z0 + (z1 - z0) * ty)
    }
}

/// 必需段：任何失败都向上抛
fn require<T>(
    vfs: &dyn VirtualFileSystem,
    file: &'static str,
    report: &mut LoadReport,
    parse: impl FnOnce(&[u8]) -> w3formats::Result<T>,
) -> Result<T, MapError> {
    let data = vfs.read_file(file).map_err(|e| match e {
        MpqError::NotFound(_) => MapError::Missing(file),
        other => MapError::Read {
            file,
            source: other,
        },
    })?;
    match parse(&data) {
        Ok(v) => {
            report.note(file, SegmentState::Loaded);
            Ok(v)
        }
        Err(source) => Err(MapError::Parse { file, source }),
    }
}

/// 可选段：缺席/损坏只记录，不中断装载
fn optional<T>(
    vfs: &dyn VirtualFileSystem,
    file: &'static str,
    report: &mut LoadReport,
    parse: impl FnOnce(&[u8]) -> w3formats::Result<T>,
) -> Option<T> {
    match vfs.read_file(file) {
        Ok(data) => match parse(&data) {
            Ok(v) => {
                report.note(file, SegmentState::Loaded);
                Some(v)
            }
            Err(e) => {
                report.note(file, SegmentState::Failed(e.to_string()));
                None
            }
        },
        Err(MpqError::NotFound(_)) => {
            report.note(file, SegmentState::Absent);
            None
        }
        Err(e) => {
            report.note(file, SegmentState::Failed(e.to_string()));
            None
        }
    }
}

fn load_object_table(
    vfs: &dyn VirtualFileSystem,
    file: &'static str,
    kind: ObjKind,
    report: &mut LoadReport,
) -> Option<ObjectTable> {
    optional(vfs, file, report, |d| ObjectTable::parse(d, kind))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_counts() {
        let mut r = LoadReport::default();
        r.note("a", SegmentState::Loaded);
        r.note("b", SegmentState::Absent);
        r.note("c", SegmentState::Failed("坏".into()));
        assert_eq!(r.loaded_count(), 1);
        assert_eq!(r.absent(), vec!["b"]);
        assert_eq!(r.failures(), vec![("c", "坏")]);
    }
}
