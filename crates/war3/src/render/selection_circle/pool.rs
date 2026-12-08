//! 选圈叠层池提交（E-0264 面①生命周期×E-0300 增补（SPLAT-EV）A 建站契约的消费衔接；
//! SELPOOL-W 2026-12-07 初版，SELVIS-EV 2026-12-07 接显隐/重检/释放定谳；纯消费零 REA
//! job、零 War3.exe）。
//!
//! # 证据契约（锚＝详情档；raw 回读 job e/f 两件；增补四 A–D）
//!
//! | 站 | 式 | 本层转录 |
//! |---|---|---|
//! | `FUN_6f637360` 生命周期（t3＋增补四 A 定谳；raw `out-20261117090503` 全文） | `param_1 &= [gameobj+0x29c]`→**建圈支**（三重门 `FUN_6f30e9a0()==0 ∧ 掩后选中 ∧ unit+0x48==−1`→`FUN_6f76d5f0(0)`（Dotted=0）→**unit+0x48=槽号**→`FUN_6f02a260("ColorNeutral",0)`＋`FUN_6f76f510()` 首上色）→**重检支**（`FUN_6f30e9a0()==0`→`vt+0x188()` 本机选表查询：掩后选中==0→隐藏（raw 无 `unit+0x48=−1` 写站）；掩后选中≠0 ∧ 查询==0→ColorNeutral 再上色＋显示；查询≠0→**零动作**） | [`SelectionCirclePool::submit`]（建圈支）＋[`SelectionCirclePool::sync_selection`]（重检/隐藏支）＋[`SelectionCirclePool::set_shown`] |
//! | `FUN_6f76f910`→`FUN_6f73ddc0` 按旗显隐（增补四 A；U-SP1 定谳） | ECX=柄/EDX=旗 spill→`FUN_6f73ddc0(ctx,柄,旗) ret 8`：旗≠0→`or [slot+4],2`；==0→`and [slot+4],~2`——**只动 bit1、零脏位、不写句柄**；native `ShowImage` 0x6f1f7e00＝`cmp 柄,−1` 守卫＋edx=flag | [`SelectionCirclePool::set_shown`] |
//! | `vt+0x188` 本机选表查询（增补四 C；U-SP3 定谳） | `FUN_6f66e9c0`＝`FUN_6f1c3330([0x6fbe4238],本机槽)`→记录`+0x34`→`FUN_6f272c50`（'glab' tag＋非隐藏门＋链表成员判定）；命中＝表内含该单位 | [`SelectionCirclePool::sync_selection`] 的 `membership_for` 显式输入（**不由快照代填**） |
//! | `FUN_6f76d5f0` 建圈体（t7＋增补二 Q1④＋增补三 D＋e0313 增补 D；raw `out-20261117090822` 全文） | `(ecx=&{w,h}, edx=&pos, 栈 Dotted)`→分档 `FUN_6f703a70`→size=全对/origin=半对→`FUN_6f713250(file,&size,&origin,&pos,`**`imageType=1`**`)`；Dotted≠0→`FUN_6f73c830(柄,1)` | [`SelectionCirclePool::submit`]（class＝[`CLASS_SELECTION_CIRCLE`]；几何/位置＝[`CircleEntry`]；Dotted→bit8） |
//! | `FUN_6f713250` 建站（e0300 增补（SPLAT-EV）A 节；V7） | flags 时序 2→装纹理（败→bit0 未置返 −1、槽立复用）→\|1→索引体→位置 setter \|8 ⇒ **0xb** | [`FallbackRegistry::create_slot`]（既有，直接复用） |
//! | `FUN_6f76f510`→`FUN_6f73c7c0` 呈色（e0313 增补 B＋S8；raw 薄壳） | `[slot+0x48]=色` **零脏位**（SetImageColor 面＝`[ctx+0x2cc+handle×160+0x48]`） | [`SelectionCirclePool::recolor`]＋submit 首上色步 |
//! | `FUN_6f73c830` Dotted（S8＋e0313 增补 B） | bit8（0x100）置/清 **零脏位**（纹理变体在建站分档名内） | [`SelectionCirclePool::set_dotted`] |
//! | `FUN_6f637730` 每帧站（增补三 B 全形＋raw 体逐句复钉） | 双柄 `+0x44/+0x48` 均 −1→退→`vt+0xe0`（[`FN_WALK_QUERY`]：pos `unit+0x284..0x28c`、可走旗 `(unit+0x280>>1)&1`）→旗≠0→GEAR `ImageWalkableZOffset`、否则 0.0→逐柄：`[unit+0x4c]==0`→[`FN_CONST_HEIGHT_SHELL`]（ECX=柄/EDX=旗/值＝zOff）→[`FN_CONST_HEIGHT_SETTER`]（bit4=旗、`[+8]`=值、`\|8`）；接管→跳恒高写；随后**无条件**[`FN_POSITION_SHELL`]（vec3、`\|8`） | [`SelectionCirclePool::refresh_frame`] |
//! | `FUN_6f736750` remove（增补十一 F.3＋增补四 B 释放站定谳） | 销毁纹理 `FUN_6f04f1a0`、清 bit0；槽释放站＝基类析构 `FUN_6f637140`（`+0x44/+0x48≠−1`→`FUN_6f76eff0`→`FUN_6f736750`）；`FUN_6f67a100`＝三圈**重定标**（vt+0x1c4 尺度＋GEAR('AllyOffset')×'ScaleFactor'＋尺度），**非释放** | [`SelectionCirclePool::release`] |
//!
//! 句柄域＝显式关联表（引擎 unit+0x44 本地方／unit+0x48 生命周期／unit+0x278 目标圈三柄
//! 分域——t4/t6；产品映射登记）。取消选择／再选中分治：**取消＝只清槽 bit1**（
//! [`SelectionCirclePool::set_shown`]，关联与槽号保留）；**再选中＝重检支**——`membership_for`
//! 未命中才 ColorNeutral 再上色＋置 bit1，命中零动作（bit1 维持现值）；**释放**＝
//! [`SelectionCirclePool::release`]（`FUN_6f736750` 已证站）。
//!
//! # 未决边界（不造占位；全清单见任务记录 `.zcode/plans/worldrender-selvis-ev-20261207.md`）
//!
//! - 关系色打包位序（`FUN_6f02a260` 四读打包 dword）沿留——[`RelationColors`] 显式输入；
//!   建圈/重检支只消费 `neutral`（ColorNeutral 定谳），关系色属三圈管理器
//!   `FUN_6f67a2e0` 轨道；
//! - 纹理键未命中（[`SelectionCircleConfig::texture_path`] 返 `None`）＝引擎 `FUN_6f18afb0`
//!   返 0 不安装——不建槽、install 不被调（引擎该支名缓冲与 ca20 后果未定谳）；
//! - 每帧站 [`SelectionCirclePool::refresh_frame`] 已接（`FUN_6f637730` 全站序）：产品单关联槽
//!   ＝`unit+0x48` 生命周期柄镜像；引擎同帧还刷 `unit+0x44` 本地方柄（第二原版句柄）——产品
//!   无该柄独立槽，缺口登记任务记录（`.zcode/plans/worldrender-selrefresh-20261207.md`）；
//! - `vt+0xe0`（[`FN_WALK_QUERY`]：pos `unit+0x284..0x28c`、可走旗 `(unit+0x280>>1)&1`）与
//!   接管旗 `unit+0x4c` 无产品活源——[`FrameRefreshInput`] 显式输入，宿主接线与验收向量见
//!   任务记录；恒高（`ImageWalkableZOffset`／0）只进 `slot.const_height`，class 1 的 3.0 顶点
//!   抬升由填充体另加（两域不合并）；`unit+0x4c` 清零站归属沿留（增补四 G.R1）；
//! - `membership_for` 的**数据源**未接——本机选表（`[0x6fbe4238]` 记录`+0x34` 'glab' 链）
//!   无产品活源；调用方须显式提供，快照当前选中**不得**代填（同帧表写读滞后）；
//! - 释放的**调用边**未接——基类析构 `FUN_6f637140`（E8 10 站）在产品侧无已证入口；
//!   本 op 只提供已证 remove 站，不得以取消选择代替析构；
//! - `FUN_6f73ddc0` 内层重检支无 `−1` 守卫（建圈败 OOB 边界面产品不镜像，增补四 F.V3）；
//! - `set_dotted` 清臂调用方未逐（U-SP5 原样）。

use std::collections::{BTreeMap, BTreeSet};

use crate::game_input::selection::SelectionSnapshot;
use crate::render::selection_circle::{
    CircleColor, CircleEntry, CircleVariant, SelectionCircleConfig, SelectionCircles, ShowInput,
};
use crate::render::terrain_cliff_fallback::{
    FallbackObject, FallbackRegistry, TextureInstall, CLASS_SELECTION_CIRCLE, SLOT_ACTIVE,
    SLOT_DOTTED, SLOT_SHOWN,
};

pub use crate::render::terrain_cliff_fallback::{
    FN_CONST_HEIGHT_SETTER, FN_CONST_HEIGHT_SHELL, FN_POSITION_SHELL,
};

/// `FUN_6f637730`（CUnit 每帧选圈刷新站；增补三 B 全形＋raw 体复钉）。
pub const FN_PER_FRAME_REFRESH: u32 = 0x6f63_7730;
/// `FUN_6f666ce0`（CUnit vt+0xe0 位置/可走旗查询；增补四 D 槽位勘误——旧「FUN_6f66ea60」
/// 读法废：该址＝`+0x5c&0x10000` 布尔门）。
pub const FN_WALK_QUERY: u32 = 0x6f66_6ce0;

/// `FUN_6f76f510`（上色薄壳：`FUN_6f771060`＋[`FN_COLOR_SETTER`]；raw job f）。
pub const FN_COLOR_SHELL: u32 = 0x6f76_f510;
/// `FUN_6f73c7c0`（呈色：`[slot+0x48]=色`，零脏位；S8／e0313 增补 B）。
pub const FN_COLOR_SETTER: u32 = 0x6f73_c7c0;
/// `FUN_6f73c830`（Dotted 附加态：bit8 置/清，零脏位；S8）。
pub const FN_DOTTED_SETTER: u32 = 0x6f73_c830;
/// `FUN_6f76f910`（显隐薄壳：ECX=柄/EDX=旗 spill→`FUN_6f73ddc0`；增补四 A 定谳——命名沿
/// 旧（隐藏站入口），实为按旗显隐）。
pub const FN_SHELL_HIDE: u32 = 0x6f76_f910;
/// `FUN_6f73ddc0`（显隐设体：旗≠0→`or [slot+4],2` 置 bit1；==0→`and ~2` 清；零脏位）。
pub const FN_HIDE_RENDER: u32 = 0x6f73_ddc0;
/// `FUN_6f1f7e00`（native `ShowImage`：`cmp ecx,−1` 守卫＋edx=flag 尾跳——无效柄零动作；
/// 极性与 bit1 同构，增补四 A）。
pub const FN_SHOW_IMAGE: u32 = 0x6f1f_7e00;
/// `FUN_6f66e9c0`（CUnit vt+0x188 本机选表查询：`[0x6fbe4238]` 本机槽→记录`+0x34`→
/// `FUN_6f272c50` 'glab' 链表成员判定；增补四 C）。
pub const FN_SLOT_MEMBERSHIP: u32 = 0x6f66_e9c0;
/// `FUN_6f637140`（CUnit 基类析构＝槽释放站：`+0x44/+0x48≠−1`→[`FN_REMOVE_SHELL`]→
/// `FUN_6f736750`；增补四 B）。
pub const FN_BASE_DTOR: u32 = 0x6f63_7140;
/// `FUN_6f76eff0`（replace 薄壳：析构/重定标共产，内调 remove；增补四 B）。
pub const FN_REMOVE_SHELL: u32 = 0x6f76_eff0;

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

/// `FUN_6f637730` 每帧显式输入（产品无 unit 内存活源——字段读域见模块头；`vt+0xe0`
/// 出参 pos＝`unit+0x284/+0x288/+0x28c`、可走旗＝`(unit+0x280>>1)&1`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameRefreshInput {
    /// 可走旗（`[ebp-4]`；同时作恒高 setter 的旗值 EDX）。
    pub walkable: bool,
    /// 缓存渲染位置 vec3。
    pub pos: [f32; 3],
    /// 脉冲恒高接管旗 `unit+0x4c≠0`（≠0→跳过恒高写，位置照写）。
    pub pulse_takeover_4c: bool,
}

/// [`SelectionCirclePool::refresh_frame`] 写入结果（宿主/测试对账面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameRefresh {
    /// 恒高 setter 是否执行（`unit+0x4c==0` 且槽有效）。
    pub const_height_written: bool,
    /// 写入的恒高值（`walkable ? ImageWalkableZOffset : 0.0`）；未写＝`None`。
    pub z_offset: Option<f32>,
    /// 位置 setter 是否执行（槽有效即执行，无条件）。
    pub position_written: bool,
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
    /// 成功→首上色＝ColorNeutral（t3/增补四 A 定谳：`FUN_6f02a260("ColorNeutral")`；
    /// 关系色属三圈管理器轨道）＋Dotted bit8（零脏位）＋关联落位。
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
        // 建圈支首上色＝ColorNeutral（FUN_6f02a260("ColorNeutral",0)＋FUN_6f76f510；
        // [slot+0x48]=色，零脏位——flags 不动）。
        slot.color = colors.neutral;
        // Dotted 附加态（FUN_6f73c830(柄,1)：bit8 置，零脏位）。
        if dotted {
            slot.flags |= SLOT_DOTTED;
        }
        self.unit_slots.insert(entry.unit, idx);
        Some(idx)
    }

    /// 选择域差分驱动（引擎 `FUN_6f637360` 逐单位全式：建圈支→重检/隐藏支）：
    /// ① presenter [`SelectionCircles::sync_selection`] 后逐新在册单位建槽（关联在＝
    /// `unit+0x48≠−1` 幂等位，不重建）；② 逐「关联 ∪ 本帧成员」单位跑重检/隐藏支：
    /// `FUN_6f30e9a0()≠0` 整支跳过；有效选中＝成员 ∧ `[gameobj+0x29c]`（原版 `param_1` 掩
    /// `+0x29c` 后同判定）；无效选中→[`Self::set_shown`]`(unit,false)`（只清 bit1，关联与
    /// 槽号保留）；有效选中 ∧ 关联在 ∧ `membership_for(unit)==false`→ColorNeutral 再上色＋
    /// `set_shown(true)`；查询命中→**零动作**（bit1 维持现值）。
    ///
    /// `membership_for`＝`vt+0x188` 本机选表查询（[`FN_SLOT_MEMBERSHIP`]）的显式输入，`true`
    /// ＝表内命中；**不得**用 [`SelectionSnapshot`] 当前选中代填（同帧表写读滞后）。门读数来自
    /// 逐单位 [`ShowInput`]，`input_for` 须能回答任何带圈单位（门为帧级读数，隐藏路径不用其余
    /// 字段）。
    pub fn sync_selection<'p>(
        &mut self,
        registry: &mut FallbackRegistry,
        circles: &mut SelectionCircles,
        snapshot: &SelectionSnapshot,
        input_for: impl Fn(u32) -> ShowInput<'p>,
        membership_for: impl Fn(u32) -> bool,
        config: &SelectionCircleConfig,
        colors: &RelationColors,
        install: &mut TextureInstall,
    ) {
        circles.sync_selection(snapshot, &input_for);
        for unit in circles.units() {
            if self.unit_slots.contains_key(&unit) {
                continue;
            }
            if let Some(entry) = circles.circle_of(unit) {
                self.submit(registry, config, &entry, colors, install);
            }
        }

        let members: BTreeSet<u32> = snapshot.members().iter().map(|m| m.0).collect();
        let mut units: BTreeSet<u32> = self.unit_slots.keys().copied().collect();
        units.extend(members.iter().copied());
        for unit in units {
            let input = input_for(unit);
            if !input.gate_30e9a0_zero {
                continue;
            }
            let selected = members.contains(&unit) && input.gate_29c;
            if !selected {
                self.set_shown(registry, unit, false);
            } else if self.unit_slots.contains_key(&unit) && !membership_for(unit) {
                self.recolor(registry, unit, colors.neutral);
                self.set_shown(registry, unit, true);
            }
        }
    }

    /// 每帧刷新站（`FUN_6f637730` 全站序——见模块头证据表）：关联槽即引擎 `unit+0x48`
    /// 生命周期柄镜像；无关联＝双柄均 −1 门（返 `None`）。悬空关联（槽已移除）→摘关联返
    /// `None`（引擎直址 OOB 边界面产品不镜像——同 [`Self::set_shown`] 边界口径）。
    /// ① 可走旗≠0→zOff＝`ImageWalkableZOffset`（config 生效档），否则 0.0；
    /// ② `unit+0x4c==0`（脉冲未接管）→恒高 setter（旗＝可走旗、值＝zOff、`|8`）；
    /// ③ 位置 setter **无条件**（vec3、`|8`）。
    pub fn refresh_frame(
        &mut self,
        registry: &mut FallbackRegistry,
        config: &SelectionCircleConfig,
        unit: u32,
        input: &FrameRefreshInput,
    ) -> Option<FrameRefresh> {
        let idx = *self.unit_slots.get(&unit)?;
        if registry.slot(idx).is_none() {
            self.unit_slots.remove(&unit);
            return None;
        }
        let z_offset = if input.walkable {
            config.image_walkable_z_offset
        } else {
            0.0
        };
        let const_height_written = if input.pulse_takeover_4c {
            false
        } else {
            registry.set_constant_height(idx, input.walkable, z_offset)
        };
        let position_written = registry.set_position(idx, input.pos);
        Some(FrameRefresh {
            const_height_written,
            z_offset: const_height_written.then_some(z_offset),
            position_written,
        })
    }

    /// 显隐站（`FUN_6f76f910`→`FUN_6f73ddc0(柄,旗)` 定谳，增补四 A）：旗≠0→置 bit1
    /// （[`SLOT_SHOWN`]）、旗==0→清 bit1——**只动 bit1、零脏位、不写句柄**；native
    /// `ShowImage`([`FN_SHOW_IMAGE`]) 的 `cmp −1` 守卫＝无效柄零动作镜像。未关联返 `false`；
    /// 关联槽已失效（缺号/bit0 清）→摘悬空关联返 `false`（无写入）。
    pub fn set_shown(&mut self, registry: &mut FallbackRegistry, unit: u32, shown: bool) -> bool {
        let Some(idx) = self.unit_slots.get(&unit).copied() else {
            return false;
        };
        match registry.slot_mut(idx) {
            Some(slot) if slot.flags & SLOT_ACTIVE != 0 => {
                if shown {
                    slot.flags |= SLOT_SHOWN;
                } else {
                    slot.flags &= !SLOT_SHOWN;
                }
                true
            }
            _ => {
                self.unit_slots.remove(&unit);
                false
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

    /// 释放（`FUN_6f736750` remove：销毁纹理、清 bit0——增补十一 F.3；槽释放站＝基类析构
    /// [`FN_BASE_DTOR`]→[`FN_REMOVE_SHELL`]→remove，增补四 B 定谳）＋关联删除；槽立复用
    /// （bit0 空槽扫描）。无关联返 `None`。`FUN_6f67a100` 是三圈**重定标**、非释放（旧读
    /// 勘误）——本 op 只接已证 remove 站；析构调用边未接见模块头。
    pub fn release(
        &mut self,
        registry: &mut FallbackRegistry,
        unit: u32,
    ) -> Option<FallbackObject> {
        let idx = self.unit_slots.remove(&unit)?;
        registry.remove(idx)
    }
}
