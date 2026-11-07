//! Aspb spell book 容器面（279 刀）：`code==Aspb` 族的 DataA1 是**逗号
//! 4CC 技能列表**（引擎「隐藏技能容器」——DotA 图内 485 行实证：单技
//! 304 / 多技 181，如基表 "AEer,Adis,Aroa"、FF4 宝石壳 A2WJ="A2WO"）。
//! 提取走 keyed 级联表直读两列原文，不经 [`super::AbilityData`] 的
//! 数值族转换——DataA1 在 AIms（速度）/Aasl（保留系数）等族是数值，
//! 同列不同域必须按 code 族门分叉。
//!
//! 勘察记档（FF4 全链余量）：A2WJ 内含 A2WO 的基座是 **Aroc**（barrage）
//! 而非 AItb——`IssueImmediateOrderById(852625)`（ITEM_DETECT_BYBUFF）
//! 对 spell book 单位的引擎受理机制（疑容器通配接受）未定案，归真机/
//! 深逆向另刀；本表只承诺「容器 → 内含技能可查可拆」的记账语义。

use std::collections::BTreeMap;

use w3formats::slk::Cell;

use crate::GameData;

/// 容器码 → 内含技能码表（确定序）。DataA1 数值 cell / 空表 / 全坏 4CC
/// 的行如实跳过；级联表已含图内 overlay（222 刀定案：图内导入改版
/// 底表本就走 keyed 级联）
pub(crate) fn collect(gd: &mut GameData) -> BTreeMap<[u8; 4], Vec<[u8; 4]>> {
    let Ok(keyed) = gd.keyed("AbilityData") else {
        return BTreeMap::new();
    };
    let mut out = BTreeMap::new();
    for (key, row) in keyed.iter() {
        let Ok(id) = <[u8; 4]>::try_from(key.as_bytes()) else {
            continue;
        };
        // 基座门：code 列原文 == Aspb（A2SJ 的 DataA1="-0.15" 数值族
        // 不入——同列不同域）
        if row.get("code").and_then(|c| match c {
            Cell::Str(s) => Some(s.as_str()),
            _ => None,
        }) != Some("Aspb")
        {
            continue;
        }
        let Some(list) = row.get("DataA1").and_then(|c| match c {
            Cell::Str(s) => Some(s.as_str()),
            _ => None,
        }) else {
            continue;
        };
        let items: Vec<[u8; 4]> = list
            .split(',')
            .map(str::trim)
            .filter(|t| !t.is_empty() && *t != "_" && *t != "-")
            .filter_map(|t| t.as_bytes().try_into().ok())
            .collect();
        if !items.is_empty() {
            out.insert(id, items);
        }
    }
    out
}
