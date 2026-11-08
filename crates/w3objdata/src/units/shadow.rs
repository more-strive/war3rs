//! 逐单位圆影参数（unitUI.slk 影列，ADR-0015 首案定案 2026-11-07）。
//!
//! **定案**：影是逐单位手调美术参数，与任何模型量/碰撞量无常数比例
//! ——paladin 影 170 < 视觉 bbox 336、footman 影 140 > bbox 130；
//! R5.9 的「影跟碰撞体积走」假设与渲染侧固定 34 常量同判退役（原
//! `w3render/tests/shadow_radius_corpus.rs` 的 409 模型分布锁随常量
//! 一并退役，事实由本模块注释与 `tests/unit_shadows.rs` 语料锁承接）。
//!
//! 语料事实（本仓 testdata 分发语料，by_key_inherited 836 行）：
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
//! 305 刀起行走 meta+resolve_base 统一机器（305 给 resolve_base 补了
//! 行键大小写不敏感回退，`Hpal` 怪癖族跨源可解）——303 的本地直读+
//! 扫描退役；行为等价性由 unit_shadows 语料锁守（锚行含 Hpal）。

use w3formats::w3o::{FieldValue, ObjKind};

use crate::{resolve_base, GameData, Result};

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

/// 数值列转 f32（meta ty int/real/unreal 经 resolve_base 已成 Int/Unreal）
pub(super) fn num(v: Option<FieldValue>) -> f32 {
    match v {
        Some(FieldValue::Int(i)) => i as f32,
        Some(FieldValue::Real(x)) | Some(FieldValue::Unreal(x)) => x,
        _ => 0.0,
    }
}

/// bool 列转开关（slk 原值常是 "1"/"0"/"_" 字符串——meta ty 落 Str 分支）
pub(super) fn flag(v: Option<FieldValue>) -> bool {
    match v {
        Some(FieldValue::Int(i)) => i != 0,
        Some(FieldValue::Real(x)) | Some(FieldValue::Unreal(x)) => x != 0.0,
        Some(FieldValue::Str(s)) => {
            let t = s.trim();
            !(t.is_empty() || t == "_" || t == "0")
        }
        None => false,
    }
}

impl GameData {
    /// 单位圆影参数（`ushu` 纹理名 + `ushw/ushh/ushx/ushy` 几何 +
    /// `ushr` 水上开关——meta 行号语料探针定案）。纹理名 `_`/空/行缺席/
    /// 几何缺席 = `None`（引擎空格 = 默认 = 无影；建筑影在 `ushb`
    /// 另列，v1 不接）。
    ///
    /// 独立访问器不进 [`UnitCatalog`](crate::UnitCatalog)：同
    /// [`GameData::unit_model`] 口径——目录侧表保 `UnitData: Copy`，
    /// 消费面只有渲染与工具，不进战斗数值管线。底表基值（meta+SLK，
    /// 大小写不敏感回退见 lib.rs `keyed_row`）；w3u 覆盖待
    /// merge_table 管线时再接。
    pub fn unit_shadow(&mut self, id: &[u8; 4]) -> Result<Option<UnitShadow>> {
        let meta = self.meta(ObjKind::Units)?.clone();
        let mut cell = |fcc: &[u8; 4]| -> Result<Option<FieldValue>> {
            match meta.rows.get(fcc) {
                Some(row) => {
                    let (_, value) = resolve_base(self, row, *id, 0)?;
                    Ok(value)
                }
                None => Ok(None),
            }
        };
        let tex = cell(b"ushu")?;
        let w = cell(b"ushw")?;
        let h = cell(b"ushh")?;
        let x = cell(b"ushx")?;
        let y = cell(b"ushy")?;
        let on_water = cell(b"ushr")?;

        // 纹理名判无影（引擎按名拼 `ReplaceableTextures\Shadows\` 装载；
        // `_`/空 = 列缺席形态；W/H 缺席 = 无几何可画，同判无影）
        let texture = match tex {
            Some(FieldValue::Str(s)) => {
                let t = s.trim().to_string();
                if t.is_empty() || t == "_" {
                    return Ok(None);
                }
                t
            }
            _ => return Ok(None),
        };
        let w = num(w);
        let h = num(h);
        if w <= 0.0 || h <= 0.0 {
            return Ok(None);
        }
        Ok(Some(UnitShadow {
            texture,
            w,
            h,
            x: num(x),
            y: num(y),
            on_water: flag(on_water),
        }))
    }
}
