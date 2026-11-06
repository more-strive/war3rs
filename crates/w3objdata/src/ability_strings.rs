//! 技能文本字段：`Units\*AbilityStrings.txt`（INI 风格 `[技能id] 键=值`）。
//!
//! 技能的显示文本（名称/工具提示/热键）不在 AbilityData.slk——元数据
//! `atp1→Profile/Tip` 只是半边（Profile 段多级键形态不齐），真身是按种族
//! 拆分的字符串段（本机 1.26 实证：`Units\AbilityStrings.txt` 四档级联，
//! War3Patch 中文覆盖基表英文——`[AHbz] Tip=暴风雪(|cffffcc00B|r) - …`）。
//! 与 [`crate::strings`]（单位名字段）同一套 INI 语法，只差文件集合，
//! 解析直接复用 [`crate::profile::parse`]。
//!
//! **值形态**（2026-11-06 探针定案）：
//! - `Name=` 单值（`暴风雪` / 优化图带引号）；
//! - `Tip=` / `Ubertip=` **逗号逐级**（引号包裹、含 `|cffffcc00` 色码、
//!   含 `<码,DataA1>` 占位符——引擎期以 Data 值替换，客户端如实透传，
//!   剥离/替换是显示层决策不是数据层语义）；
//! - `Hotkey=` 单字符。
//! - 逐级取值：`Tip1..TipN` 不存在于段内——是**一个逗号表按级索引**；
//!   越界钳到末条（L5+ 阶梯技能同 Ubertip 尾条语义，假设档）。
//!
//! **图内覆盖**（183 名字层同款）：DotA 6.83d 图内隐藏段整表替换——
//! `[AHbz] Name="Nether Blast"`（SLK 影子码位复用，166 刀 A0BF 同模式）、
//! `[Aamk] Ubertip="Gives a total of 2 points…"` 全量英文。级联语义
//! 「取最新归档」由调用方 read 闭包决定（GameData.read 同 names 层）。

use crate::profile::{self, FuncTables};

/// 参与合并的技能字符串段（按种族 + 战役 + 物品 + 通用）。
const ABILITY_STRINGS_FILES: &[&str] = &[
    r"Units\HumanAbilityStrings.txt",
    r"Units\OrcAbilityStrings.txt",
    r"Units\UndeadAbilityStrings.txt",
    r"Units\NightElfAbilityStrings.txt",
    r"Units\NeutralAbilityStrings.txt",
    r"Units\CampaignAbilityStrings.txt",
    r"Units\CommonAbilityStrings.txt",
    r"Units\ItemAbilityStrings.txt",
];

/// 技能文本表：段名（小写技能 id）→ 键 → 值
#[derive(Debug, Clone, Default)]
pub struct AbilityStrings(FuncTables);

/// 逗号表的第 level 级（1 基；越界钳到末条——阶梯技能 L5+ 沿用尾条，
/// 假设档：引擎对越界级的显示语义未逆向）。空表/缺键 → None。
///
/// **切分两形**（探针实证）：
/// - 引号包裹形（英文 Tip/Ubertip 常态）：`"L1","L2"`——条目内可含英文
///   逗号（`Deals 100 damage to units, or 40…`），按**三字序列 `","`**
///   切分（[`profile::parse`] 已剥首尾引号，中间引号对保留为边界）；
/// - 裸逗号形（中文 Tip 常态）：`暴风雪(B) - [等级 1],暴风雪(B)…`——
///   文案内英文逗号由暴雪文案形态排除（中文全角逗号不是分隔符），按
///   裸 `,` 切。
///
/// 空条目（`""`）归一 None——与名字占位符同语义（引擎同样不显示，
/// 如 DotA A0BF 的空 Tip）
fn level_entry(comma_list: &str, level: u32) -> Option<String> {
    let sep = if comma_list.contains("\",\"") {
        "\",\""
    } else {
        ","
    };
    let items: Vec<&str> = comma_list.split(sep).map(str::trim).collect();
    if items.is_empty() {
        return None;
    }
    let idx = (level.max(1) as usize - 1).min(items.len() - 1);
    let s = items[idx].trim_matches('"');
    (!s.is_empty() && s != "-" && s != "_").then(|| s.to_string())
}

impl AbilityStrings {
    /// 段数（诊断/清点）
    pub fn sections(&self) -> usize {
        self.0.len()
    }

    /// `Name=`（空/占位符归一 None，[`crate::strings::UnitStrings::name`] 同规）
    pub fn name(&self, id: [u8; 4]) -> Option<&str> {
        self.0
            .get(&String::from_utf8_lossy(&id), "Name")
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != "-" && *s != "_")
    }

    /// `Tip=` 第 level 级（按钮行短文本，含热键色码）。空表/缺键/空条目 → None
    pub fn tip(&self, id: [u8; 4], level: u32) -> Option<String> {
        self.0
            .get(&String::from_utf8_lossy(&id), "Tip")
            .and_then(|s| level_entry(s, level))
    }

    /// `Ubertip=` 第 level 级（悬停长说明，`<码,Data>` 占位符如实透传）。
    /// 空表/缺键/空条目 → None
    pub fn ubertip(&self, id: [u8; 4], level: u32) -> Option<String> {
        self.0
            .get(&String::from_utf8_lossy(&id), "Ubertip")
            .and_then(|s| level_entry(s, level))
    }

    /// `Hotkey=`（单字符；缺键 → None）
    pub fn hotkey(&self, id: [u8; 4]) -> Option<&str> {
        self.0
            .get(&String::from_utf8_lossy(&id), "Hotkey")
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != "-" && *s != "_")
    }
}

/// 逐文件装载并合并；缺席文件跳过（精简安装/无该种族）。
/// 级联语义在调用方 read（GameData.read = 取最新归档——图内覆盖基表）。
/// 公开 = 桥侧行类型测试的直构面（生产消费走 GameData::ability_strings）
pub fn load(mut read: impl FnMut(&str) -> Option<Vec<u8>>) -> AbilityStrings {
    let mut all = FuncTables::default();
    for path in ABILITY_STRINGS_FILES {
        if let Some(bytes) = read(path) {
            all.merge(profile::parse(&String::from_utf8_lossy(&bytes)));
        }
    }
    AbilityStrings(all)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 解析口径：逗号逐级、越界钳末条、空条目归一、引号剥离、占位符
    #[test]
    fn parses_level_tables_from_comma_lists() {
        let text = concat!(
            "[AHbz]\n",
            "Name=Blizzard\n",
            "Hotkey=B\n",
            "Tip=|cffffcc00B|rlizzard - L1,|cffffcc00B|rlizzard - L2\n",
            "Ubertip=\"Calls down <AHbz,Data11> shards\",\"Calls down <AHbz,Data12> shards\"\n",
            "[A0BF]\n",
            "Name=\"Web Bonus\"\n",
            "Tip=\"\",\"\",\n",
        );
        let t = AbilityStrings(profile::parse(text));
        assert_eq!(t.name(*b"AHbz"), Some("Blizzard"));
        assert_eq!(t.hotkey(*b"AHbz"), Some("B"));
        assert_eq!(
            t.tip(*b"AHbz", 1).as_deref(),
            Some("|cffffcc00B|rlizzard - L1"),
            "第 1 级（色码如实透传）"
        );
        assert_eq!(
            t.tip(*b"AHbz", 2).as_deref(),
            Some("|cffffcc00B|rlizzard - L2")
        );
        assert_eq!(
            t.tip(*b"AHbz", 9).as_deref(),
            Some("|cffffcc00B|rlizzard - L2"),
            "越界钳末条（L5+ 尾条语义）"
        );
        assert_eq!(
            t.ubertip(*b"AHbz", 2).as_deref(),
            Some("Calls down <AHbz,Data12> shards"),
            "引号剥离 + 占位符透传"
        );
        assert_eq!(
            t.ubertip(*b"AHbz", 3).as_deref(),
            Some("Calls down <AHbz,Data12> shards"),
            "越界钳末条（与 tip 同尾条语义）"
        );
        assert_eq!(t.name(*b"A0BF"), Some("Web Bonus"));
        assert_eq!(t.tip(*b"A0BF", 1), None, "空条目归一 None");
        assert_eq!(t.tip(*b"nope", 1), None);
        assert_eq!(t.sections(), 2);
    }

    /// 文件级合并：后读文件覆盖同名段同键（级联取最新归档的表内形态）
    #[test]
    fn later_file_overrides_same_key() {
        let files: Vec<(&'static str, &'static str)> = vec![
            (r"Units\HumanAbilityStrings.txt", "[AHbz]\nName=Blizzard\n"),
            (r"Units\NeutralAbilityStrings.txt", "[AHbz]\nName=暴风雪\n"),
        ];
        let t = load(|p| {
            files
                .iter()
                .find(|(f, _)| *f == p)
                .map(|(_, c)| c.as_bytes().to_vec())
        });
        assert_eq!(t.name(*b"AHbz"), Some("暴风雪"), "后读档胜（级联语义）");
    }

    /// 缺席全部文件 = 空表（精简安装/合成夹具零成本，不 panic）
    #[test]
    fn missing_files_yield_empty_table() {
        let t = load(|_| None);
        assert_eq!(t.sections(), 0);
        assert_eq!(t.name(*b"AHbz"), None);
    }
}
