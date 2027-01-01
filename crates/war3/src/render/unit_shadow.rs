//! 单位影子域（E-0264 面④ 消费；纯消费零新取证）。
//!
//! 可执行转录（e0264.md 面④/摘要 t19..t26）：
//! - **偏好施加体 `FUN_6f76f6c0` 双支字节钉死**：`or dword [eax+0x970],
//!   0x100` / `and dword [eax+0x970], 0xfffffeff`——**unitshadows 偏好=
//!   渲染 ctx+0x970 位 0x100 set/clear**（与 E-0259 雾脏位 0x200 分位
//!   同构）；
//! - 影印链：`FUN_6f713920`（E-0249 贴印体）唯一 caller=`FUN_6f713b20`
//!   （装载+驱动）callers 恰 3（decor `FUN_6f74e420`/clear 薄包装
//!   `FUN_6f75abb0`/世界渲染带 `FUN_6f76d720`）；
//! - **单位侧影源 `FUN_6f64c1e0`**：影态 `unit+0x25c`（-4/-1 关、
//!   **-3=结构影已撤印、-2=结构影已贴印**、>=0 影柄）+`unit+0x260` 第二影柄；
//!   清除支/显示支（影名＝外观定义表 `FUN_6f327020` 键 **`'shadow'`@0x6f98a958**→节点
//!   **`+0x4c`**，查表未命中返 0——E-0264 增补节 ⑩；变体选择域＝该节点字段本身，查表
//!   本体 E-0333 H21）；影态
//!   状态机 `FUN_6f67c700`（+0x264 可见参数）/`FUN_6f67c650`（+0x270/
//!   +0x274 对）；
//! - 叠层域复位体 `FUN_6f67f060`（+0x25c=-1/+0x260=-1 等——
//!   [`ShadowLifecycle::reset`] 域表）；
//! - 影名前缀串 'ReplaceableTextures\Shadows\'@0x6fa5919c（xrefs 恰 2）；
//! - UberSplat 地面叠层句柄 `unit+0x2d0`（`FUN_6f65a0f0` 门序——E-0264 增补节 ⑦，
//!   见 [`ubersplat`]）。
//!
//! 未闭边界（结构化，不猜不吞）：
//! - 叠层对象系统 `FUN_6f713250`/贴印几何=render 装载域（同选圈）；
//! - 两角点 `FUN_6f339400/6f339470` 几何=呈现另刀；本模块=**状态域+偏好位域**；
//! - 外观定义字段的值（shadow／uberSplat／scaleFactor）一律显式输入（查表本体
//!   `FUN_6f327020`＝E-0333 H21，不在本线实现）。

pub mod ubersplat;

use crate::game_input::unit_ack::flags5c_gate;
use crate::world_runtime::unit_attrs::unit_flags_5c::ROOTED;

// ===== 常量锚（E-0264 面④ 摘要 t19..t24） =====

/// 偏好施加体（FUN_6f76f6c0：双支 or/and——prefs 0xe unitshadows 宿主）。
pub const FN_PREF_APPLY: u32 = 0x6f76_f6c0;
/// 渲染 ctx 影子位域（+0x970 bit 0x100——与雾脏位 0x200 分位同构）。
pub const CTX_SHADOW_FLAGS_SLOT: u32 = 0x970;
/// unitshadows 位。
pub const CTX_UNIT_SHADOWS_BIT: u32 = 0x100;
/// 单位侧影源（FUN_6f64c1e0：死亡处理器 (0,0) 清除步同体）。
pub const FN_UNIT_SHADOW_SOURCE: u32 = 0x6f64_c1e0;
/// 影名读（FUN_6f326210：ecx=外观定义配置——`FUN_6f327020(edx='shadow'@0x6f98a958)` 查表未命中
/// 返 0、命中取 `[node+0x4c]`；E-0264 增补节 ⑩ 定谳。旧注「配置对象()+0x4c」的「配置对象」
/// 实为外观定义查表的命中节点）。
pub const FN_SHADOW_NAME_OF_CONFIG: u32 = 0x6f32_6210;
/// 外观定义键串 'shadow'@0x6f98a958（与 'portraitModelPath'／'uberSplat'／'scaleFactor' 同表族）。
pub const STR_APPEARANCE_SHADOW: u32 = 0x6f98_a958;
/// 外观定义节点字段 `[node+0x4c]`（影名变体；同表族：+0x38 portraitModelPath／+0x48 uberSplat／
/// +0x54 scaleFactor）。
pub const APPEARANCE_FIELD_SHADOW_NAME: u32 = 0x4c;
/// 影印链装载驱动（FUN_6f713b20；贴印体 FUN_6f713920 唯一 caller）。
pub const FN_STAMP_DRIVER: u32 = 0x6f71_3b20;
/// 叠层域复位体（FUN_6f67f060）。
pub const FN_DOMAIN_RESET: u32 = 0x6f67_f060;
/// 影名前缀串（'ReplaceableTextures\Shadows\'@0x6fa5919c）。
pub const STR_SHADOW_PREFIX: u32 = 0x6fa5_919c;

/// 影态（unit+0x25c 域——FUN_6f64c1e0 语义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShadowState {
    /// -4（FUN_6f678150 setter 域——特例关态）。
    OffNeg4,
    /// -1（域复位体缺省=无影）。
    OffNeg1,
    /// -2（结构影贴印后的哨兵）。
    HiddenKeep,
    /// -3（结构影已因隐藏撤印）。
    StructureHidden,
    /// >=0（影叠层柄）。
    Handle(i32),
}

impl ShadowState {
    /// 从 unit+0x25c 原值解析。
    pub fn from_raw(raw: i32) -> Self {
        match raw {
            -4 => ShadowState::OffNeg4,
            -1 => ShadowState::OffNeg1,
            -3 => ShadowState::StructureHidden,
            -2 => ShadowState::HiddenKeep,
            h if h >= 0 => ShadowState::Handle(h),
            // 其余负值=域外（引擎无此写方面——结构化保守归 OffNeg1）。
            _ => ShadowState::OffNeg1,
        }
    }

    /// 回写原值。
    pub fn to_raw(self) -> i32 {
        match self {
            ShadowState::OffNeg4 => -4,
            ShadowState::OffNeg1 => -1,
            ShadowState::HiddenKeep => -2,
            ShadowState::StructureHidden => -3,
            ShadowState::Handle(h) => h,
        }
    }
}

/// 单位影子生命周期（+0x25c 主影/+0x260 第二影——FUN_6f64c1e0 域对）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShadowLifecycle {
    /// unit+0x25c 主影态。
    pub primary: ShadowState,
    /// unit+0x260 第二影柄（-1=无；显示支交换角点写位）。
    pub secondary_handle: i32,
    /// unit+0x264 可见参数（FUN_6f67c700）。
    pub visible: bool,
}

/// A call to the structure stamp driver `6f76d720`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructureShadowOp<'a> {
    pub name: &'a str,
    pub show: bool,
}

impl Default for ShadowLifecycle {
    fn default() -> Self {
        Self::reset()
    }
}

impl ShadowLifecycle {
    /// 叠层域复位（FUN_6f67f060 域表：+0x25c=-1/+0x260=-1——影域两槽）。
    pub fn reset() -> Self {
        ShadowLifecycle {
            primary: ShadowState::OffNeg1,
            secondary_handle: -1,
            visible: true,
        }
    }

    /// 清除支（FUN_6f64c1e0 param_1==0：-2→`FUN_6f3265c0()`+世界渲染带
    /// 清；>=0→释放；+0x260>=0→释放+=-1）——产品=态归零记录。
    pub fn clear(&mut self) {
        self.primary = ShadowState::OffNeg1;
        if self.secondary_handle >= 0 {
            self.secondary_handle = -1;
        }
    }

    /// 结构影已贴印（FUN_6f64c1e0 特例支：影态=-2 哨兵写）。
    pub fn hide_keep(&mut self) {
        self.primary = ShadowState::HiddenKeep;
    }

    /// Structure branch of `6f64c1e0(1, type)`. The live Aroo lookup is a caller input.
    pub fn show_structure<'a>(
        &mut self,
        flags_5c: u32,
        live_aroo: bool,
        name: Option<&'a str>,
    ) -> Option<StructureShadowOp<'a>> {
        if !flags5c_gate(flags_5c, 1) || (live_aroo && flags_5c & ROOTED == 0) {
            return None;
        }
        let name = name.filter(|name| !name.is_empty())?;
        self.hide_keep();
        Some(StructureShadowOp { name, show: true })
    }

    /// Structure branch of `6f64c1e0(0, type)`. Only -2 issues a removal stamp.
    pub fn clear_structure<'a>(&mut self, name: Option<&'a str>) -> Option<StructureShadowOp<'a>> {
        let stamped = self.primary == ShadowState::HiddenKeep;
        self.clear();
        name.filter(|name| stamped && !name.is_empty())
            .map(|name| StructureShadowOp { name, show: false })
    }

    /// Structure sentinel arms of `6f67c700`. The -3 show arm writes -2 after
    /// invoking the display branch, even if that branch issues no structure stamp.
    pub fn set_structure_visible<'a>(
        &mut self,
        show: bool,
        flags_5c: u32,
        live_aroo: bool,
        name: Option<&'a str>,
    ) -> Option<StructureShadowOp<'a>> {
        self.visible = show;
        match (self.primary, show) {
            (ShadowState::HiddenKeep, false) => {
                let op = self.clear_structure(name);
                self.primary = ShadowState::StructureHidden;
                op
            }
            (ShadowState::StructureHidden, true) => {
                let op = self.show_structure(flags_5c, live_aroo, name);
                self.hide_keep();
                op
            }
            _ => None,
        }
    }
}

/// unitshadows 偏好施加（FUN_6f76f6c0 双支：enabled→`flags | 0x100`；
/// else→`flags & !0x100`——字节钉 `81 8f 70 09 00 00 00 00 01 00` /
/// `81 a0 70 09 00 00 ff fe ff ff`）。
pub fn apply_unitshadows_pref(ctx_flags: u32, enabled: bool) -> u32 {
    if enabled {
        ctx_flags | CTX_UNIT_SHADOWS_BIT
    } else {
        ctx_flags & !CTX_UNIT_SHADOWS_BIT
    }
}
