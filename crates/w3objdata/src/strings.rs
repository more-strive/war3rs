//! 对象名字段：`Units\*UnitStrings.txt`（INI 风格 `[对象id] 键=值`）。
//!
//! 名字不在任何 SLK 底表里——`UnitData.slk` 没有 name 列，元数据也没有
//! 指向名字的字段；真值散在按种族拆分的字符串段里（本机 1.26 实证：
//! `Units\HumanUnitStrings.txt` `[Hamg] Name=大魔法师`、`Propernames=特恩,…`）。
//! 与 [`crate::profile`] 同一套 INI 语法，只差文件集合，故解析直接复用。
//!
//! **保护图的隐藏段**（183 刀实证）：DotA 6.83d 的 listfile 被裁剪到 14 条，
//! `mpq list` 里看不见字符串段，但按名直读（哈希索引）命中
//! `Units\HumanUnitStrings.txt` 99 993 B / `Units\NeutralUnitStrings.txt`
//! 40 210 B——**listfile 空不等于包内无文件**，探测一律按名读、别信清单。
//! 图内段是整表替换（w3x2lni 优化器行为），英雄名因此是英文名册
//! （`[Hblm] Name="Keeper of the Light"`、`Propernames=Ezalor,…`）。
//!
//! 值形态两派：原版段不加引号（`Name=大魔法师`），优化图段加引号
//! （`Name="Keeper of the Light"`）——[`crate::profile::parse`] 已两侧去引号。
//! 语言随安装（本机 zhCN），所以**断言不得绑具体文案**，只断言非空 + 语料锁。

use std::collections::BTreeMap;

use crate::profile::{self, FuncTables};

/// 参与合并的字符串段（按种族 + 战役 + 物品）。
///
/// 物品段同表合并不是偷懒：`GetObjectName` 的入参可以是物品 4CC（DotA
/// 681 处调用的实参含 `'n09T'` 类中立单位与物品码混排），两表段名不冲突。
/// 技能/可破坏物/装饰物段（`*AbilityStrings.txt` 等）留给各自的消费刀。
const STRINGS_FILES: &[&str] = &[
    r"Units\HumanUnitStrings.txt",
    r"Units\OrcUnitStrings.txt",
    r"Units\UndeadUnitStrings.txt",
    r"Units\NightElfUnitStrings.txt",
    r"Units\NeutralUnitStrings.txt",
    r"Units\CampaignUnitStrings.txt",
    r"Units\ItemStrings.txt",
];

/// 名字表：段名（小写对象 id）→ 键 → 值
#[derive(Debug, Clone, Default)]
pub struct UnitStrings(FuncTables);

/// 4CC → `Name=`（`UnitCatalog::names` 的类型）
pub type NameTable = BTreeMap<[u8; 4], String>;

/// 4CC → `Propernames=` 名册（`UnitCatalog::proper_names` 的类型）
pub type ProperNameTable = BTreeMap<[u8; 4], Vec<String>>;

impl UnitStrings {
    /// 段数（诊断/清点）
    pub fn sections(&self) -> usize {
        self.0.len()
    }

    /// `Name=`（空串与编辑器占位符 `-`/`_` 归一为 None——引擎在 UI 上同样
    /// 不显示，语义等于"没有名字"）
    pub fn name(&self, id: [u8; 4]) -> Option<&str> {
        self.0
            .get(&String::from_utf8_lossy(&id), "Name")
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != "-" && *s != "_")
    }

    /// `Propernames=`（逗号分隔的英雄名册，原版按创建序轮取）。
    /// 空表/缺键 → 空 Vec
    pub fn proper_names(&self, id: [u8; 4]) -> Vec<String> {
        self.0
            .get(&String::from_utf8_lossy(&id), "Propernames")
            .map(|s| {
                s.split(',')
                    .map(str::trim)
                    .filter(|t| !t.is_empty() && *t != "-" && *t != "_")
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// 名字与名册两表一次取全（catalog 构建用；只遍历一次解析结果）
    pub(crate) fn names_of(
        &self,
        ids: impl IntoIterator<Item = [u8; 4]>,
    ) -> (NameTable, ProperNameTable) {
        let mut names = BTreeMap::new();
        let mut proper = BTreeMap::new();
        for id in ids {
            if let Some(n) = self.name(id) {
                names.insert(id, n.to_string());
            }
            let p = self.proper_names(id);
            if !p.is_empty() {
                proper.insert(id, p);
            }
        }
        (names, proper)
    }
}

/// 逐文件装载并合并；缺席文件跳过（精简安装/无该种族）
pub(crate) fn load(mut read: impl FnMut(&str) -> Option<Vec<u8>>) -> UnitStrings {
    let mut all = FuncTables::default();
    for path in STRINGS_FILES {
        if let Some(bytes) = read(path) {
            all.merge(profile::parse(&String::from_utf8_lossy(&bytes)));
        }
    }
    UnitStrings(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 解析口径：段名大小写不敏感、值两侧引号都吃、占位符归一
    #[test]
    fn parses_name_and_proper_names() {
        let text = concat!(
            "// 名字段\n",
            "[Hamg]\n",
            "Name=大魔法师\n",
            "Propernames=特恩,尼拉斯\n",
            "\n",
            "[Hblm]\n",
            "Name=\"Keeper of the Light\"\n",
            "Propernames=Ezalor,Ezalor,Gandalf\n",
            "[h000]\n",
            "Name=-\n",
        );
        let t = UnitStrings(profile::parse(text));
        assert_eq!(t.name(*b"Hamg"), Some("大魔法师"));
        assert_eq!(
            t.name(*b"Hblm"),
            Some("Keeper of the Light"),
            "优化图的引号值同样解出"
        );
        assert_eq!(t.name(*b"h000"), None, "占位符 - 视为无名");
        assert_eq!(t.name(*b"nope"), None);
        assert_eq!(
            t.proper_names(*b"Hblm"),
            vec!["Ezalor".to_string(), "Ezalor".into(), "Gandalf".into()],
            "名册按逗号切、保序保重"
        );
        assert!(t.proper_names(*b"Hamg").len() == 2);
        assert!(t.proper_names(*b"h000").is_empty());
        assert_eq!(t.sections(), 3);
    }

    /// 文件级合并：后读文件覆盖同名段同键（与 Profile 段同规）
    #[test]
    fn later_file_overrides_same_key() {
        let files: Vec<(&'static str, &'static str)> = vec![
            (r"Units\HumanUnitStrings.txt", "[hfoo]\nName=Footman\n"),
            (r"Units\NeutralUnitStrings.txt", "[hfoo]\nName=步兵\n"),
        ];
        let t = load(|p| {
            files
                .iter()
                .find(|(f, _)| *f == p)
                .map(|(_, c)| c.as_bytes().to_vec())
        });
        assert_eq!(t.name(*b"hfoo"), Some("步兵"), "后读段胜");
    }

    /// 缺席全部文件 = 空表（精简安装/合成夹具零成本，不 panic）
    #[test]
    fn missing_files_yield_empty_table() {
        let t = load(|_| None);
        assert_eq!(t.sections(), 0);
        assert_eq!(t.name(*b"hfoo"), None);
    }
}
