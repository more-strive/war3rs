//! 引擎按单位 `type_id` 缓存的 Unit Profile 节点（`0x6f327020` 取节点 / Init
//! `0x6f338a20` 逐列装载）与其读面（E-0308 增补二 事实五／契约 H12）。
//!
//! 证据锚（`docs/evidence/e0308.md`）：
//! - **节点缓存体** `0x6f327020(ecx=typeId)`：`0x6f17a710(&typeId)` 哈希 → 查容器
//!   `[0x6fbe6138]`/`[0x6fbe6130]`，命中条件 `[node+4]==hash && [node+0x18]==typeId`；
//!   未命中新建节点后 `push typeId; call [node->vt[0]]` 执行 Init。**该体从不读
//!   `edx`**——调用方在 `edx` 放的 `"GetProperName"`（`0x6f98b0c4`）是死实参，
//!   节点语义与列名无关（真字节 `H7-EDX-DEAD`）。
//! - **Init 体** `0x6f338a20`：经统一字段访问器逐列装载，实测 41 个列名
//!   （`Dependencyor`/`Builds`/…/`Propernames`/`ScoreScreenIcon`/…，
//!   字符串列表列经 `0x6f326520`，落在节点 `+0xf0` 段三元组 `{cap, count(+0xf4),
//!   data(+0xf8)}`）。
//! - **源档链路**：`Units\UnitMetaData.slk` 声明 `C;X2;K"Propernames"` 形式的
//!   **字段名**，`ID` 列映射到 `Units\UnitData.slk` 的短列名；`UnitData.slk`
//!   （`War3Patch.mpq` 309954 B）表头 `unitID;sort;comment(s);…` **不含**长名。
//!   故本模块以「field 名 → 值」承载，行→字段的短 ID 映射由调用方显式给出。
//! - **`xpFactor` 取值对**：`0x6f327450(ecx=typeId) → [node+0x2f8]`＝`xpFactorCount`；
//!   `0x6f327400(ecx=out; edx=typeId; [idx]) → [node+0x2fc][min(idx, count-1)]`
//!   （`cmovb` 越界夹到 `count-1`），节点空/`count==0` → `[0x6fbb81d4]`(0.0f)。
//!
//! 边界（未闭不猜）：
//! - 名数取用体 `0x6f6743e0` 与 `+0xf0` 段最后一段写入未逐指令对齐（`U-H7`）；
//! - `xpFactor` 两列的**列名串文本**未取（`0x6f98adf8`/`0x6f98ae08` 内容未转录），
//!   故以显式 `set_xp_factor` 装载而非按名寻址；
//! - 41 个列名之外的列与各列类型判定（列表/标量/枚举）未逐列证，装载由调用方声明。

use std::collections::BTreeMap;

use crate::slk::SlkDoc;

/// `UnitMetaData.slk` 的字段值（按 `field` 名寻址后的产品承载）。
#[derive(Debug, Clone, PartialEq)]
pub enum ProfileField {
    /// 标量串列（`0x6f3264e0` 族）。
    Text(String),
    /// 字符串列表列（`0x6f326520`；`Propernames`/`Builds`/`Trains` 等）。
    List(Vec<String>),
    /// 整数列（`0x6f3264e0`）。
    Int(i32),
    /// 浮点列（`0x6f327190`）。
    Real(f32),
}

impl ProfileField {
    /// 文本投影（`List` 以 `,` 连接；数值列取十进制文本）。
    pub fn as_text(&self) -> String {
        match self {
            ProfileField::Text(s) => s.clone(),
            ProfileField::List(v) => v.join(","),
            ProfileField::Int(i) => i.to_string(),
            ProfileField::Real(f) => f.to_string(),
        }
    }

    /// 列表投影（`Text` 单元素；数值列空）。
    pub fn as_list(&self) -> Vec<String> {
        match self {
            ProfileField::List(v) => v.clone(),
            ProfileField::Text(s) if !s.is_empty() => vec![s.clone()],
            _ => Vec::new(),
        }
    }
}

/// 单个 `type_id` 的 Profile 行（＝引擎节点 `[0x6fbe6114]` 容器内一项）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct UnitProfile {
    /// 节点 `+0x18`：单位/物品 `type_id`。
    pub type_id: u32,
    /// `field` 名 → 值（列名寻址；未知列不建键）。
    pub fields: BTreeMap<String, ProfileField>,
    /// `+0x2f8`：`xpFactorCount`（`0x6f327450`）。
    pub xp_factor_count: u32,
    /// `+0x2fc`：`xpFactor` 层表（`0x6f327400`；`cmovb` 夹到 `count-1`）。
    pub xp_factor: Vec<f32>,
}

/// `Propernames` 列名（`0x6f989048`；字符串列表列，节点 `+0xf0` 段）。
pub const FIELD_PROPER_NAMES: &str = "Propernames";

impl UnitProfile {
    pub fn new(type_id: u32) -> Self {
        UnitProfile {
            type_id,
            ..UnitProfile::default()
        }
    }

    /// 写一列（同键覆盖——Init 逐列装载的末写胜）。
    pub fn set(&mut self, field: &str, value: ProfileField) -> &mut Self {
        self.fields.insert(field.to_string(), value);
        self
    }

    /// 列表列装载（`0x6f326520` 族；空列表仍建键——`count==0` 与缺列在引擎
    /// 是同一节点段的两种状态，读侧都落到 `"Default string"`）。
    pub fn set_list(&mut self, field: &str, items: Vec<String>) -> &mut Self {
        self.set(field, ProfileField::List(items))
    }

    /// `xpFactor` 两列装载（`+0x2f8/+0x2fc`）。
    pub fn set_xp_factor(&mut self, values: Vec<f32>) -> &mut Self {
        self.xp_factor_count = values.len() as u32;
        self.xp_factor = values;
        self
    }

    pub fn field(&self, field: &str) -> Option<&ProfileField> {
        self.fields.get(field)
    }

    pub fn text(&self, field: &str) -> Option<&str> {
        match self.fields.get(field)? {
            ProfileField::Text(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn int(&self, field: &str) -> Option<i32> {
        match self.fields.get(field)? {
            ProfileField::Int(i) => Some(*i),
            ProfileField::Real(f) => Some(*f as i32),
            ProfileField::Text(s) => s.trim().parse::<i32>().ok(),
            _ => None,
        }
    }

    /// `Propernames` 名表（缺列/空列 → 空切片；读侧回退 `"Default string"`）。
    pub fn proper_names(&self) -> &[String] {
        match self.fields.get(FIELD_PROPER_NAMES) {
            Some(ProfileField::List(v)) => v,
            _ => &[],
        }
    }

    /// `xpFactorCount@0x6f327450`：`[node+0x2f8]`。
    pub fn xp_factor_count(&self) -> u32 {
        self.xp_factor_count
    }

    /// `xpFactor@0x6f327400`：`[node+0x2fc][min(idx, count-1)]`；`count==0` → 0.0f。
    ///
    /// `cmovb` 语义＝无符号取小：`idx` 为负（有符号）按无符号比较会落到
    /// `count-1`——本实现按 `idx` 负值同样夹到 `count-1`（与 `cmovb` 位级一致）。
    pub fn xp_factor(&self, idx: i32) -> f32 {
        let count = self.xp_factor_count as usize;
        if count == 0 || self.xp_factor.is_empty() {
            return 0.0;
        }
        let last = count - 1;
        let i = if idx < 0 {
            last
        } else {
            (idx as usize).min(last)
        };
        self.xp_factor.get(i).copied().unwrap_or(0.0)
    }
}

/// 按 `type_id` 的 Profile 节点缓存（引擎容器 `0x6fbe6114`）＋称谓分配计数表
/// （分配器 `mgr+0x258` 哈希记录里的 `u16[n]` 计数数组）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ProfileCache {
    pub rows: BTreeMap<u32, UnitProfile>,
    /// 每 `type_id` 的称谓使用计数（`HeroProperName_Allocator@0x6f26c800` 事实四第 2 条）。
    pub name_counts: BTreeMap<u32, Vec<u16>>,
}

impl ProfileCache {
    pub fn new() -> Self {
        Self::default()
    }

    /// 装载/替换一行（Init 体产物）。同时按名表长度重建计数数组（`0x6f0f1b80`
    /// 建 `n` 项 `u16` 清零——同类型复用同节点，计数随装载重置）。
    pub fn install(&mut self, profile: UnitProfile) {
        let n = profile.proper_names().len();
        self.name_counts.insert(profile.type_id, vec![0; n]);
        self.rows.insert(profile.type_id, profile);
    }

    pub fn get(&self, type_id: u32) -> Option<&UnitProfile> {
        self.rows.get(&type_id)
    }

    /// 名表（未装载/无名 → 空切片）。
    pub fn proper_names(&self, type_id: u32) -> &[String] {
        match self.rows.get(&type_id) {
            Some(p) => p.proper_names(),
            None => &[],
        }
    }

    /// 计数表（未装载 → `None`；分配器首次使用前须装载行）。
    pub fn name_counts_mut(&mut self, type_id: u32) -> Option<&mut Vec<u16>> {
        self.name_counts.get_mut(&type_id)
    }

    pub fn xp_factor_count(&self, type_id: u32) -> u32 {
        self.rows
            .get(&type_id)
            .map(UnitProfile::xp_factor_count)
            .unwrap_or(0)
    }

    pub fn xp_factor(&self, type_id: u32, idx: i32) -> f32 {
        match self.rows.get(&type_id) {
            Some(p) => p.xp_factor(idx),
            None => 0.0,
        }
    }
}

/// 从 `Units\UnitData.slk` 单行按显式字段→列名映射装载（`UnitMetaData.slk`
/// 的 field→短 ID 由调用方给出；`list_fields` 声明哪些字段是字符串列表列）。
///
/// 未写的格不建键（引擎 Init 对缺列不写段）。`Propernames` 在真实
/// `UnitData.slk` 中以短列名出现，故必须由调用方把短列名喂进 `field_to_column`。
pub fn profile_from_row(
    doc: &SlkDoc<'_>,
    type_id: u32,
    row_key: &[u8],
    field_to_column: &[(&str, &str)],
    list_fields: &[&str],
) -> Option<UnitProfile> {
    let (max_row, max_col) = doc.extent();
    let row = (1..=max_row).find(|&r| doc.row_key(r) == Some(row_key))?;
    let mut profile = UnitProfile::new(type_id);
    for (field, column) in field_to_column {
        let Some(col) = (0..=max_col).find(|&c| doc.column_name(c) == Some(column.as_bytes()))
        else {
            continue;
        };
        let Some(cell) = doc.cell(col, row) else {
            continue;
        };
        let Ok(text) = std::str::from_utf8(cell.value) else {
            continue;
        };
        if text == "-" || text.is_empty() {
            continue;
        }
        if list_fields.contains(field) {
            let items: Vec<String> = text
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect();
            profile.set_list(field, items);
        } else {
            profile.set(field, ProfileField::Text(text.to_string()));
        }
    }
    Some(profile)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xp_factor_clamps_and_empty_is_zero() {
        let mut p = UnitProfile::new(0x4861_6d67);
        assert_eq!(p.xp_factor(0), 0.0, "空层 → 0.0");
        assert_eq!(p.xp_factor_count(), 0);
        p.set_xp_factor(vec![1.5, 2.5, 3.5]);
        assert_eq!(p.xp_factor_count(), 3);
        assert_eq!(p.xp_factor(0), 1.5);
        assert_eq!(p.xp_factor(2), 3.5);
        assert_eq!(p.xp_factor(3), 3.5, "越界夹到 count-1");
        assert_eq!(p.xp_factor(99), 3.5);
        assert_eq!(p.xp_factor(-1), 3.5, "负值按无符号比较落 count-1");
    }

    #[test]
    fn proper_names_field_and_cache_install() {
        let mut cache = ProfileCache::new();
        assert!(cache.proper_names(0x4861_6d67).is_empty());
        assert_eq!(cache.xp_factor_count(0x4861_6d67), 0);
        assert_eq!(cache.xp_factor(0x4861_6d67, 0), 0.0);

        let mut p = UnitProfile::new(0x4861_6d67);
        p.set_list(FIELD_PROPER_NAMES, vec!["Alice".into(), "Bob".into()]);
        p.set("Name", ProfileField::Text("Archmage".into()));
        p.set_xp_factor(vec![0.8, 0.7]);
        cache.install(p);

        assert_eq!(cache.proper_names(0x4861_6d67), ["Alice", "Bob"]);
        assert_eq!(cache.name_counts_mut(0x4861_6d67), Some(&mut vec![0u16, 0]));
        assert_eq!(cache.xp_factor_count(0x4861_6d67), 2);
        assert_eq!(cache.xp_factor(0x4861_6d67, 1), 0.7);
        assert_eq!(
            cache.get(0x4861_6d67).unwrap().text("Name"),
            Some("Archmage")
        );
    }

    #[test]
    fn profile_from_row_maps_fields_and_lists() {
        // 两行三列：行 1 表头（field 名映射由调用方给出），行 2 数据。
        const SLK: &[u8] = b"ID;PWXL;N;E\r\nB;X2;Y2;D0\r\nC;X1;Y1;K\"unitID\"\r\nC;X2;Y1;K\"upro\"\r\nC;X1;Y2;K\"Hamg\"\r\nC;X2;Y2;K\"Alice, Bob\"\r\nE\r\n";
        let doc = crate::slk::parse_slk(SLK).expect("parse");
        let p = profile_from_row(
            &doc,
            0x4861_6d67,
            b"Hamg",
            &[(FIELD_PROPER_NAMES, "upro")],
            &[FIELD_PROPER_NAMES],
        )
        .expect("row");
        assert_eq!(p.proper_names(), ["Alice", "Bob"]);
        assert!(profile_from_row(&doc, 0, b"zzzz", &[], &[]).is_none());
    }
}
