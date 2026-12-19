//! Credits 装载行为序（E-0273 事实①「C1 Credits 全链定谳」；2026-12-19
//! MENU-CSCREENS-W 消费落码——纯消费零新 job，MM case5 行为序形状级）。
//!
//! 证据：`docs/evidence/e0273.md` 事实①（`FUN_6f2cdac0`：版本化名
//! `Ordinal_578(buf,0x104,"%s_V%d","CreditsFile",DAT_6fb592f0)`→名→路径解析
//! `FUN_6f02a420(buf2,0x104,0)`→通用装载原语 `FUN_6f2d8880(this,buf2,1,0,2,0,0,
//! this+0x210,"Blizzard")`〔param_9="Blizzard"→strncpy +0x118 作者域〕；失败→
//! 取串 0x200＋`FUN_6f29e8f0(0,0,0,4,1)` 弹窗）＋资源身份（E-0212 串锚
//! `maps\campaign\WarcraftIIICredits.w3m`/`BonusCredits.w3m`；Credits 非 24 屏族
//! 成员，经装载屏 machinery 播放——E-0211 四图名体内特例已录）。
//!
//! 承载边界：
//! - **装载执行面不接线**（E-0338 增补③ 产品差距 2 裁定：
//!   [`LOAD_REQUEST_FILL_VA`] 在 [`crate::menuflow::lmload_e0338`]
//!   `PRODUCT_UNWIRED_FILL_VAS`——三屏装载执行面无世界相位承载，登记不
//!   接线）。本件只落 MM case5 **行为序形状**（版本化名→解析→装载请求→
//!   失败弹窗），装载泵归 E-0338 域窗。
//! - `DAT_6fb592f0`（版本号）运行期值＝消费注记一沿留（调用方透传）——
//!   本件以入参承载，不猜值。
//! - `Ordinal_578` 原文只给序号无 VA（Storm!#578 IAT 槽 `0x6f94_e5c4` 归
//!   E-0331 域在档，跨档 join 待其域窗核定）——本件按序号文字承载。
//! - 失败支弹窗形状 `(0,0,0,4,1)`＝[`crate::glue::popupface`] 原语域；
//!   取串键未取证，不派生文本。

// ─────────────────────────
// 锚 VA（事实①原文地址直转录）
// ─────────────────────────

/// Credits 装载行为序锚体 VA（事实①＋E-0338 S1 填充族既档 join）。
pub mod credits_launch_va {
    /// MM case5 处理体（FUN_6f2cdac0；事实①）。
    pub const CASE5_BODY: u32 = 0x6f2c_dac0;
    /// 名→路径解析体（FUN_6f02a420(buf2,0x104,0)；事实①）。
    pub const PATH_RESOLVE: u32 = 0x6f02_a420;
    /// 通用装载原语（FUN_6f2d8880；事实①＝E-0338 S1 四址填充族成员——
    /// [`crate::menuflow::lmload_e0338`] `LOAD_REQUEST_FILL_SITES[1]`，
    /// delivery_code 0x14、fork 站 0x6f2d893a）。
    pub const LOAD_FILL_BODY: u32 = 0x6f2d_8880;
    /// 装载请求 fork 站（E-0338 S1 `fork-imm`；delivery_code=0x14）。
    pub const LOAD_FORK_SITE: u32 = 0x6f2d_893a;
    /// 装载送达码（屏 slot3 case 号＝FUN_6f30eda0 第二实参；E-0338 S1）。
    pub const LOAD_DELIVERY_CODE: u32 = 0x14;
    /// 取串原语（FUN_6f090b00(0x200)；事实①失败支）。
    pub const GET_STR_0X200: u32 = 0x6f09_0b00;
    /// 失败弹窗原语（FUN_6f29e8f0(0,0,0,4,1)；事实①失败支）。
    pub const FAIL_POPUP: u32 = 0x6f29_e8f0;
    /// 版本号数据站（DAT_6fb592f0；事实①版本化名实参——运行期值沿留）。
    pub const VERSION_DAT: u32 = 0x6fb5_92f0;
    /// 装载请求作者域字段（+0x118 strncpy 目标；事实① param_9 注记）。
    pub const AUTHOR_FIELD: u32 = 0x118;
}

/// 版本化名格式模板（事实①原文逐字：`"%s_V%d"`）。
pub const VERSIONED_NAME_FMT: &str = "%s_V%d";
/// 版本化名基名（事实①原文逐字：`"CreditsFile"`）。
pub const VERSIONED_NAME_BASE: &str = "CreditsFile";
/// 装载请求作者署名（事实① param_9 原文逐字）。
pub const LOAD_AUTHOR: &str = "Blizzard";
/// 通用装载原语 9 参形定参段（事实①：`(this,buf2,1,0,2,0,0,this+0x210,"Blizzard")`
/// ——中段五定参逐字；`this+0x210`＝装载目标字段）。
pub const LOAD_FIXED_ARGS: [u32; 5] = [1, 0, 2, 0, 0];
/// 装载目标字段（`this+0x210`；事实①第 8 参）。
pub const LOAD_TARGET_FIELD: u32 = 0x210;
/// 装载请求容量（事实①：`Ordinal_578(buf,0x104,…)` 与解析同容量）。
pub const NAME_BUF_CAP: u32 = 0x104;
/// 失败弹窗形状（事实①失败支：`(0,0,0,4,1)`）。
pub const FAIL_POPUP_ARGS: [u32; 5] = [0, 0, 0, 4, 1];
/// 取串尺寸（事实①失败支：`FUN_6f090b00(0x200)`）。
pub const FAIL_GET_STR_SIZE: u32 = 0x200;
/// Credits 资源身份两路径（E-0212 串锚；事实①资源身份注记——credits=地图会话）。
pub const CREDITS_MAP_PATHS: [&str; 2] = [
    r"maps\campaign\WarcraftIIICredits.w3m",
    r"maps\campaign\BonusCredits.w3m",
];

// ─────────────────────────
// MM case5 行为序（FUN_6f2cdac0）
// ─────────────────────────

/// MM case5 行为序步骤记录（事实①逐站顺序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CreditsLaunchStep {
    /// 版本化名构造（`Ordinal_578(buf,0x104,"%s_V%d","CreditsFile",版本)`）。
    VersionedName,
    /// 名→路径解析（`FUN_6f02a420(buf2,0x104,0)`）。
    PathResolve,
    /// 通用装载请求（`FUN_6f2d8880` 9 参形；执行面不接线——形状级）。
    LoadRequest,
    /// 失败弹窗（取串 0x200＋`FUN_6f29e8f0(0,0,0,4,1)`）。
    FailPopup,
}

/// MM case5 行为序纯核（事实①逐站顺序）。
///
/// `load_ok`＝装载原语成败代理（原版失败支以解析/装载失败触发——具体判定
/// 位未逐句转录，本件以入参承载）；返值＝已执行步骤序（审计面）。
pub fn credits_launch_steps(load_ok: bool) -> Vec<CreditsLaunchStep> {
    let mut steps = vec![
        CreditsLaunchStep::VersionedName,
        CreditsLaunchStep::PathResolve,
    ];
    if load_ok {
        steps.push(CreditsLaunchStep::LoadRequest);
    } else {
        steps.push(CreditsLaunchStep::FailPopup);
    }
    steps
}

/// 版本化名构造纯核（事实①：`"%s_V%d"` 模板＋`"CreditsFile"` 基名）。
///
/// 返值＝模板应用后的名串（版本值为入参透传——`DAT_6fb592f0` 运行期值沿留）。
pub fn credits_versioned_name(version: u32) -> String {
    format!("{VERSIONED_NAME_BASE}_V{version}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 版本化名模板逐字（`%s_V%d`＋`CreditsFile`）。
    #[test]
    fn versioned_name_template() {
        assert_eq!(credits_versioned_name(0), "CreditsFile_V0");
        assert_eq!(credits_versioned_name(4), "CreditsFile_V4");
        assert_eq!(VERSIONED_NAME_FMT, "%s_V%d");
        assert_eq!(VERSIONED_NAME_BASE, "CreditsFile");
    }

    /// 行为序两支（装载成功→请求；失败→弹窗）＋定参段逐字。
    #[test]
    fn launch_step_branches() {
        assert_eq!(
            credits_launch_steps(true),
            vec![
                CreditsLaunchStep::VersionedName,
                CreditsLaunchStep::PathResolve,
                CreditsLaunchStep::LoadRequest,
            ]
        );
        assert_eq!(
            credits_launch_steps(false),
            vec![
                CreditsLaunchStep::VersionedName,
                CreditsLaunchStep::PathResolve,
                CreditsLaunchStep::FailPopup,
            ]
        );
        assert_eq!(LOAD_FIXED_ARGS, [1, 0, 2, 0, 0]);
        assert_eq!(FAIL_POPUP_ARGS, [0, 0, 0, 4, 1]);
        assert_eq!(LOAD_AUTHOR, "Blizzard");
        assert_eq!(NAME_BUF_CAP, 0x104);
        assert_eq!(FAIL_GET_STR_SIZE, 0x200);
    }

    /// 资源身份两路径（E-0212 串锚）＋锚常量与 E-0338 join 值。
    #[test]
    fn resource_identity_and_anchors() {
        assert_eq!(
            CREDITS_MAP_PATHS,
            [
                r"maps\campaign\WarcraftIIICredits.w3m",
                r"maps\campaign\BonusCredits.w3m"
            ]
        );
        assert_eq!(credits_launch_va::CASE5_BODY, 0x6f2c_dac0);
        assert_eq!(credits_launch_va::PATH_RESOLVE, 0x6f02_a420);
        assert_eq!(credits_launch_va::LOAD_FILL_BODY, 0x6f2d_8880);
        assert_eq!(credits_launch_va::LOAD_FORK_SITE, 0x6f2d_893a);
        assert_eq!(credits_launch_va::LOAD_DELIVERY_CODE, 0x14);
        assert_eq!(credits_launch_va::FAIL_POPUP, 0x6f29_e8f0);
        assert_eq!(credits_launch_va::VERSION_DAT, 0x6fb5_92f0);
        assert_eq!(credits_launch_va::AUTHOR_FIELD, 0x118);
        assert_eq!(LOAD_TARGET_FIELD, 0x210);
    }
}
