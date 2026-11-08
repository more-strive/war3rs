//! 选择圈半径（ADR-0015 选择圈半定案 2026-11-07：缩放因子 = unitUI.slk
//! `scale` 列〔meta `ussc`="unit selection scale"，SLK 内嵌引擎作者注释
//! 明文 "selection circle scaling factor" + schema +0x410 三重证据〕，
//! base 强候选 = `collision`〔meta `ucol`，UnitData 列〕——半径 =
//! collision × scale，世界单位）。
//!
//! 锚值（本仓分发语料探针定案，与 ADR 排序验证全吻合）：hfoo 31×1.0=31、
//! hkni 32×1.4=44.8、hpal 32×1.25=40、hpea 16×1.0=16。
//!
//! **建筑族让位（本刀处置）**：htow 176×6.3=1108.8 半径 ≈17 地块，与
//! 游戏内观感（圈 ≈ 建筑宽，4 地块 ≈512）严重不符——`collision × scale`
//! 对单位族成立（ADR 排序验证），对建筑族不成立（建筑的 scale 列是模型
//! 放大系数，不该乘进圈径）。访问器对 `isbldg ≠ 0` 返回 `None`（消费面
//! 走视觉启发式回退），建筑族圈径归 ADR #1b 残余（乘法函数级伪代码/
//! 实拍通道）定案后再接。
//!
//! 余量记档：w3u 对 collision/scale 的覆盖未接（同 [`GameData::unit_model`]
//! 口径）；怪癖族目录键原文 casing 的二阶缺口见 306 刀 §五 闭注。

use w3formats::w3o::ObjKind;

use super::shadow::{flag, num};
use crate::{resolve_base, GameData, Result};

impl GameData {
    /// 选择圈半径（世界单位；非建筑）。`isbldg≠0`（建筑族公式存疑）、
    /// collision≤0（无碰撞体）、meta 行缺席 = `None`（消费面走视觉
    /// 回退）。meta 行 `ucol`(collision)/`ussc`(scale)/`ubdg`(isbldg)
    /// 全走 [`GameData::unit_shadow`] 同款 meta+resolve_base 统一机器
    /// （306 大小写回退覆盖怪癖族）。
    pub fn unit_selection_radius(&mut self, id: &[u8; 4]) -> Result<Option<f32>> {
        let meta = self.meta(ObjKind::Units)?.clone();
        let mut cell = |fcc: &[u8; 4]| -> Result<Option<crate::FieldValue>> {
            match meta.rows.get(fcc) {
                Some(row) => {
                    let (_, value) = resolve_base(self, row, *id, 0)?;
                    Ok(value)
                }
                None => Ok(None),
            }
        };
        // 建筑族让位（见模块注——scale 列是模型放大系数，乘进圈径出 17
        // 地块圈；公式存疑归 #1b）
        if flag(cell(b"ubdg")?) {
            return Ok(None);
        }
        let collision = num(cell(b"ucol")?);
        if collision <= 0.0 {
            return Ok(None);
        }
        Ok(Some(collision * num(cell(b"ussc")?)))
    }
}
