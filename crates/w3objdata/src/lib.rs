//! w3objdata —— 对象数据合并：SLK 底表 × w3o 修改表
//!
//! War3 的对象数据是两层结构：**底表**在游戏 MPQ 里（AbilityData.slk、
//! UnitBalance.slk、Doodads.slk…），**地图修改表**（war3map.w3a 等）只记增量。
//! 玩到的数值 = 底表行 + 修改覆盖。本 crate 把两层合成完整对象数据。
//!
//! 字段解析链（以技能冷却为例）：
//! w3a 里的字段 4CC `acdn` → `AbilityMetaData.slk` 行（slk=AbilityData、
//! index=Cool、repeat=4、type=unreal）→ `AbilityData.slk` 行键=对象代码（AHbz）、
//! 列名 = index+等级（分级字段）或 index 本身（无级字段）。
//!
//! 归档级联按游戏加载序，**后开者覆盖**：war3 → war3x → War3Patch → War3xLocal
//! （1.26 补丁把 AbilityData 从 537KB 换成 828KB，必须取补丁版）。
//!
//! v0 范围：SLK 可解析的字段全部合并；Profile 类字段经 `*UnitFunc.txt` 段
//! 解析（见 [`profile`]）；元数据指向 Misc 等 TXT 的字段记账不合并（待后续）。
//! 物品复用单位元数据（游戏里没有 ItemMetaData，社区常识）。

use std::collections::BTreeMap;
use std::path::Path;
use w3formats::slk::{Cell, Slk};
use w3formats::w3o::{FieldValue, ObjKind, ObjectTable};
use w3mpq::Archive;

mod abilities;
mod items;
mod misc;
mod profile;
/// 技能文本字段（轨道⑩ 长尾：tooltip/名称/热键的字符串段侧表）
pub use ability_strings::AbilityStrings;
pub mod ability_strings;
pub use item_strings::ItemStrings;
mod item_strings;
/// 物品商店 dummy↔物品映射（轨道⑩ S3：脚本字面量表解析）
pub use shop_map::parse_shop_item_map;
mod shop_map;
/// 破坏物类型目录（轨道⑪ G1：DestructableData 直读——树族判据/HP/模型）
pub use destructibles::{DestructibleCatalog, DestructibleEntry, DestructibleModsReport};
mod destructibles;
mod strings;
mod units;
pub use abilities::{
    AbilityCatalog, AbilityData, HeroAttributeBonus, HeroStatLadder, ItemAttributeBonus,
    ItemStatBonus, MorphUnits, Targets, MAX_ABILITY_LEVELS, TARGET_AIR, TARGET_ALLY,
    TARGET_ANCIENT, TARGET_BRIDGE, TARGET_DEAD, TARGET_DEBRIS, TARGET_ENEMY, TARGET_FRIEND,
    TARGET_GROUND, TARGET_HERO, TARGET_INVU, TARGET_ITEM, TARGET_MECHANICAL, TARGET_NEUTRAL,
    TARGET_NONANCIENT, TARGET_NONHERO, TARGET_NONSAPPER, TARGET_NOTSELF, TARGET_ORGANIC,
    TARGET_PLAYER, TARGET_SELF, TARGET_STRUCTURE, TARGET_TREE, TARGET_VULN, TARGET_WALL,
    TARGET_WARD,
};
pub use items::{ItemCatalog, ItemClass, ItemData};
pub use misc::MiscData;
pub use strings::UnitStrings;
pub use units::{
    id_lookup, ArmorKind, Attack2Profile, AttackKind, PrimaryAttr, RegenType, SellLists,
    UnitCatalog, UnitData, UnitShadow, CLASS_ANCIENT, CLASS_GIANT, CLASS_MECHANICAL, CLASS_PEON,
    CLASS_SAPPER, CLASS_SUMMONED, CLASS_TAUREN, CLASS_TOWNHALL, CLASS_UNDEAD,
};

/// 游戏数据装载错误
#[derive(Debug, thiserror::Error)]
pub enum ObjDataError {
    #[error("I/O：{0}")]
    Io(#[from] std::io::Error),
    #[error("MPQ：{0}")]
    Mpq(#[from] w3mpq::MpqError),
    #[error("格式：{0}")]
    Format(#[from] w3formats::FormatError),
    #[error("游戏目录里一个 MPQ 都没有：{0}")]
    NoArchives(String),
    /// 元数据指向的 SLK 不在注册表里（新补丁加表时更新注册表）
    #[error("未知底表：{0}")]
    UnknownSlk(String),
    /// 该类对象的元数据文件归档里没有
    #[error("缺少元数据：{0}")]
    MissingMeta(String),
    #[error("单位数值需要 Units 修改表，实际为 {0:?}")]
    NotUnits(ObjKind),
    #[error("技能数据需要 Abilities 修改表，实际为 {0:?}")]
    NotAbilities(ObjKind),
    #[error("物品名册需要 Items 修改表，实际为 {0:?}")]
    NotItems(ObjKind),
}

pub type Result<T> = std::result::Result<T, ObjDataError>;

/// 游戏安装里的 MPQ，按加载序（后者覆盖前者）
const LOAD_ORDER: [&str; 4] = ["war3.mpq", "war3x.mpq", "War3Patch.mpq", "War3xLocal.mpq"];

/// SLK 名（元数据 `slk` 列的取值）→ 归档内路径。
/// MPQ 哈希查找大小写不敏感，路径按社区惯用拼写。
const SLK_PATHS: &[(&str, &str)] = &[
    ("AbilityData", r"Units\AbilityData.slk"),
    ("AbilityBuffData", r"Units\AbilityBuffData.slk"),
    ("UnitData", r"Units\UnitData.slk"),
    ("UnitBalance", r"Units\UnitBalance.slk"),
    // 文件名是小写 unit；元数据的 slk 列写 "UnitUI"——两个名都登记
    // （Doodads/DoodadData 同款先例；umdl 首个消费方撞上的）
    ("unitUI", r"Units\unitUI.slk"),
    ("UnitUI", r"Units\unitUI.slk"),
    ("UnitWeapons", r"Units\UnitWeapons.slk"),
    ("UnitAbilities", r"Units\UnitAbilities.slk"),
    ("ItemData", r"Units\ItemData.slk"),
    ("UpgradeData", r"Units\UpgradeData.slk"),
    // 文件叫 Doodads.slk，但元数据 slk 列写 "DoodadData"——两个名都登记
    ("Doodads", r"Doodads\Doodads.slk"),
    ("DoodadData", r"Doodads\Doodads.slk"),
    ("DestructableData", r"Units\DestructableData.slk"),
];

fn slk_path(name: &str) -> Option<&'static str> {
    SLK_PATHS.iter().find(|(n, _)| *n == name).map(|(_, p)| *p)
}

/// 每类对象：元数据文件 + 主底表（判断"对象存在"用）
fn kind_files(kind: ObjKind) -> (&'static str, &'static str) {
    match kind {
        ObjKind::Units => (r"Units\UnitMetaData.slk", "UnitData"),
        // 物品没有专属元数据——复用单位元数据
        ObjKind::Items => (r"Units\UnitMetaData.slk", "ItemData"),
        ObjKind::Abilities => (r"Units\AbilityMetaData.slk", "AbilityData"),
        ObjKind::Buffs => (r"Units\AbilityBuffMetaData.slk", "AbilityBuffData"),
        ObjKind::Doodads => (r"Doodads\DoodadMetaData.slk", "DoodadData"),
        ObjKind::Destructables => (r"Units\DestructableMetaData.slk", "DestructableData"),
        ObjKind::Upgrades => (r"Units\UpgradeMetaData.slk", "UpgradeData"),
    }
}

/// 游戏归档级联 + 解析缓存
pub struct GameData {
    /// 按加载序（后者覆盖前者）
    archives: Vec<Archive>,
    /// 参与级联的归档名（与 archives 同序，诊断用）
    names: Vec<&'static str>,
    slk_cache: BTreeMap<&'static str, Slk>,
    /// 「行键 → 列名 → 格」视图缓存（by_key 全表重建，绝不能放进逐字段路径）
    keyed_cache: BTreeMap<&'static str, BTreeMap<String, BTreeMap<String, Cell>>>,
    meta_cache: BTreeMap<ObjKind, MetaData>,
    /// `Units\*UnitFunc.txt` 段合并表（懒加载一次）
    funcs_cache: Option<profile::FuncTables>,
    base_fill_cache: std::collections::BTreeMap<&'static str, Vec<[u8; 4]>>,
}

impl GameData {
    /// 注册表里的静态名（缓存键用）
    fn static_name(name: &str) -> Option<&'static str> {
        SLK_PATHS.iter().find(|(n, _)| *n == name).map(|(n, _)| *n)
    }

    /// 打开游戏安装目录。后三个归档缺席不算错（精简安装）；一个都没有才报错
    pub fn open(game_dir: &Path) -> Result<Self> {
        let mut archives = Vec::new();
        let mut names = Vec::new();
        for name in LOAD_ORDER {
            let path = game_dir.join(name);
            if path.is_file() {
                archives.push(Archive::open(&path)?);
                names.push(name);
            }
        }
        if archives.is_empty() {
            return Err(ObjDataError::NoArchives(game_dir.display().to_string()));
        }
        Ok(Self {
            archives,
            names,
            slk_cache: BTreeMap::new(),
            keyed_cache: BTreeMap::new(),
            meta_cache: BTreeMap::new(),
            funcs_cache: None,
            base_fill_cache: std::collections::BTreeMap::new(),
        })
    }

    /// 参与级联的归档名（按加载序，诊断用）
    pub fn archive_names(&self) -> &[&'static str] {
        &self.names
    }

    /// 把地图归档作为**最高优先级**数据源压入级联（引擎同构的影子覆盖：
    /// 地图 MPQ 先于游戏 MPQ 命中同名路径）。
    ///
    /// SLK 优化保护图（w3x2lni 类工具产物，DotA 6.83d 实证）不携带
    /// w3u/w3t 修改表，自定义 rawcode 的数值真值以**整表替换**的
    /// `Units\*.slk` 随图分发（图内 UnitData 1923 行 vs 游戏 836——
    /// e00E 等 1694 个自定义行全在其中；替换语义非逐行合并：WE 专用列
    /// 与 607 行战役单位被裁，属优化器行为，缺列缺行如实取默认）。
    /// 元数据 SLK（`*MetaData.slk`）与 Profile（`*UnitFunc.txt`）图内不
    /// 覆盖——合并链不受影响。已知余量：图内 UnitBalance 无 sort2 列，
    /// `unit_catalog` 的 is_hero（sort2∈{uher,vher} 判据）在覆盖后全
    /// false——SLK 优化图的英雄位真判据待定（候选 defType=="hero"/图侧
    /// 清单），记档不伪装。
    ///
    /// 会使全部已建缓存失效；应在首次 `slk()`/`meta()` 之前调用。
    pub fn overlay_map(&mut self, map: Archive) {
        self.archives.push(map); // read() 自尾向头找首个命中 → 尾部最高优先
        self.names.push("(map)");
        self.slk_cache.clear();
        self.keyed_cache.clear();
        self.meta_cache.clear();
        self.funcs_cache = None;
    }

    /// 级联读取（后开归档优先）
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.archives.iter().rev().find_map(|a| a.read(path).ok())
    }

    /// 底表**行级补缺键集**：低优先版本（base）有而高优先版本（图内）
    /// 缺席的行键（原样大小写——SLK 键不做 lowercase）。ngme 系 base
    /// 单位经此进入 sale 枚举（图内裁剪 UnitData 不列它们）。SLK 面
    /// 数据本体仍是图内整表（行不补——228 刀实证行级语义边界），
    /// 本方法只供**枚举集**扩容
    fn base_fill_keys(&mut self, name: &str) -> Result<Vec<[u8; 4]>> {
        let key =
            Self::static_name(name).ok_or_else(|| ObjDataError::UnknownSlk(name.to_string()))?;
        if !self.base_fill_cache.contains_key(key) {
            let path = slk_path(key).ok_or_else(|| ObjDataError::UnknownSlk(name.to_string()))?;
            let versions = self.read_all(path);
            let mut keys = Vec::new();
            if versions.len() > 1 {
                // 优先序版本：首个 = 图内（可能是整表替换），其余 = 低优先
                let top = Slk::parse(&versions[0])?.by_key();
                for v in &versions[1..] {
                    for k in Slk::parse(v)?.by_key().into_keys() {
                        if !top.contains_key(&k) {
                            if let Ok(id) = k.as_bytes().try_into() {
                                if !keys.contains(&id) {
                                    keys.push(id);
                                }
                            }
                        }
                    }
                }
            }
            self.base_fill_cache.insert(key, keys);
        }
        Ok(self.base_fill_cache.get(key).expect("刚插入").clone())
    }

    /// 级联读取**全部版本**（优先序：后开归档在前——图内覆盖在先）。
    /// Func 表段级补缺（第二百三十八刀）的数据面
    fn read_all(&self, path: &str) -> Vec<Vec<u8>> {
        self.archives
            .iter()
            .rev()
            .filter_map(|a| a.read(path).ok())
            .collect()
    }

    /// 取底表（按 SLK 名，解析后缓存）。未知名走 [`ObjDataError::UnknownSlk`]
    pub fn slk(&mut self, name: &str) -> Result<&Slk> {
        let key =
            Self::static_name(name).ok_or_else(|| ObjDataError::UnknownSlk(name.to_string()))?;
        if !self.slk_cache.contains_key(key) {
            let path = slk_path(name).expect("static_name 已确认存在");
            let bytes = self.read(path).ok_or_else(|| {
                ObjDataError::UnknownSlk(format!("{name}：级联归档里没有 {path}"))
            })?;
            self.slk_cache.insert(key, Slk::parse(&bytes)?);
        }
        Ok(self.slk_cache.get(&key).expect("刚插入"))
    }

    /// 底表的「行键 → 行」视图（缓存；逐字段查值走这里）
    fn keyed(&mut self, name: &str) -> Result<&BTreeMap<String, BTreeMap<String, Cell>>> {
        let key =
            Self::static_name(name).ok_or_else(|| ObjDataError::UnknownSlk(name.to_string()))?;
        if !self.keyed_cache.contains_key(key) {
            let table = self.slk(key)?.by_key();
            self.keyed_cache.insert(key, table);
        }
        Ok(self.keyed_cache.get(key).expect("刚插入"))
    }

    /// 底表行查找：**精确键优先，回退大小写不敏感**（305 刀——底表行键
    /// 有首字母大写怪癖族：`Hpal`/`Hamg`/`Emoo`/`Edem`~`Etyr` 等英雄行
    /// 三表同款；引擎查行不分大小写〔圣骑士游戏内有完整 UI/数值〕，而
    /// 跨来源查行——wire rawcode、w3u 父本、spawn 定义——通常小写，精确
    /// 匹配对怪癖族全表失效）。同表若真有仅 case 差双行，精确命中优先
    /// （语料锁锁「无碰撞组」；真出现碰撞时精确语义不回退）。
    ///
    /// 只服务跨源查行（resolve_base 单咽喉）；表自身键枚举（unit_catalog
    /// id 收集、base_fill_keys）保持原文自洽不动。
    fn keyed_row(&mut self, name: &str, key: &str) -> Result<Option<&BTreeMap<String, Cell>>> {
        let keyed = self.keyed(name)?;
        if let Some(row) = keyed.get(key) {
            return Ok(Some(row));
        }
        let wanted = key.as_bytes();
        Ok(keyed
            .iter()
            .find(|(k, _)| {
                let b = k.as_bytes();
                b.len() == wanted.len()
                    && b.iter().zip(wanted).all(|(a, b)| a.eq_ignore_ascii_case(b))
            })
            .map(|(_, row)| row))
    }

    /// 技能文本表（轨道⑩ 长尾）：`Units\*AbilityStrings.txt` 族级联装载
    /// ——名称/工具提示/热键的字符串段侧表（ability_strings 模块注）。
    /// 级联语义同 names 层（read = 取最新归档，图内覆盖基表）；缺席文件
    /// 跳过（精简安装零成本），无错误面
    pub fn ability_strings(&mut self) -> AbilityStrings {
        ability_strings::load(|p| self.read(p))
    }

    /// 物品文本表（242 余量·物品 tooltip 数据半边）：`Units\ItemStrings.txt`
    /// 级联装载——名称/购买提示/悬停说明/热键（item_strings 模块注；
    /// 物品无逐级表，值内逗号是文案；级联整文件替换——图内 1025 段
    /// 完全替换基表）。缺席文件跳过，无错误面
    pub fn item_strings(&mut self) -> ItemStrings {
        item_strings::load(|p| self.read(p))
    }

    /// 底表行数（诊断/CLI）
    pub fn slk_row_count(&mut self, name: &str) -> Result<usize> {
        Ok(self.keyed(name)?.len())
    }

    /// 底表里是否存在该行键
    fn row_exists(&mut self, name: &str, key: &str) -> Result<bool> {
        Ok(self.keyed(name)?.contains_key(key))
    }

    /// 取某类对象的字段元数据（缓存）
    pub fn meta(&mut self, kind: ObjKind) -> Result<&MetaData> {
        if !self.meta_cache.contains_key(&kind) {
            let (meta_path, _) = kind_files(kind);
            let bytes = self
                .read(meta_path)
                .ok_or_else(|| ObjDataError::MissingMeta(meta_path.to_string()))?;
            let slk = Slk::parse(&bytes)?;
            let meta = MetaData::from_slk(&slk);
            self.meta_cache.insert(kind, meta);
        }
        Ok(self.meta_cache.get(&kind).expect("刚插入"))
    }

    /// Profile 段合并表（`slk="Profile"` 字段的底表；懒加载一次）
    fn unit_funcs(&mut self) -> Result<&profile::FuncTables> {
        if self.funcs_cache.is_none() {
            self.funcs_cache = Some(profile::load(|p| self.read_all(p)));
        }
        Ok(self.funcs_cache.as_ref().expect("刚插入"))
    }
}

/// 一条字段元数据（元数据 SLK 一行的投影）。
/// 行键（ID 列）= 字段 4CC；`field` 列 = 底表列名（如 Cool）；
/// `index` 列只对 Profile 类字段有意义（v0 不用）。
#[derive(Debug, Clone)]
pub struct MetaRow {
    pub slk: String,
    /// 底表列名（分级字段为前缀：Cool → Cool1..Cool4）
    pub field: String,
    /// 分级数（0 = 无级）
    pub repeat: u32,
    pub ty: String,
}

/// 字段 4CC → 元数据行
#[derive(Debug, Clone, Default)]
pub struct MetaData {
    pub rows: BTreeMap<[u8; 4], MetaRow>,
}

impl MetaData {
    fn from_slk(slk: &Slk) -> Self {
        let mut rows = BTreeMap::new();
        for (key, row) in slk.by_key() {
            let (Some(Cell::Str(field)), Some(Cell::Str(slk_name)), Some(Cell::Str(ty))) =
                (row.get("field"), row.get("slk"), row.get("type"))
            else {
                continue;
            };
            let repeat = row
                .get("repeat")
                .and_then(Cell::as_f64)
                .map(|v| v.max(0.0) as u32)
                .unwrap_or(0);
            let mut fcc = [0u8; 4];
            let fb = key.as_bytes();
            let n = fb.len().min(4);
            fcc[..n].copy_from_slice(&fb[..n]);
            rows.insert(
                fcc,
                MetaRow {
                    slk: slk_name.clone(),
                    field: field.clone(),
                    repeat,
                    ty: ty.clone(),
                },
            );
        }
        Self { rows }
    }
}

/// 基值来源
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseSource {
    /// SLK 底表（base = 解析到的值；None = 行/列缺失）
    Slk,
    /// Profile 段（`*UnitFunc.txt`；base = 解析到的值，None = 段/键缺失）
    Profile,
    /// 元数据指向未接线的 TXT（Misc 等，只记账不合并）
    NonSlk,
    /// 元数据里找不到该字段 4CC
    UnknownField,
}

/// 一条合并后的字段
#[derive(Debug, Clone)]
pub struct MergedField {
    pub field: [u8; 4],
    /// w3a/w3q=等级、w3d=变体；其余 0
    pub level: i32,
    pub value: FieldValue,
    /// SLK 底表基值（未解析到 = None）
    pub base: Option<FieldValue>,
    pub base_source: BaseSource,
}

/// 一个合并后的对象
#[derive(Debug, Clone)]
pub struct MergedObject {
    /// 对象 id（自定义对象 = new id）
    pub id: [u8; 4],
    /// 底表查询键（自定义对象 = 父本）
    pub parent: [u8; 4],
    pub is_custom: bool,
    /// 主底表里能找到 parent 行
    pub base_exists: bool,
    pub fields: Vec<MergedField>,
}

#[derive(Debug, Default)]
pub struct MergeReport {
    pub objects: Vec<MergedObject>,
    /// 底表找不到行（自定义对象查父本）
    pub orphans: Vec<[u8; 4]>,
    /// 元数据解析不到的字段（对象 id × 字段 4CC）
    pub unknown_fields: Vec<([u8; 4], [u8; 4])>,
    /// 基值解析到 SLK 的字段数（base 是否有值不计，以来源计）
    pub slk_fields: usize,
    /// Profile 段（*UnitFunc.txt）字段数
    pub profile_fields: usize,
    /// 未接线 TXT（Misc 等）字段数（只记账不合并）
    pub non_slk_fields: usize,
}

impl MergeReport {
    pub fn total_fields(&self) -> usize {
        self.slk_fields + self.profile_fields + self.non_slk_fields + self.unknown_fields.len()
    }

    pub fn find(&self, id: [u8; 4]) -> Option<&MergedObject> {
        self.objects.iter().find(|o| o.id == id)
    }
}

/// 合并一张 w3o 修改表：地图增量 × 游戏底表
pub fn merge_table(game: &mut GameData, table: &ObjectTable) -> Result<MergeReport> {
    let (_, primary) = kind_files(table.kind);
    // 元数据整表克隆（体量小，几十 KB），把 game 的可变借用留给逐字段解析
    let meta = game.meta(table.kind)?.clone();

    let mut report = MergeReport::default();
    for (is_custom, section) in [(false, &table.original), (true, &table.custom)] {
        for obj in section {
            // 标准段：new 恒为 0（社区规格：原版对象不使用 new id），对象 id = original；
            // 自定义段：id = new、底表查询走父本 original
            let id = if is_custom { obj.new } else { obj.original };
            let parent = obj.original;
            let base_exists =
                game.row_exists(primary, String::from_utf8_lossy(&parent).as_ref())?;
            if !base_exists {
                report.orphans.push(id);
            }
            let mut fields = Vec::with_capacity(obj.fields.len());
            for f in &obj.fields {
                let Some(m) = meta.rows.get(&f.field).cloned() else {
                    report.unknown_fields.push((id, f.field));
                    fields.push(MergedField {
                        field: f.field,
                        level: f.level,
                        value: f.value.clone(),
                        base: None,
                        base_source: BaseSource::UnknownField,
                    });
                    continue;
                };
                let (source, base) = resolve_base(game, &m, parent, f.level)?;
                match source {
                    BaseSource::Slk => report.slk_fields += 1,
                    BaseSource::Profile => report.profile_fields += 1,
                    BaseSource::NonSlk => report.non_slk_fields += 1,
                    BaseSource::UnknownField => unreachable!("resolve_base 不产此项"),
                }
                fields.push(MergedField {
                    field: f.field,
                    level: f.level,
                    value: f.value.clone(),
                    base,
                    base_source: source,
                });
            }
            report.objects.push(MergedObject {
                id,
                parent,
                is_custom,
                base_exists,
                fields,
            });
        }
    }
    Ok(report)
}

/// 底表基值：元数据行 → 底表行（parent 键）→ 列（index[+等级]）→ 按 type 转值。
/// `slk="Profile"` 的字段走 [`profile`] 段表：段名 = 对象 id、键 = 元数据
/// `field` 列原文（实证无 1/2 后缀，index 列不参与拼键）
fn resolve_base(
    game: &mut GameData,
    m: &MetaRow,
    parent: [u8; 4],
    level: i32,
) -> Result<(BaseSource, Option<FieldValue>)> {
    if slk_path(&m.slk).is_none() {
        if m.slk == "Profile" {
            let section = String::from_utf8_lossy(&parent).to_ascii_lowercase();
            let raw = game
                .unit_funcs()?
                .get(&section, &m.field)
                .map(str::to_string);
            let value = raw.and_then(|s| match m.ty.as_str() {
                "int" => s.trim().parse::<i32>().ok().map(FieldValue::Int),
                "real" | "unreal" => s.trim().parse::<f32>().ok().map(FieldValue::Unreal),
                _ => Some(FieldValue::Str(s)),
            });
            return Ok((BaseSource::Profile, value));
        }
        return Ok((BaseSource::NonSlk, None)); // Misc 等未接线 TXT
    }
    let column = if m.repeat >= 1 {
        format!("{}{}", m.field, level.max(1))
    } else {
        m.field.clone()
    };
    let key = String::from_utf8_lossy(&parent).to_string();
    let Some(row) = game.keyed_row(&m.slk, &key)? else {
        return Ok((BaseSource::Slk, None));
    };
    let Some(cell) = row.get(&column) else {
        return Ok((BaseSource::Slk, None));
    };
    let value = match m.ty.as_str() {
        "int" => cell.as_f64().map(|v| FieldValue::Int(v as i32)),
        "real" | "unreal" => cell.as_f64().map(|v| FieldValue::Unreal(v as f32)),
        _ => Some(FieldValue::Str(cell.as_str().to_string())),
    };
    Ok((BaseSource::Slk, value))
}

/// 四字符 id 显示（非可打印字节显示为 ?）
pub fn id4(id: [u8; 4]) -> String {
    id.iter()
        .map(|&b| {
            if b.is_ascii_graphic() || b == b' ' {
                b as char
            } else {
                '?'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meta_row_projection() {
        // 布局按真实元数据：行键（X1）= 字段 4CC，field 列 = 底表列名
        let slk = Slk::parse(
            concat!(
                "ID;PWXL;N;E\n",
                "B;X6;Y3\n",
                "C;X1;Y1;K\"ID\"\nC;X2;K\"field\"\nC;X3;K\"slk\"\nC;X4;K\"index\"\nC;X5;K\"repeat\"\nC;X6;K\"type\"\n",
                "C;X1;Y2;K\"acdn\"\nC;X2;K\"Cool\"\nC;X3;K\"AbilityData\"\nC;X4;K-1\nC;X5;K4\nC;X6;K\"unreal\"\n",
                "C;X1;Y3;K\"fnam\"\nC;X2;K\"EditorName\"\nC;X3;K\"Profile\"\nC;X4;K0\nC;X6;K\"string\"\n"
            )
            .as_bytes(),
        )
        .unwrap();
        let m = MetaData::from_slk(&slk);
        let acdn = &m.rows[b"acdn"];
        assert_eq!(
            (acdn.repeat, acdn.ty.as_str(), acdn.field.as_str()),
            (4, "unreal", "Cool")
        );
        let fnam = &m.rows[b"fnam"];
        assert_eq!(fnam.repeat, 0, "无 repeat 格 → 0");
        assert_eq!(fnam.slk.as_str(), "Profile");
        assert_eq!(m.rows.len(), 2);
    }

    #[test]
    fn report_bookkeeping() {
        let r = MergeReport {
            slk_fields: 3,
            non_slk_fields: 2,
            unknown_fields: vec![([1, 2, 3, 4], [5, 6, 7, 8]), ([9, 1, 1, 1], [9, 2, 2, 2])],
            ..Default::default()
        };
        assert_eq!(r.total_fields(), 7);
    }

    #[test]
    fn id4_display() {
        assert_eq!(id4(*b"AHbz"), "AHbz");
        assert_eq!(id4([0x41, 0xE4, 0x00, 0x42]), "A??B");
    }
}
