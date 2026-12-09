//! 屏 22 就绪流标识转换（E-0287 增补二 MENU-E0287-EV2 消费；写码窗
//! MENU-E0287B-W，2026-12-09）。
//!
//! ①定位：`FUN_6f30e020` 泵记录哈希（标识字节→会话槽号）的产品承载——就绪流
//! 两写站（事件观察者路 `FUN_6f2da460`／槽 11 轮询路回调 `FUN_6f30eb80`）与
//! 等级源 `FUN_6f30dec0` 共用的同一转换原语（事实⑬「两写站同源」+事实⑰「等级
//! 源先经本转换」）；桶式布局与 E-0210 事实② 同构。
//!
//! ②证据锚：E-0287 增补二（`docs/evidence/e0287.md` 事实⑬⑰）；摘要
//! `evidence/summaries/e0287ev2-band-residues.txt` §2（QB2-01..07 八向量）与
//! §7（S1/S2 lvl 捕获实证未初始化行=恒等）；raw
//! `evidence/raw/out-20261209072208-e0287d-screen22-band-7x61.json`；E-0210
//! 事实②（`[rec+0x24]` 掩码／`[rec+0x1c]` 桶组 12B/桶／节点 +0x36 出参字节）。
//!
//! ③机械转录：语义三分支逐向量钉死——
//! - 会话缺席（`p1+8`=0）→ `0xff`（QB2-07-nosession）；
//! - 记录行未初始化（桶组缺席＝§7 记录行 0 只装了成员分表）→ **恒等**（返回
//!   输入字节本身；§7 S1 `lvl=[3]`＝member[转换(0)]=member[0] 实证，若走 miss
//!   0xff 则 member[0xff] 走高位表 miss=0，与捕获矛盾）；
//! - 已初始化桶组 → 精确键查找（节点键=标识字节），命中→节点 +0x36 出参字节，
//!   未命中→`0xff`（QB2-01..07：rec1 mask7 {0:3,1:5,2:7}／rec2 {0x81:9}）。
//!
//! ④未决：转换 miss（0xff）之后 append 侧是否特判未逐支（消费窗按事实⑬「槽号
//! 去重后字节 append」字面同路承载，见 `loading_band` 模块头未决表）。

/// 泵记录哈希行（`FUN_6f30e020` 的查找面；`FUN_6f30c590→FUN_6f30c1f0` 桶式
/// 同构 E-0210 事实②）。
///
/// 产品把「桶组+掩码+节点表」折叠为 `identifier → slot` 精确映射（桶掩码只
/// 影响桶定位，不改变查找语义——节点键=标识字节全等）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PumpRecordHashRow {
    /// 会话在场（`[p1+8]`≠0；0＝QB2-07-nosession 分支恒 `0xff`）。
    pub session_present: bool,
    /// 记录行桶组（`None`＝行未初始化——§7 记录行 0 只装成员分表形态）。
    pub buckets: Option<std::collections::BTreeMap<u8, u8>>,
}

impl PumpRecordHashRow {
    /// 未初始化行（恒等转换；§7 记录行 0 形态）。
    pub fn uninitialized(session_present: bool) -> Self {
        Self {
            session_present,
            buckets: None,
        }
    }

    /// 已初始化行（桶组键值全给出）。
    pub fn initialized(session_present: bool, map: &[(u8, u8)]) -> Self {
        Self {
            session_present,
            buckets: Some(map.iter().copied().collect()),
        }
    }
}

/// 标识字节→会话槽号（`FUN_6f30e020` 出参 al；miss＝`0xff`）。
pub fn convert_ready_identifier(row: &PumpRecordHashRow, identifier: u8) -> u8 {
    if !row.session_present {
        return 0xff;
    }
    match &row.buckets {
        // 未初始化行：恒等（§7 S1/S2 lvl 实证，见模块头③）。
        None => identifier,
        Some(map) => map.get(&identifier).copied().unwrap_or(0xff),
    }
}

/// 转换 miss 槽号（QB2-04/06/07 与 nosession 支共用出参值）。
pub const SLOT_MISS: u8 = 0xff;

#[cfg(test)]
mod tests {
    use super::*;

    /// QB2-01..07＋nosession 八向量（摘要 §2 逐条对合；期望值取自探针字面，
    /// 非本实现输出）。
    #[test]
    fn qb2_vectors() {
        let rec1 = PumpRecordHashRow::initialized(true, &[(0, 3), (1, 5), (2, 7)]);
        let rec2 = PumpRecordHashRow::initialized(true, &[(0x81, 9)]);
        assert_eq!(convert_ready_identifier(&rec1, 0), 3, "QB2-01");
        assert_eq!(convert_ready_identifier(&rec1, 1), 5, "QB2-02");
        assert_eq!(convert_ready_identifier(&rec1, 2), 7, "QB2-03");
        assert_eq!(convert_ready_identifier(&rec1, 3), 0xff, "QB2-04 miss");
        assert_eq!(convert_ready_identifier(&rec2, 0x81), 9, "QB2-05");
        assert_eq!(convert_ready_identifier(&rec2, 0), 0xff, "QB2-06 miss");
        assert_eq!(convert_ready_identifier(&rec2, 1), 0xff, "QB2-07 miss");
        let nosession = PumpRecordHashRow::initialized(false, &[(0, 3)]);
        assert_eq!(
            convert_ready_identifier(&nosession, 0),
            0xff,
            "QB2-07-nosession"
        );
    }

    /// 未初始化行＝恒等（§7 S1 `lvl=[3]`＝member[0] 的机械前提）。
    #[test]
    fn uninitialized_identity() {
        let row = PumpRecordHashRow::uninitialized(true);
        assert_eq!(convert_ready_identifier(&row, 0), 0);
        assert_eq!(convert_ready_identifier(&row, 7), 7);
    }
}
