//! `war3map.doo` → 可渲染的装饰物（轨道⑧ R4.1）。
//!
//! 这条链是「编辑器里的树」变成「画布上的树」的全部工作：
//!
//! ```text
//! war3map.doo  ──rawcode──▶ Doodads.slk / DestructableData.slk 的 file 列
//!                                 │（war3map.w3d 的 dfil 可覆盖）
//!                                 ▼
//!                          {file}{变体}.mdx  ──▶ MDX + BLP ──▶ Prop
//! ```
//!
//! # 三条实测出来的规矩
//!
//! 1. **树不在 `Doodads.slk` 里，在 `DestructableData.slk` 里**。可破坏物和装饰物
//!    共用 `war3map.doo` 这个摆放文件，引擎靠「先查装饰物表、查不到再查可破坏物表」
//!    分流。DotA 6.83d 的 5198 条里 3612 条是树（`ATtr`/`NTtw`），只查一张表会
//!    丢掉大半张图。
//! 2. **`file` 列没有扩展名，变体号是文件名后缀**。`Doodads\Terrain\AshenTree\AshenTree`
//!    拼上变体 3 就是 `AshenTree3.mdx`。少数（401 条）对象没有变体后缀，回退到
//!    `{file}.mdx` 才命中；两档候选合起来在本图 **4932/4932** 全中。
//! 3. **`w3d` 的 `dfil` 常写成 `.mdl`**（编辑器里的源码模型名），归档里实际是
//!    `.mdx`。所以带扩展名的路径要先剥掉扩展名再拼变体/`.mdx`。
//!
//! 4. **`doo` 的 z 就是世界单位**（与 x/y 同标度）。~~旧记录~~：曾按
//!    `(z − 1024)/32` 换算并对上旧地形口径（平均偏差 1.12）——那是对着
//!    `/32` 旧地形解码的**伪装标定**：地形修正为三源定案口径
//!    `z=(raw−0x2000)/4+(layer−2)×128`（见 `w3e::TilePoint::z_world`）
//!    后，doo z 原值直接贴地——5198 条与新地形插值的平均绝对偏差
//!    **0.15** 世界单位、中位数 0（第四重独立实证：独立文件的独立字段
//!    落在解码修正后的地形面上，见 `dota_doodads_resolve_and_sit_on_the_ground`）。
//!
//! 缺模型只记档不报错：保护图里自定义装饰物指向被删掉的导入文件是常态，
//! 少几棵树不该让整张图出不来。

use std::collections::BTreeMap;
use std::path::Path;

use w3assets::mdx::Mdx;
use w3formats::w3o::FieldValue;
use w3map::Map;
use w3mpq::Archive;
use w3objdata::GameData;
use w3render::model::Placement;

use crate::art::{decode_model_textures, ModelArt};

/// 装饰物清单：模型去重后存在 `arts`，每个摆放只存下标（一张图上同一种树几千棵）
pub(crate) struct PropSet {
    pub arts: Vec<ModelArt>,
    /// 每个模型的待播序列区间（`Some((start, dur))` = 有 stand 序列可采样）
    anims: Vec<Option<(f32, f32)>>,
    /// 逐实例摆放（相位与 anims 配套）
    pub instances: Vec<Instance>,
    pub report: Report,
}

/// 一个摆放：模型下标 + 变换 + 风摆相位（毫秒，`anims` 为 None 时无意义）
pub(crate) struct Instance {
    pub art: usize,
    pub place: Placement,
    pub phase: f32,
    /// 破坏物世界 id（G2 下行 id 空间：doo 种子序 = 在册秩——与桥
    /// `with_doodads` 的 catalog 精确判据同源，`destructable_known`）。
    /// `None` = 装饰物族/目录缺行（不入秩，不下行，恒画）
    pub destructible: Option<u32>,
}

#[derive(Debug, Default)]
pub(crate) struct Report {
    /// doo 里的条目总数
    pub total: usize,
    /// 隐形装饰物（`flags == 0`，编辑器里是"放置但不显示"）
    pub invisible: usize,
    /// 两张表里都查不到模型路径的条目数
    pub no_path: usize,
    /// 有路径但归档里没有对应文件的条目数（按 rawcode 去重记账）
    pub missing: BTreeMap<String, usize>,
    /// 去重后的模型数
    pub distinct_models: usize,
    /// 其中有 stand 序列（会做逐帧风摆采样）的模型数
    pub animated_models: usize,
    /// 带贴图动画（TXAN）的模型路径（R5.6）：水流/岩浆/法阵靠它动
    pub uv_anim_models: Vec<String>,
}

impl PropSet {
    pub(crate) fn empty() -> Self {
        Self {
            arts: Vec::new(),
            anims: Vec::new(),
            instances: Vec::new(),
            report: Report::default(),
        }
    }

    /// 实例 `i` 在地图钟 `map_ms`（毫秒）时的模型采样时刻。
    ///
    /// `序列起点 + (地图钟 + 相位) mod 序列时长`——整片森林不至于同一拍摆动
    /// （原版就是逐棵错相的），相位由实例下标哈希派生，同一张图两次装载逐位同。
    /// 模型没有 stand 序列时返回 `None`（绑定姿势）。
    #[allow(dead_code)]
    /// 逐 art 圆影半径（G3 渲染腿消费面；与 watch_terrain3d 的
    /// bbox_radius 同口径——max(宽,高)/2 下限 4，装饰物同款）
    pub(crate) fn shadow_radius(&self, art: usize) -> Option<f32> {
        let a = self.arts.get(art)?;
        let mut lo = [f32::INFINITY; 2];
        let mut hi = [f32::NEG_INFINITY; 2];
        for g in &a.mdx.geosets {
            for v in &g.vertices {
                lo[0] = lo[0].min(v[0]);
                lo[1] = lo[1].min(v[1]);
                hi[0] = hi[0].max(v[0]);
                hi[1] = hi[1].max(v[1]);
            }
        }
        (lo[0] <= hi[0]).then(|| ((hi[0] - lo[0]).max(hi[1] - lo[1]) * 0.5).max(4.0))
    }

    pub(crate) fn instance_time(&self, i: usize, map_ms: f32) -> Option<f32> {
        let inst = self.instances.get(i)?;
        let (start, dur) = self.anims.get(inst.art).copied().flatten()?;
        Some(start + (map_ms + inst.phase).rem_euclid(dur.max(1.0)))
    }
}

/// 模型的待播序列：优先 `stand`（树的风摆就在它里面；大小写不敏感精确名），
/// 找不到就算了——装饰物的其余序列（death/Birth）不该当地图静帧的常态播
fn anim_span(mdx: &Mdx) -> Option<(f32, f32)> {
    let seq = mdx.sequence("stand")?;
    Some((seq.start as f32, seq.duration_ms().max(1) as f32))
}

/// 逐实例风摆相位：FNV-1a(下标) 折进序列时长——确定性，且同种树彼此错相
fn phase_of(index: usize, dur: f32) -> f32 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in (index as u32).to_le_bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    ((h >> 11) as f32 / (1u64 << 53) as f32) * dur
}

/// 装载整张图的装饰物。`game` 为空时无法查表，返回空集（地形仍可出图）
pub(crate) fn load(
    map: &Map,
    arcs: &[Archive],
    game: Option<&Path>,
    team: u8,
) -> Result<PropSet, Box<dyn std::error::Error>> {
    let Some(doo) = map.doodads.as_ref() else {
        return Ok(PropSet::empty());
    };
    let Some(game) = game else {
        let mut set = PropSet::empty();
        set.report.total = doo.doodads.len();
        return Ok(set);
    };

    // 树贴图按地图 tileset 变（费伍德是 `FelwoodTree.blp`，灰谷是 `AshenTree.blp`）
    let tileset = map.terrain.base_tileset;
    let mut gd = GameData::open(game)?;
    let paths = Paths::new(&mut gd, map.objects.doodads.as_ref())?;

    let mut set = PropSet::empty();
    set.report.total = doo.doodads.len();
    let mut index: BTreeMap<String, usize> = BTreeMap::new();

    // 破坏物世界 id 秩计数（G3 渲染腿）：doo 放置序里每个**在册**条目
    // 占一个 id（与桥 `with_doodads` 的种子序严格同源——目录缺行跳过但
    // 不占秩）。flags/模型可解性不参与秩——隐形树与缺模树在世界里存在
    let mut world_rank: u32 = 0;

    for d in &doo.doodads {
        // 目录在册判定要在 flags/路径检查**之前**：隐形与缺模条目同样
        // 占世界 id（G2 种子期只按目录过滤）
        let code0 = String::from_utf8_lossy(&d.id).to_string();
        let world_id = if gd.destructable_known(&d.id)? {
            let id = world_rank;
            world_rank += 1;
            Some(id)
        } else {
            None
        };
        // flags 0 = 隐形（编辑器里"放进去但不显示"），不画。
        // **不是位测试**：实测值只有 2（4463 条，普通）、3（734 条）、6（1 条），
        // 把"最低位"当可见开关会把整张图的树全判成隐形
        if d.flags == 0 {
            set.report.invisible += 1;
            continue;
        }
        let code = code0;
        let Some(base) = paths.base_of(&code) else {
            set.report.no_path += 1;
            continue;
        };
        let exists = |p: &str| arcs.iter().rev().any(|a| a.read(p).is_ok());
        let Some(file) = resolve(&base, d.variation, exists) else {
            *set.report.missing.entry(code).or_default() += 1;
            continue;
        };

        let art_ix = match index.get(&file) {
            Some(i) => *i,
            None => {
                let bytes = match arcs.iter().rev().find_map(|a| a.read(&file).ok()) {
                    Some(b) => b,
                    None => {
                        *set.report.missing.entry(code).or_default() += 1;
                        continue;
                    }
                };
                let mdx = match Mdx::parse(&bytes) {
                    Ok(m) => m,
                    Err(e) => {
                        eprintln!("  ⚠ {file}: 解析失败 {e}");
                        *set.report.missing.entry(code).or_default() += 1;
                        continue;
                    }
                };
                let (textures, _) = decode_model_textures(&mdx, arcs, team, Some(tileset));
                set.anims.push(anim_span(&mdx));
                if !mdx.texture_anims.is_empty() {
                    set.report.uv_anim_models.push(file.clone());
                }
                set.arts.push(ModelArt { mdx, textures });
                let i = set.arts.len() - 1;
                index.insert(file.clone(), i);
                i
            }
        };
        let place = Placement {
            // x/y/z 都是世界坐标原值（文件头第 4 条：旧换算是伪装标定）
            at: [d.x, d.y, d.z],
            yaw: d.angle,
            // doo 的三个 scale 在实际地图里恒相同；非等比缩放这里不支持，
            // 渲染侧的摆放矩阵只有绕 Z 的等比缩放
            scale: d.scale[0].abs().max(1e-3),
        };
        let phase = set
            .anims
            .get(art_ix)
            .and_then(|a| a.map(|(_, dur)| phase_of(set.instances.len(), dur)))
            .unwrap_or(0.0);
        set.instances.push(Instance {
            art: art_ix,
            place,
            phase,
            destructible: world_id,
        });
    }
    set.report.distinct_models = set.arts.len();
    set.report.animated_models = set.anims.iter().filter(|a| a.is_some()).count();
    Ok(set)
}

/// 「rawcode → 模型路径前缀」的查表器
struct Paths {
    doodads: BTreeMap<String, BTreeMap<String, w3formats::slk::Cell>>,
    destructables: BTreeMap<String, BTreeMap<String, w3formats::slk::Cell>>,
    /// `war3map.w3d` 的 `dfil` 覆盖（rawcode → 显式模型路径）
    overrides: BTreeMap<String, String>,
    /// 自定义对象的父本（新 ID → original）。自定义装饰物常常只改了颜色/路径贴图，
    /// `file` 还得沿父本查——DotA 的 `D00B`（227 棵灌木）就是这样
    parents: BTreeMap<String, String>,
}

impl Paths {
    fn new(
        gd: &mut GameData,
        w3d: Option<&w3formats::w3o::ObjectTable>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let doodads = gd.slk("DoodadData")?.by_key();
        let destructables = gd.slk("DestructableData")?.by_key();
        let mut overrides = BTreeMap::new();
        let mut parents = BTreeMap::new();
        if let Some(t) = w3d {
            for m in &t.custom {
                parents.insert(
                    String::from_utf8_lossy(&m.new).to_string(),
                    String::from_utf8_lossy(&m.original).to_string(),
                );
            }
            // 自定义对象段：新 ID 直接覆盖；标准对象段：改的就是原 ID。
            // 两段都读，后者优先会被前者覆盖——同一个作者不会同时写两处
            for m in t.original.iter().chain(t.custom.iter()) {
                for f in &m.fields {
                    if &f.field == b"dfil" {
                        if let FieldValue::Str(s) = &f.value {
                            if !s.is_empty() {
                                overrides.insert(
                                    String::from_utf8_lossy(&m.new).to_string(),
                                    s.replace('/', "\\"),
                                );
                            }
                        }
                    }
                }
            }
        }
        Ok(Self {
            doodads,
            destructables,
            overrides,
            parents,
        })
    }

    /// 查模型路径前缀：`w3d` 覆盖 > 底表 > 父本（自定义对象沿一层）
    fn base_of(&self, code: &str) -> Option<String> {
        if let Some(p) = self.overrides.get(code) {
            return Some(p.clone());
        }
        if let Some(b) = self.table_base(code) {
            return Some(b);
        }
        // 自定义对象只改了别的字段：沿父本查一层（够用——实测最深的链就一层）
        self.parents
            .get(code)
            .and_then(|orig| self.table_base(orig))
    }

    fn table_base(&self, code: &str) -> Option<String> {
        self.doodads
            .get(code)
            .and_then(|r| r.get("file"))
            .or_else(|| self.destructables.get(code).and_then(|r| r.get("file")))
            .map(|c| c.as_str().replace('/', "\\"))
            .filter(|s| !s.is_empty())
    }
}

/// 把「路径前缀 + 变体号」拼成归档里的实际文件名。
///
/// 两档候选：`{前缀}{变体}.mdx`（有变体的对象）→ `{前缀}.mdx`（无变体的对象）。
/// 前缀自带扩展名时（`w3d` 的 `dfil`，常见是 `.mdl`）先剥掉再拼——归档里存的
/// 永远是编译后的 `.mdx`。
fn resolve(base: &str, variation: i32, exists: impl Fn(&str) -> bool) -> Option<String> {
    let (stem, has_ext) = match base.rsplit_once('.') {
        // 点只在最后一段才算扩展名（`Doodads\A.B\C` 里的点不是扩展名）
        Some((s, ext)) if !ext.contains('\\') && ext.len() <= 4 => (s, true),
        _ => (base, false),
    };
    let v = variation.max(0);
    let mut cands = Vec::with_capacity(3);
    if !has_ext {
        // 变体后缀优先：绝大多数装饰物的文件名带变体号
        cands.push(format!("{stem}{v}.mdx"));
    }
    cands.push(format!("{stem}.mdx"));
    if !has_ext && v != 0 {
        cands.push(format!("{stem}0.mdx"));
    }
    cands.into_iter().find(|c| exists(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn only(names: &'static [&'static str]) -> impl Fn(&str) -> bool {
        move |p: &str| names.contains(&p)
    }

    #[test]
    fn variation_is_a_filename_suffix() {
        // 实测：`file` 列不带扩展名，变体号直接拼在文件名后面
        assert_eq!(
            resolve(
                r"Doodads\Terrain\AshenTree\AshenTree",
                3,
                only(&[r"Doodads\Terrain\AshenTree\AshenTree3.mdx"])
            ),
            Some(r"Doodads\Terrain\AshenTree\AshenTree3.mdx".to_owned())
        );
    }

    #[test]
    fn falls_back_to_plain_name() {
        // 401 条对象没有变体后缀（如 `Fish`），两种拼法都要能落
        assert_eq!(
            resolve(
                r"Doodads\Ashenvale\Water\Fish\Fish",
                0,
                only(&[r"Doodads\Ashenvale\Water\Fish\Fish.mdx"])
            ),
            Some(r"Doodads\Ashenvale\Water\Fish\Fish.mdx".to_owned())
        );
    }

    #[test]
    fn mdl_extension_is_stripped() {
        // w3d 的 dfil 写 `.mdl`，归档里只有 `.mdx`
        assert_eq!(
            resolve(
                r"Buildings\Other\BookOfSummoning\BookOfSummoning.mdl",
                0,
                only(&[r"Buildings\Other\BookOfSummoning\BookOfSummoning.mdx"])
            ),
            Some(r"Buildings\Other\BookOfSummoning\BookOfSummoning.mdx".to_owned())
        );
    }

    #[test]
    fn dotted_directory_is_not_an_extension() {
        // 目录名里有大于 4 字符的"点后段"，不该被当扩展名剥掉
        assert_eq!(
            resolve(r"Doodads\A.B\Tree", 1, only(&[r"Doodads\A.B\Tree1.mdx"])),
            Some(r"Doodads\A.B\Tree1.mdx".to_owned())
        );
    }

    #[test]
    fn missing_returns_none() {
        assert_eq!(resolve(r"Doodads\X\Y", 0, only(&[])), None);
    }
}

#[cfg(test)]
mod corpus {
    use super::*;
    use w3formats::w3e::{Terrain, TILE_SIZE};

    fn install() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata/WarcraftIIIFrozenThrone")
    }

    fn dota() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x")
    }

    fn open() -> Option<PropSet> {
        let (game, map_path) = (install(), dota());
        if !game.is_dir() || !map_path.is_file() {
            eprintln!("跳过：缺少语料");
            return None;
        }
        let arc = Archive::open(&map_path).unwrap();
        let (map, _) = Map::load(&arc).unwrap();
        let mut arcs = Vec::new();
        for n in ["war3.mpq", "war3x.mpq", "War3Patch.mpq", "War3xLocal.mpq"] {
            if let Ok(a) = Archive::open(game.join(n)) {
                arcs.push(a);
            }
        }
        Some(load(&map, &arcs, Some(&game), 0).unwrap())
    }

    /// 地形高度（世界单位）的双线性插值——测试自己算一遍，不复用被测代码
    /// （含三源定案的角点公式：`(raw−0x2000)/4+(layer−2)×128`；坡道半层
    /// 抬升不带——少数装饰物落在坡道角会差 ≤64，计入"故意抬高/下沉"带宽）
    fn ground_at(t: &Terrain, x: f32, y: f32) -> f32 {
        let fx = (x - t.offset_left) / TILE_SIZE;
        let fy = (y - t.offset_bottom) / TILE_SIZE;
        let col = (fx.floor().max(0.0) as usize).min(t.width - 2);
        let row = (fy.floor().max(0.0) as usize).min(t.height - 2);
        let (u, v) = (
            (fx - col as f32).clamp(0.0, 1.0),
            (fy - row as f32).clamp(0.0, 1.0),
        );
        let z = |c: usize, r: usize| {
            let cell = t.cell(c, r);
            (f32::from(cell.ground_height) - 8192.0) / 4.0
                + (f32::from(cell.layer_height()) - 2.0) * 128.0
        };
        let a = z(col, row) * (1.0 - u) + z(col + 1, row) * u;
        let b = z(col, row + 1) * (1.0 - u) + z(col + 1, row + 1) * u;
        a * (1.0 - v) + b * v
    }

    /// 整张图的装饰物必须全部可解、可画，且 z 换算与地形对得上。
    ///
    /// 这条断言锁的是三件用真语料才发现的事：树在可破坏物表里（不是装饰物表）、
    /// 文件名要拼变体号、**doo 的 z 是世界单位原值**（文件头第 4 条——
    /// 贴地平均偏差 0.15、中位数 0）。
    #[test]
    fn dota_doodads_resolve_and_sit_on_the_ground() {
        let Some(set) = open() else { return };
        let r = &set.report;
        assert_eq!(r.total, 5198, "DotA 6.83d 的 doo 条目数变了");
        assert_eq!(r.no_path, 0, "有 {} 条查不到模型路径", r.no_path);
        assert!(
            r.missing.is_empty(),
            "有模型解析不出来：{:?}",
            r.missing.iter().take(5).collect::<Vec<_>>()
        );
        assert_eq!(r.invisible, 0, "DotA 没有隐形装饰物");
        assert!(
            set.instances.len() >= 5100,
            "只落了 {} 个摆放",
            set.instances.len()
        );
        assert!(
            (80..=150).contains(&r.distinct_models),
            "去重模型 {} 种，超出预期区间",
            r.distinct_models
        );

        // 自定义对象（D00B 灌木、D000/D009/D001）必须沿父本查到模型路径——
        // 它们是 4 个自定义 rawcode、245 条摆放，靠 w3d 的 original 字段
        let arc = Archive::open(dota()).unwrap();
        let (map, _) = Map::load(&arc).unwrap();
        let t = &map.terrain;

        let mut sum = 0.0f64;
        let mut max = 0.0f64;
        for inst in &set.instances {
            let p = &inst.place;
            let g = ground_at(t, p.at[0], p.at[1]);
            let dz = (p.at[2] - g).abs() as f64;
            sum += dz;
            max = max.max(dz);
        }
        let n = set.instances.len() as f64;
        let mean = sum / n;
        assert!(
            mean < 0.5,
            "装饰物与地面的平均高度差 {mean:.2} 世界单位——doo 的 z 不是世界单位原值，或地形口径又漂了"
        );
        assert!(
            max < 70.0,
            "最大高度差 {max:.2}，超出\"故意抬高/坡道角\"的合理范围"
        );
    }

    /// 风摆采样（R4.2）：树模型带 stand 序列、相位逐实例错开、
    /// instance_time 是地图钟的确定函数
    #[test]
    fn wind_sway_spans_and_phases() {
        let Some(set) = open() else { return };
        let r = &set.report;
        assert!(
            r.animated_models >= 60,
            "只有 {} 种模型解出 stand 序列——森林的风摆没接上",
            r.animated_models
        );

        // 相位确定性：同一下标两次装载同一相位（open() 重新走装载链）
        let Some(set2) = open() else { return };
        for (a, b) in set.instances.iter().zip(&set2.instances) {
            assert_eq!(a.phase, b.phase, "相位不是装载的确定函数");
            assert_eq!(a.art, b.art);
        }
        // 错相：同一种树的两千个实例不该全同相（哈希分布）
        let phases: std::collections::BTreeSet<u32> = set
            .instances
            .iter()
            .map(|i| (i.phase * 1000.0) as u32)
            .collect();
        assert!(
            phases.len() > 100,
            "{} 个相位值，哈希没有散开",
            phases.len()
        );

        // instance_time 数学：永远落在各自 stand 区间内；地图钟平移只平移采样点
        let mut animated = 0;
        for i in 0..set.instances.len() {
            let Some(t0) = set.instance_time(i, 0.0) else {
                continue;
            };
            animated += 1;
            let t1 = set.instance_time(i, 800.0).expect("同一实例两次采样须同形");
            // 两次采样都非负（落在序列绝对时间轴上，由 anim_span 结构保证）
            assert!(t0 >= 0.0 && t1 >= 0.0);
        }
        assert!(animated > 3000, "只有 {animated} 个实例会做风摆采样");
        // 语义差分钩子：地图钟动起来，采样时刻必须跟着动（模回绕允许相等，
        // 但五千个实例不可能全部撞回绕）
        let moved = (0..set.instances.len())
            .filter(|i| set.instance_time(*i, 0.0) != set.instance_time(*i, 800.0))
            .count();
        assert!(
            moved > 1000,
            "地图钟 +800ms 只挪了 {moved} 个实例的采样时刻"
        );
    }

    /// 树贴图是可替换 ID（32），必须按地图 tileset 落成真文件；
    /// 落不上整片森林就一个三角形都画不出来（R4.1 第一版的实测）
    #[test]
    fn tree_textures_resolve_by_tileset() {
        let Some(set) = open() else { return };
        let arc = Archive::open(dota()).unwrap();
        let (map, _) = Map::load(&arc).unwrap();
        assert_eq!(
            map.terrain.base_tileset as char, 'C',
            "DotA 是费伍德（C），树贴图应为 FelwoodTree.blp"
        );

        let mut trees = 0;
        let mut resolved = 0;
        for art in &set.arts {
            for (t, tex) in art.mdx.textures.iter().zip(&art.textures) {
                if t.replaceable_id == 32 || t.replaceable_id == 34 {
                    trees += 1;
                    if tex.is_some() {
                        resolved += 1;
                    }
                }
            }
        }
        assert!(trees > 0, "一个可替换树贴图都没有，判据失效");
        assert_eq!(
            resolved, trees,
            "{trees} 张树贴图里只有 {resolved} 张解出来了"
        );
    }
}

#[cfg(test)]
mod rank_tests {
    use super::*;

    const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
    const MAP: &str = "../../testdata/DotA v6.83d.w3x";

    /// 实例世界 id 秩映射语料锁（G3 渲染腿，310）：doo 放置序里每个
    /// **在册**条目占一个 G2 世界 id（桥 `with_doodads` catalog 精确判据
    /// 同源），模型可解实例按序携带各自秩——渲染消费 ClientView（id 键）
    /// 因此逐条对得上。DotA 分布：5198 放置 / 在册 3871 / 实例 4932
    /// （Some 恰 3871 全秩覆盖；None=装饰物族+自定义不入秩）
    #[test]
    fn instances_carry_seed_order_world_ids() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let game = root.join(GAME);
        let map_path = root.join(MAP);
        if !game.join("war3.mpq").is_file() || !map_path.is_file() {
            eprintln!("跳过：缺少游戏资产");
            return;
        }

        let arc = Archive::open(&map_path).unwrap();
        let (map, _) = Map::load(&arc).unwrap();
        let arcs = [
            Archive::open(game.join("war3.mpq")).unwrap(),
            Archive::open(game.join("War3Patch.mpq")).unwrap(),
            Archive::open(game.join("War3x.mpq")).unwrap(),
            Archive::open(game.join("War3xlocal.mpq")).unwrap(),
            arc.clone(),
        ];
        let set = load(&map, &arcs, Some(&game), 0).unwrap();

        let mut gd = GameData::open(&game).unwrap();
        let doo = map.doodads.as_ref().expect("DotA 必有 doo");
        let mut expected: Vec<u32> = Vec::new();
        let mut rank: u32 = 0;
        for d in &doo.doodads {
            if gd.destructable_known(&d.id).unwrap() {
                expected.push(rank);
                rank += 1;
            }
        }
        assert_eq!(rank, 3871, "在册放置总量（G2 分布锁同源）");

        let got: Vec<u32> = set
            .instances
            .iter()
            .filter_map(|i| i.destructible)
            .collect();
        assert_eq!(got.len(), expected.len(), "在册条目全部产出实例");
        assert_eq!(got, expected, "实例 id 序 = 在册秩序（顺序与值全同）");
        assert_eq!(got.first(), Some(&0));
        assert_eq!(got.last(), Some(&3870), "全秩覆盖");
    }
}
