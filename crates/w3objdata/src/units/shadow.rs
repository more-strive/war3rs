//! 逐单位圆影参数（unitUI.slk 影列，ADR-0015 首案定案 2026-11-07）。
//!
//! **定案**：影是逐单位手调美术参数，与任何模型量/碰撞量无常数比例
//! ——paladin 影 170 < 视觉 bbox 336、footman 影 140 > bbox 130；
//! R5.9 的「影跟碰撞体积走」假设与渲染侧固定 34 常量同判退役（原
//! `w3render/tests/shadow_radius_corpus.rs` 的 409 模型分布锁随常量
//! 一并退役，事实由本模块注释与 `tests/unit_shadows.rs` 语料锁承接）。
//!
//! 语料事实（本仓 testdata 1.27a 安装，by_key_inherited 836 行）：
//! `shadowW/H` 全行有值；**W==H 除 5 行巨型类（310/280）**、X==Y 除
//! 1 行——锚行 hfoo 140/140/50/50、hkni 190/190/75/75、hpal 170/170/65/65、
//! ugho 120/120/60/60、opeo 120/120/50/50。引擎侧证据：schema ctor
//! `FUN_6f693130` 列绑定 +0x50c(unitShadow)/+0x524..0x548(W/H/X/Y)/
//! +0x554(onWater)；纹理装载 `FUN_6f713b20` 拼
//! `ReplaceableTextures\Shadows\` + 值。
//!
//! 余量记档：建筑影走 `buildingShadow`（ushb）另列，本访问器对
//! unitShadow=`_`/空的建筑返回 `None`（引擎画建筑影，v1 不接）；
//! w3u 对影列的自定义覆盖未接（同 [`GameData::unit_model`] 的
//! merge_table 余量口径）；ShadowFlyer（飞行器影纹理，39 行）未分型。
//!
//! **行键大小写不敏感（2026-11-08 探针定案，本刀局部处置）**：底表
//! 行键有首字母大写怪癖族——`Hpal`/`Hamg`/`Emoo`/`Edem`~`Etyr` 等
//! 英雄行三表（unitUI/UnitData/UnitBalance）同款；引擎查行大小写
//! 不敏感（圣骑士在游戏内有完整 UI/影数据），而 `resolve_base` 的
//! keyed 精确匹配对这批单位全表失效（既有系统性缺口——波及目录
//! 全字段，修它翻转 sim 侧英雄数值面，另刀处置）。本访问器直读
//! unitUI 列名 + 本地大小写不敏感行查找，绕开该缺口不放大它。

use crate::{GameData, Result};

/// 一个单位的地面圆影参数（unitUI.slk 影五列 + onWater 开关；
/// 世界单位几何）
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitShadow {
    /// 纹理名（引擎在 `ReplaceableTextures\Shadows\` 下拼路径装载）
    pub texture: String,
    /// shadowW / shadowH（世界单位；语料除 5 巨型行外 W==H）
    pub w: f32,
    pub h: f32,
    /// shadowX / shadowY 偏移（世界单位；语料除 1 行外 X==Y）
    pub x: f32,
    pub y: f32,
    /// shadowOnWater 列（水上绘制开关）
    pub on_water: bool,
}

impl GameData {
    /// 单位圆影参数（`unitShadow` 纹理名 + `shadowW/H/X/Y` 几何 +
    /// `shadowOnWater` 开关——meta 行 `ushu/ushw/ushh/ushx/ushy/ushr`
    /// 语料探针定案）。纹理名 `_`/空/行缺席/几何缺席 = `None`
    /// （引擎空格 = 默认 = 无影；建筑影在 `buildingShadow` 另列，v1 不接）。
    ///
    /// 独立访问器不进 [`UnitCatalog`](crate::UnitCatalog)：同
    /// [`GameData::unit_model`] 口径——目录侧表保 `UnitData: Copy`，
    /// 消费面只有渲染与工具，不进战斗数值管线。底表基值直读；
    /// w3u 覆盖待 merge_table 管线时再接。
    pub fn unit_shadow(&mut self, id: &[u8; 4]) -> Result<Option<UnitShadow>> {
        let keyed = self.keyed("UnitUI")?;
        let key = String::from_utf8_lossy(id);
        // 大小写不敏感行查找（Hpal 怪癖族，见模块注）——836 行线性扫
        // 足够：访问器按单位调用、渲染侧逐 rawcode 缓存
        let Some(row) = keyed
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(&key))
            .map(|(_, row)| row)
        else {
            return Ok(None);
        };
        let s = |name: &str| row.get(name).map(|c| c.as_str()).unwrap_or("");
        let n = |name: &str| row.get(name).and_then(|c| c.as_f64()).unwrap_or(0.0) as f32;
        // 纹理名判无影（引擎按名拼 `ReplaceableTextures\Shadows\` 装载；
        // `_`/空 = 列缺席形态；W/H 缺席 = 无几何可画，同判无影）
        let texture = s("unitShadow").trim();
        let w = n("shadowW");
        let h = n("shadowH");
        if texture.is_empty() || texture == "_" || w <= 0.0 || h <= 0.0 {
            return Ok(None);
        }
        Ok(Some(UnitShadow {
            texture: texture.to_string(),
            w,
            h,
            x: n("shadowX"),
            y: n("shadowY"),
            on_water: n("shadowOnWater") != 0.0,
        }))
    }
}
