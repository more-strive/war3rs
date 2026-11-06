//! Profile 段数据：`Units\*UnitFunc.txt`（INI 风格 `[对象id] 键=值`）。
//!
//! 元数据 `slk="Profile"` 的字段（如弹道速度 ua1z → `Missilespeed`）不存在
//! SLK 底表，值散在按种族拆分的 Func.txt 段里（生效层实证 2026-11-03：
//! War3Patch `Units\HumanUnitFunc.txt` `[hrif] Missilespeed=1900`、`[Hamg]
//! Missilespeed=900`、`[hfoo]` 段内无键；键名无 1/2 后缀——元数据 field
//! 列即段内键原文，index 列不参与拼键）。
//!
//! **地图 Func 覆盖（2026-11-05 数据地基刀勘误）**：33 刀「地图不携带
//! Func.txt（6.83d 零命中）」误记——DotA 图内**有** `Units\NeutralUnitFunc.txt`
//! （40KB，37 个 Sellunits 段：酒馆卖英雄）。级联语义照旧「取最新归档」：
//! 图内整文件替换基表 Neutral，故基表 [ntav] 8 英雄在图内变 12。物品店
//! **零 Sellitems**（走商店自有库存面，购买链消费归后续）。

use std::collections::BTreeMap;

/// 参与合并的 Func.txt（按种族 + 战役）。级联由调用方的 read 决定——
/// 每个路径取**最新归档**版本；文件之间段名不冲突，平铺合并。
/// 单位 Func（*UnitFunc）与技能 Func（*AbilityFunc，3.11b：技能的
/// aord=Order 施法命令串在此，如 [AHtb] Order=thunderbolt）共用一张表
const FUNC_FILES: &[&str] = &[
    r"Units\HumanUnitFunc.txt",
    r"Units\OrcUnitFunc.txt",
    r"Units\UndeadUnitFunc.txt",
    r"Units\NightElfUnitFunc.txt",
    r"Units\NeutralUnitFunc.txt",
    r"Units\CampaignUnitFunc.txt",
    // 技能 Profile 段（aord=Order 等；段名 = 技能 4CC，与单位段不冲突）
    r"Units\HumanAbilityFunc.txt",
    r"Units\OrcAbilityFunc.txt",
    r"Units\UndeadAbilityFunc.txt",
    r"Units\NightElfAbilityFunc.txt",
    r"Units\NeutralAbilityFunc.txt",
    r"Units\CommonAbilityFunc.txt",
    r"Units\CampaignAbilityFunc.txt",
];

/// 段名（小写对象 id）→ 键 → 原始值（已去引号/去首尾空白）
#[derive(Debug, Clone, Default)]
pub(crate) struct FuncTables(BTreeMap<String, BTreeMap<String, String>>);

impl FuncTables {
    /// 段内取值（段名大小写不敏感；键按原文）
    pub(crate) fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.0
            .get(&section.to_ascii_lowercase())
            .and_then(|sec| sec.get(key))
            .map(String::as_str)
    }

    /// 段数（诊断：清点名字段/技能段的覆盖）
    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }

    /// 后读文件覆盖先读文件（同名键整值替换）
    pub(crate) fn merge(&mut self, other: FuncTables) {
        for (sec, kv) in other.0 {
            self.0.entry(sec).or_default().extend(kv);
        }
    }
}

/// 解析单个 Func.txt（容错纪律同 SLK：坏行跳过不炸）
pub(crate) fn parse(text: &str) -> FuncTables {
    let mut out = FuncTables::default();
    let mut cur: Option<String> = None;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if let Some(name) = line.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
            cur = Some(name.trim().to_ascii_lowercase());
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue; // 段外散行/坏行：跳过
        };
        let Some(sec) = &cur else {
            continue;
        };
        let v = v.trim().trim_matches('"');
        out.0
            .entry(sec.clone())
            .or_default()
            .insert(k.trim().to_string(), v.to_string());
    }
    out
}

/// 逐文件装载并合并；缺席文件跳过（精简安装/无该种族）
pub(crate) fn load(mut read: impl FnMut(&str) -> Option<Vec<u8>>) -> FuncTables {
    let mut all = FuncTables::default();
    for path in FUNC_FILES {
        if let Some(bytes) = read(path) {
            all.merge(parse(&String::from_utf8_lossy(&bytes)));
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sections_keys_and_comments() {
        // 结构按生效层 HumanUnitFunc.txt 实证：无引号值、// 行注释、
        // 段名大小写混杂（[Hamg] 英雄大写、[hfoo] 单位小写）
        let t = parse(concat!(
            "// Blood Elf Spell Breaker\n",
            "[hfoo]\n",
            "Name=Footman\n",
            "Missilespeed=1800\n",
            "\n",
            "[Hamg]\n",
            "Missilespeed=900\n",
            "Missileart=Abilities\\FireBallMissile.mdl\n",
            "[hfoo]\n",            // 重复段：并入同名段
            "Missilespeed=1900\n", // 同键后值覆盖
        ));
        assert_eq!(t.get("hfoo", "Name"), Some("Footman"));
        assert_eq!(
            t.get("hfoo", "Missilespeed"),
            Some("1900"),
            "重复段同键后值覆盖"
        );
        assert_eq!(
            t.get("hamg", "Missilespeed"),
            Some("900"),
            "段名查找大小写不敏感"
        );
        assert_eq!(t.get("Hamg", "Missilespeed"), Some("900"));
        assert_eq!(t.get("hfoo", "Absent"), None);
    }

    #[test]
    fn tolerates_garbage_without_panicking() {
        let t = parse("孤段外的散行\n[only]\nbad line no equals\n=x\nk=\n[]\n[weird]v\n");
        assert_eq!(t.get("only", "k"), Some(""));
        assert!(t.get("", "x").is_none());
        assert_eq!(t.get("weird", "v"), None);
    }

    #[test]
    fn quoted_values_are_stripped() {
        let t = parse("[u]\nTip=\"引号值\"\n");
        assert_eq!(t.get("u", "Tip"), Some("引号值"));
    }

    #[test]
    fn load_merges_files_with_later_wins() {
        let seq = [
            (
                r"Units\HumanUnitFunc.txt".to_string(),
                b"[hfoo]\nMissilespeed=1\n".to_vec(),
            ),
            (
                r"Units\OrcUnitFunc.txt".to_string(),
                b"[hfoo]\nMissilespeed=2\n".to_vec(),
            ),
        ];
        let t = load(|p| {
            seq.iter()
                .find(|(n, _)| n.as_str() == p)
                .map(|(_, b)| b.clone())
        });
        assert_eq!(t.get("hfoo", "Missilespeed"), Some("2"), "后读文件覆盖");
    }
}
