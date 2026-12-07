//! 选圈叠层池提交（E-0264 面①生命周期×E-0300 增补（SPLAT-EV）A 建站契约的消费衔接，
//! SELPOOL-W 2026-12-07；纯消费零 REA job、零 War3.exe）。
//!
//! # 证据契约（锚＝详情档；raw 回读 job e/f 两件）
//!
//! | 站 | 式 | 本层转录 |
//! |---|---|---|
//! | `FUN_6f637360` 生命周期建圈支（t3＋raw `out-20261117090503` 全文） | 三重门 `FUN_6f30e9a0()==0 ∧ [gameobj+0x29c] ∧ unit+0x48==−1`→`FUN_6f76d5f0(0)`（Dotted=0）→**unit+0x48=槽号**（raw `in_ECX[0x12]=iVar2`）→`FUN_6f02a260("ColorNeutral",0)`＋`FUN_6f76f510()` 首上色 | [`SelectionCirclePool::submit`]（幂等门＝关联在→不重建）＋[`SelectionCirclePool::sync_selection`] |
//! | `FUN_6f76d5f0` 建圈体（t7＋增补二 Q1④＋增补三 D＋e0313 增补 D；raw `out-20261117090822` 全文） | `(ecx=&{w,h}, edx=&pos, 栈 Dotted)`→分档 `FUN_6f703a70`→size=全对/origin=半对→`FUN_6f713250(file,&size,&origin,&pos,`**`imageType=1`**`)`；Dotted≠0→`FUN_6f73c830(柄,1)` | [`SelectionCirclePool::submit`]（class＝[`CLASS_SELECTION_CIRCLE`]；几何/位置＝[`CircleEntry`]；Dotted→bit8） |
//! | `FUN_6f713250` 建站（e0300 增补（SPLAT-EV）A 节；V7） | flags 时序 2→装纹理（败→bit0 未置返 −1、槽立复用）→\|1→索引体→位置 setter \|8 ⇒ **0xb** | [`FallbackRegistry::create_slot`]（既有，直接复用） |
//! | `FUN_6f76f510`→`FUN_6f73c7c0` 呈色（e0313 增补 B＋S8；raw 薄壳） | `[slot+0x48]=色` **零脏位**（SetImageColor 面＝`[ctx+0x2cc+handle×160+0x48]`） | [`SelectionCirclePool::recolor`]＋submit 首上色步 |
//! | `FUN_6f73c830` Dotted（S8＋e0313 增补 B） | bit8（0x100）置/清 **零脏位**（纹理变体在建站分档名内） | [`SelectionCirclePool::set_dotted`] |
//! | `FUN_6f736750` remove（增补十一 F.3） | 销毁纹理 `FUN_6f04f1a0`、清 bit0 | [`SelectionCirclePool::release`] |
//!
//! 句柄域＝显式关联表（引擎 unit+0x44 本地方／unit+0x48 生命周期／unit+0x278 目标圈三柄
//! 分域——t4/t6；产品映射登记）。隐藏与释放分治：**隐藏＝presenter 面**（
//! [`SelectionCircles`]）；引擎门败隐藏支 raw 无 `unit+0x48=−1` 写站→关联保留、槽不动
//! （渲染半边 [`FN_SHELL_HIDE`]→`FUN_6f73ddc0` 位义未取证＝任务记录 U-SP1）；**释放**＝
//! [`SelectionCirclePool::release`]（`FUN_6f736750` 已证站；析构链 U-SP2 不接）。
//!
//! # 未决边界（不造占位；全清单见任务记录 `.zcode/plans/worldrender-selpool-w-20261207.md`）
//!
//! - 关系色打包位序（`FUN_6f02a260` 四读打包 dword）沿留——[`RelationColors`] 显式输入，
//!   产品不猜打包；
//! - 纹理键未命中（[`SelectionCircleConfig::texture_path`] 返 `None`）＝引擎 `FUN_6f18afb0`
//!   返 0 不安装——不建槽、install 不被调（引擎该支名缓冲与 ca20 后果未定谳）；
//! - 每帧贴地站 `FUN_6f637730`（可走旗→`ImageWalkableZOffset`→恒高/位置 setter）不接——
//!   可走旗与逐帧位置无产品活源；走查器调用方归帧宿主窗；
//! - 生命周期重检支（选择门过 ∧ `vt+0x188()==0`→再上色＋隐藏）不落——vt+0x188 体未取证
//!   （U-SP3）。

use std::collections::BTreeMap;

use crate::game_input::selection::SelectionSnapshot;
use crate::render::selection_circle::{
    CircleColor, CircleEntry, CircleVariant, SelectionCircleConfig, SelectionCircles, ShowInput,
};
use crate::render::terrain_cliff_fallback::{
    FallbackObject, FallbackRegistry, TextureInstall, CLASS_SELECTION_CIRCLE, SLOT_DOTTED,
};

/// `FUN_6f76f510`（上色薄壳：`FUN_6f771060`＋[`FN_COLOR_SETTER`]；raw job f）。
pub const FN_COLOR_SHELL: u32 = 0x6f76_f510;
/// `FUN_6f73c7c0`（呈色：`[slot+0x48]=色`，零脏位；S8／e0313 增补 B）。
pub const FN_COLOR_SETTER: u32 = 0x6f73_c7c0;
/// `FUN_6f73c830`（Dotted 附加态：bit8 置/清，零脏位；S8）。
pub const FN_DOTTED_SETTER: u32 = 0x6f73_c830;
/// `FUN_6f76f910`（隐藏站薄壳：`FUN_6f771060`＋`FUN_6f73ddc0`——渲染半边位义未取证
/// ＝U-SP1；raw job f。生命周期门败支调用语境见 [`SelectionCirclePool`] 模块头）。
pub const FN_SHELL_HIDE: u32 = 0x6f76_f910;
/// `FUN_6f73ddc0`（隐藏渲染半边本体——**未取证**，仅锚位登记）。
pub const FN_HIDE_RENDER: u32 = 0x6f73_ddc0;

/// 关系色打包 dword 源（`FUN_6f02a260` 节键值序号 0..3 四读打包色 dword 出参面；
/// 增补二 Q3——**打包位序沿留**，显式输入不猜）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RelationColors {
    /// "ColorFriend" 打包色。
    pub friend: u32,
    /// "ColorNeutral"（首建上色目标，t3）。
    pub neutral: u32,
    /// "ColorEnemy" 打包色。
    pub enemy: u32,
}

impl RelationColors {
    /// 圈色→打包 dword（presenter 回退门已解析落位值）。
    pub fn pick(&self, color: CircleColor) -> u32 {
        match color {
            CircleColor::Friend => self.friend,
            CircleColor::Neutral => self.neutral,
            CircleColor::Enemy => self.enemy,
        }
    }
}

/// 选圈叠层池：unit→0xa0 槽号关联（class 1 提交面；引擎句柄域的产品映射——见模块头）。
#[derive(Debug, Clone, Default)]
pub struct SelectionCirclePool {
    unit_slots: BTreeMap<u32, usize>,
}

impl SelectionCirclePool {
    pub fn new() -> Self {
        Self::default()
    }

    /// unit 的槽号关联（引擎 unit+0x48 读域映射）。
    pub fn slot_of(&self, unit: u32) -> Option<usize> {
        self.unit_slots.get(&unit).copied()
    }

    /// 关联集（对账面）。
    pub fn units(&self) -> Vec<u32> {
        self.unit_slots.keys().copied().collect()
    }

    /// 建圈站提交（生命周期建圈支×建圈体×建站全契约——见模块头证据表）：
    /// 分档纹理键＝[`SelectionCircleConfig::texture_path`]（`tier`+Dotted 变体；键未命中
    /// →不建槽返 `None`、`install` 不被调）；几何/位置＝[`CircleEntry`]（size 全对/origin
    /// 半对）；`install`＝`FUN_6f73ca20` 显式输入闭包（`None`=装载败→建槽失败、槽立复用）。
    /// 成功→呈色（零脏位）＋Dotted bit8（零脏位）＋关联落位。
    pub fn submit(
        &mut self,
        registry: &mut FallbackRegistry,
        config: &SelectionCircleConfig,
        entry: &CircleEntry,
        colors: &RelationColors,
        install: &mut TextureInstall,
    ) -> Option<usize> {
        // 幂等位（引擎 unit+0x48==−1 门：关联在＝不重建；隐藏支保留关联的同镜像）。
        if self.unit_slots.contains_key(&entry.unit) {
            return None;
        }
        let dotted = entry.variant == CircleVariant::Dotted;
        let file = config.texture_path(entry.shape.tier, dotted)?;
        let idx = registry.create_slot(
            CLASS_SELECTION_CIRCLE,
            file,
            entry.geometry.size,
            entry.geometry.origin,
            entry.pos,
            install,
        )?;
        let slot = registry.slot_mut(idx)?;
        // 呈色（FUN_6f76f510→FUN_6f73c7c0：[slot+0x48]=色，零脏位——flags 不动）。
        slot.color = colors.pick(entry.color);
        // Dotted 附加态（FUN_6f73c830(柄,1)：bit8 置，零脏位）。
        if dotted {
            slot.flags |= SLOT_DOTTED;
        }
        self.unit_slots.insert(entry.unit, idx);
        Some(idx)
    }

    /// 选择域差分驱动（presenter [`SelectionCircles::sync_selection`] 后逐新在册单位
    /// 建槽；已关联单位跳过＝引擎 handle≠−1 门镜像——取消选择后关联保留，再选中不重建，
    /// U-SP1 渲染半边沿留）。
    pub fn sync_selection<'p>(
        &mut self,
        registry: &mut FallbackRegistry,
        circles: &mut SelectionCircles,
        snapshot: &SelectionSnapshot,
        input_for: impl Fn(u32) -> ShowInput<'p>,
        config: &SelectionCircleConfig,
        colors: &RelationColors,
        install: &mut TextureInstall,
    ) {
        circles.sync_selection(snapshot, input_for);
        for unit in circles.units() {
            if self.unit_slots.contains_key(&unit) {
                continue;
            }
            if let Some(entry) = circles.circle_of(unit) {
                self.submit(registry, config, &entry, colors, install);
            }
        }
    }

    /// 呈色站（`FUN_6f76f510`→`FUN_6f73c7c0` 面）：既有关联槽 `[slot+0x48]=color`，
    /// **零脏位**（flags 不动——S8）。无关联返 `false`。
    pub fn recolor(&self, registry: &mut FallbackRegistry, unit: u32, color: u32) -> bool {
        match self
            .unit_slots
            .get(&unit)
            .and_then(|&i| registry.slot_mut(i))
        {
            Some(slot) => {
                slot.color = color;
                true
            }
            None => false,
        }
    }

    /// Dotted 附加态站（`FUN_6f73c830(柄,flag)` 位义表）：bit8 置/清，**零脏位**；
    /// 纹理变体在建站分档名内（变体切换的纹理重装＝重建链域，不在本 op）。无关联返
    /// `false`（清臂引擎调用方未逐＝U-SP5，op 按已证位义落）。
    pub fn set_dotted(&self, registry: &mut FallbackRegistry, unit: u32, dotted: bool) -> bool {
        match self
            .unit_slots
            .get(&unit)
            .and_then(|&i| registry.slot_mut(i))
        {
            Some(slot) => {
                if dotted {
                    slot.flags |= SLOT_DOTTED;
                } else {
                    slot.flags &= !SLOT_DOTTED;
                }
                true
            }
            None => false,
        }
    }

    /// 释放（`FUN_6f736750` remove：销毁纹理、清 bit0——增补十一 F.3）＋关联删除；
    /// 槽立复用（bit0 空槽扫描）。无关联返 `None`。生命周期析构
    /// `FUN_6f67a100` 的槽侧链未定谳（U-SP2）——本 op 只接已证 remove 站。
    pub fn release(
        &mut self,
        registry: &mut FallbackRegistry,
        unit: u32,
    ) -> Option<FallbackObject> {
        let idx = self.unit_slots.remove(&unit)?;
        registry.remove(idx)
    }
}
