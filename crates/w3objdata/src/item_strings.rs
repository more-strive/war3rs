//! 物品文本字段：`Units\ItemStrings.txt`（INI 风格 `[物品id] 键=值`）。
//!
//! 物品的显示文本（名称/购买提示/悬停说明/热键）不在 ItemData.slk——
//! 真身是物品字符串段（[`crate::ability_strings`] 同族的姊妹表，解析
//! 复用 [`crate::profile::parse`]）。**与技能表的两点语义差**：
//! - **无等级**：物品没有技能的逐级阶梯——`Tip=`/`Ubertip=` 是**单值**，
//!   值内英文逗号是文案不是分隔符（技能表的 `","` 三字序列切分在此
//!   不适用）；
//! - **级联整文件替换**：`read` 取最新归档（GameData 同 names 层）——
//!   DotA 6.83d 图内 1025 段整表（997 个 I0XX 自定义物品 + 28 基表段）
//!   完全替换基表，基表段（如 `amrc`）在图内局**缺席**。
//!
//! **值形态**（2026-11-07 探针定案）：`Name/Tip/Ubertip/Description`
//! 四键 + `Hotkey` 单字符；引号两形（基表裸值 `Name=Amulet of Recall`
//! / 图内引号包裹 `Name="|c00fffc01Illusion|r"`）；色码与
//! `<码,Data>` 占位符如实透传（剥离/替换是显示层决策——243 富文本
//! 刀已消费 `|c/|r`）。
//!
//! **图内锚**：Manta `[I007]` Ubertip "Creates two mirror images …
//! deals 35% damage. Lasts for 75 seconds."——英文稳定可钉。

use crate::profile::{self, FuncTables};

/// 参与合并的物品字符串段（单文件族；图内覆盖 = 整文件替换）
const ITEM_STRINGS_FILES: &[&str] = &[r"Units\ItemStrings.txt"];

/// 物品文本表：段名（小写物品 id）→ 键 → 值
#[derive(Debug, Clone, Default)]
pub struct ItemStrings(FuncTables);

/// 单值归一（物品无逐级表）：首尾引号剥离 + 空/占位符归一 None
fn single(value: &str) -> Option<&str> {
    let s = value.trim().trim_matches('"');
    (!s.is_empty() && s != "-" && s != "_").then_some(s)
}

/// 逐文件装载并合并；缺席文件跳过（精简安装/无该档零成本）。
/// 级联语义在调用方 read（GameData.read = 取最新归档——图内整文件
/// 替换基表）。公开 = 桥侧行类型测试的直构面（生产消费走
/// GameData::item_strings）
pub fn load(mut read: impl FnMut(&str) -> Option<Vec<u8>>) -> ItemStrings {
    let mut all = FuncTables::default();
    for path in ITEM_STRINGS_FILES {
        if let Some(bytes) = read(path) {
            all.merge(profile::parse(&String::from_utf8_lossy(&bytes)));
        }
    }
    ItemStrings(all)
}

impl ItemStrings {
    /// 段数（诊断/清点）
    pub fn sections(&self) -> usize {
        self.0.len()
    }

    /// `Name=`（空/占位符归一 None，[`crate::ability_strings`] 同规）
    pub fn name(&self, id: [u8; 4]) -> Option<&str> {
        self.0
            .get(&String::from_utf8_lossy(&id), "Name")
            .and_then(single)
    }

    /// `Tip=`（购买行短文本，含热键色码——单值，值内逗号是文案）
    pub fn tip(&self, id: [u8; 4]) -> Option<&str> {
        self.0
            .get(&String::from_utf8_lossy(&id), "Tip")
            .and_then(single)
    }

    /// `Ubertip=`（悬停长说明，占位符如实透传）
    pub fn ubertip(&self, id: [u8; 4]) -> Option<&str> {
        self.0
            .get(&String::from_utf8_lossy(&id), "Ubertip")
            .and_then(single)
    }

    /// `Description=`（图内 DotA 的悬停文本真身——优化图把说明迁到此键，
    /// Tip/Ubertip 置空；基表该键是短购前描述。消费面 ubertip.or
    /// (description) 的合流归显示层另刀，数据面保真两键）
    pub fn description(&self, id: [u8; 4]) -> Option<&str> {
        self.0
            .get(&String::from_utf8_lossy(&id), "Description")
            .and_then(single)
    }

    /// `Hotkey=`（单字符；缺键 → None）
    pub fn hotkey(&self, id: [u8; 4]) -> Option<&str> {
        self.0
            .get(&String::from_utf8_lossy(&id), "Hotkey")
            .and_then(single)
            .filter(|s| s.chars().count() == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 解析口径：引号两形剥离、色码/占位符透传、空归一、值内逗号是文案
    #[test]
    fn parses_single_values_with_quote_stripping() {
        let text = concat!(
            "[amrc]\n",
            "Name=Amulet of Recall\n",
            "Hotkey=R\n",
            "Tip=Purchase Amulet of |cffffcc00R|recall\n",
            "Ubertip=\"Teleports <AIrt,Data11> of the player's units, within the area.\"\n",
            "[I007]\n",
            "Name=\"|c00fffc01Illusion|r\"\n",
            "Tip=\"\"\n",
        );
        let t = ItemStrings(profile::parse(text));
        assert_eq!(t.name(*b"amrc"), Some("Amulet of Recall"), "裸值形");
        assert_eq!(t.hotkey(*b"amrc"), Some("R"));
        assert_eq!(
            t.tip(*b"amrc"),
            Some("Purchase Amulet of |cffffcc00R|recall"),
            "色码透传"
        );
        assert_eq!(
            t.ubertip(*b"amrc"),
            Some("Teleports <AIrt,Data11> of the player's units, within the area."),
            "引号剥离 + 占位符透传 + 值内逗号是文案（不切分）"
        );
        assert_eq!(
            t.name(*b"I007"),
            Some("|c00fffc01Illusion|r"),
            "引号包裹形（色码对透传）"
        );
        assert_eq!(t.tip(*b"I007"), None, "空条目归一 None");
        assert_eq!(t.ubertip(*b"nope"), None);
        assert_eq!(t.sections(), 2);
    }

    /// 段级覆盖：后读文件的段覆盖先读（级联取最新归档的表内形态——
    /// 图内整文件替换基表后，同名段的键以图内为准）
    #[test]
    fn later_file_overrides_same_key() {
        let mut all = FuncTables::default();
        all.merge(profile::parse(
            "[I002]
Name=Old
Ubertip=Old text
",
        ));
        all.merge(profile::parse(
            "[I002]
Name=New
",
        ));
        let t = ItemStrings(all);
        assert_eq!(t.name(*b"I002"), Some("New"), "段级后读胜");
        assert_eq!(t.ubertip(*b"I002"), Some("Old text"), "未覆盖键保留");
    }
}
