//! 选圈呈现生命周期（E-0264 面① 消费，2026-11-18；E-0264 增补节 ②⑤⑧⑨ 消费，2026-12-06；
//! 增补二 Q1/Q2＋增补三 D 建站几何/资源适配消费，2026-12-07）。
//!
//! 可执行转录（e0264.md 面①/摘要 t1..t10＋增补节 UPRES-EV）：生命周期 FUN_6f637360（三重
//! 门→建圈→`FUN_6f02a260("ColorNeutral")` 上色）×建圈体 FUN_6f76d5f0（**Dotted 实参=!本地
//! 玩家**——三圈管理器 FUN_6f67a2e0 钉）×形状锚 FUN_6f703a70（`max(scaleX,scaleY)` 对
//! Profile 阈值**阈值 > max 即档**→键 `Size%02d`/`Texture{Dotted}%02d`）×隐藏 FUN_6f76f910；
//! 消费面=E-0262 选择域快照差分（[`SelectionCircles::sync_selection`]）。
//!
//! **建站实参勘正接入（增补三 D，2026-12-07）**：FUN_6f76d5f0 的尺寸对实参＝**全 {w,h}**——
//! 分档输入与 size 输出都用全对，`0.5`（`[0x6f950d88]`，字节钉 0x6f76d617/d61b）只进
//! origin 对（0x6f76d671/d685 以原值覆写＝size）；位置＝edx 传入的 **&pos vec3**（旧「ctx」
//! 读法废）。见 [`CircleGeometry`]。
//!
//! 子模块：
//! - [`config`]：`UI\MiscData.txt` 生效档 `[SelectionCircle]` 资源适配（增补二 Q2——
//!   档值/纹理路径/GEAR 文档源＝E-0130 生效链显式读数）；
//! - [`radius`]：半径乘链＝`f32((GEAR·外观定义['scaleFactor'].+0x54)×2)`（增补节 ②）；
//! - [`tiers`]：分档链全式（增补节 ⑨——档值与纹理名＝Profile 文档显式输入）；
//! - [`state_wrap`]：态值包装 `FUN_6f6a0b10` 调用序＋CUnit vt+0x88 包装（增补节 ⑤）；
//! - [`anchors`]：Tokenizer 虚表／SelectionCircle 串普查／CUnit vt 呈现域槽位勘误（增补节 ⑧⑤）；
//! - [`pool`]：选圈类槽向共享叠层池（0xa0）的建站提交面（生命周期建圈支×建圈体×建站
//!   全契约衔接——SELPOOL-W 2026-12-07；隐藏/释放分治与未决边界见该模块头）。
//!
//! 未闭边界（结构化，不猜不吞）：
//! - GEAR 偏好双域现值＝运行期沿留（[`config`] 只承载 Profile 文档源；配方在档归他机）；
//! - 每帧贴地站 FUN_6f637730 已按增补三 B 全站序接 [`pool::SelectionCirclePool::refresh_frame`]
//!   （可走旗→`ImageWalkableZOffset`→恒高/位置 setter）；可走旗/位置/接管旗无产品活源＝显式
//!   输入 [`pool::FrameRefreshInput`]（宿主接线与验收向量见任务记录）；`unit+0x44` 第二原版
//!   句柄无独立槽＝缺口登记；可走旗查询真体＝`FUN_6f666ce0`（增补四 D 勘误，旧
//!   `FUN_6f66ea60` 读法废）；偏移值由 [`config`] 承载；
//! - 屏上发射（0xa0 叠层顶点流/绘制序）＝SPLAT-W2/frame3d 域；选圈类槽向共享叠层池的
//!   建站提交＝[`pool`]（SELPOOL-W；显隐 bit1／重检支／释放站已按 E-0264 增补四
//!   （SELVIS-EV）接通——见该模块头）；
//! - 外观定义字段的值（scaleFactor／uberSplat／shadow）一律显式输入——查表本体
//!   `FUN_6f327020`＝E-0333 H21，不在此实现；
//! - 叠层装载 FUN_6f713250/FUN_6f6fe6d0 纹理读面=render 装载域（另刀）；
//! - 顶点色施加（未决③）；玩家→TeamColor 索引解析站与消费链见
//!   [`crate::render::team_colors::player_index`]（未决④，E-0264 增补节）；
//! - SelectionCircle 串 45 站的逐站语义沿留未逐（普查锚见 [`anchors`]）；
//! - 目标指示环 FUN_6f3634f0 8 槽族=另刀。

use crate::game_input::selection::SelectionSnapshot;
use std::collections::BTreeMap;

pub mod anchors;
pub mod config;
pub mod pool;
pub mod radius;
pub mod state_wrap;
pub mod tiers;

pub use config::SelectionCircleConfig;
pub use pool::{FrameRefresh, FrameRefreshInput, RelationColors, SelectionCirclePool};
pub use tiers::ShapeProfile;

// ===== 常量锚（E-0264 面① 摘要 t1..t8） =====

/// 选圈生命周期体（FUN_6f637360：门→建圈→Neutral 上色→unit+0x48）。
pub const FN_LIFECYCLE: u32 = 0x6f63_7360;
/// 三圈管理器（FUN_6f67a2e0：unit+0x44 本地/unit+0x278 非本地；Dotted=!
/// 本地玩家；ColorFriend→ColorNeutral 回退 unit+0x18&1 门）。
pub const FN_CIRCLE_MANAGER: u32 = 0x6f67_a2e0;
/// 建圈体（FUN_6f76d5f0：半尺寸×2 组→形状锚→叠层系统 FUN_6f713250）。
pub const FN_CIRCLE_BUILD: u32 = 0x6f76_d5f0;
/// 形状锚（FUN_6f703a70：max→档数→`Size%02d`/`Texture%s%02d` 键——全式见 [`tiers`]）。
pub const FN_SHAPE_ANCHOR: u32 = 0x6f70_3a70;
/// 显隐站（FUN_6f76f910→FUN_6f73ddc0：旗≠0 置 bit1／==0 清 bit1，零脏位——E-0264
/// 增补四 A 定谳；callers 九站含 vt+0x80 体）。
pub const FN_CIRCLE_HIDE: u32 = 0x6f76_f910;
/// 三圈**重定标**（FUN_6f67a100：+0x44/+0x48 用 vt+0x1c4 尺度、+0x278 用
/// GEAR('AllyOffset')×('ScaleFactor')＋尺度——增补四 B 定谳，**非释放**；vt+0x88 包装尾调
/// 实参 −1 见 [`state_wrap`]）。槽释放站＝基类析构 FUN_6f637140→FUN_6f76eff0→FUN_6f736750。
pub const FN_CIRCLE_FREE: u32 = 0x6f67_a100;
/// CUnit vtable（呈现域槽表见 [`anchors::CUNIT_VT_PRESENTATION_SLOTS`]）。**槽位勘误**（E-0264
/// 增补节 ⑤）：vt+0x88＝`FUN_6f653150`（态值包装），vt+0x8c＝`FUN_6f67bb90`（真态设体）——
/// E-0264 t1 旧记「+0x8c=FUN_653150」读错一位。
pub const VT_CUNIT: u32 = 0x6fa4_a704;
/// 圈柄槽：unit+0x44（本地方）。
pub const SLOT_LOCAL_44: u32 = 0x44;
/// 圈柄槽：unit+0x48（生命周期写位）。
pub const SLOT_LIFECYCLE_48: u32 = 0x48;
/// 圈柄槽：unit+0x278（非本地目标圈）。
pub const SLOT_TARGET_278: u32 = 0x278;

/// 圈变体（建圈实参位：Plain=本地/Dotted=非本地——探针/管理器钉值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircleVariant {
    /// 本地玩家选中圈。
    Plain,
    /// 非本地目标圈（点线变体）。
    Dotted,
}

impl CircleVariant {
    /// `param_1!=0` 位（FUN_6f76d5f0 Dotted 实参=!本地玩家）。
    pub fn from_local_player(local: bool) -> Self {
        if local {
            CircleVariant::Plain
        } else {
            CircleVariant::Dotted
        }
    }
}

/// 关系色（首建=FUN_6f02a260("ColorNeutral")；管理器 ColorFriend→
/// ColorNeutral 回退门 `unit+0x18&1`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircleColor {
    /// "ColorFriend" 偏好域色。
    Friend,
    /// "ColorNeutral"（首建+回退目标）。
    Neutral,
    /// "ColorEnemy" 偏好域色。
    Enemy,
}

impl CircleColor {
    /// 偏好域键名（FUN_6f02a260 实参——E-0264 面③ 三关系色域）。
    pub fn pref_key(self) -> &'static str {
        match self {
            CircleColor::Friend => "ColorFriend",
            CircleColor::Neutral => "ColorNeutral",
            CircleColor::Enemy => "ColorEnemy",
        }
    }

    /// 回退门（FUN_6f67a2e0：Friend 且 `unit+0x18&1` 置→Neutral）。
    pub fn resolve(self, friend_fallback_gate_18: bool) -> Self {
        match self {
            CircleColor::Friend if friend_fallback_gate_18 => CircleColor::Neutral,
            other => other,
        }
    }
}

/// 形状档（FUN_6f703a70：`max(scaleX,scaleY)` 对 Profile 阈值**阈值 > max 即档**）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CircleShape {
    /// 档序（`i32`：档数 0 时为 −1；Profile 键 `Size%02d` 的档值面=显式输入）。
    pub tier: i32,
    /// 变体。
    pub variant: CircleVariant,
}

/// 形状档选择（FUN_6f703a70 转录：`FUN_6f701fb0` 档数→逐档 `FUN_6f701dd0` 阈值，
/// **首个「阈值 > max」的档即档**；全不超→末档 `档数−1`）。
///
/// 比较方向按已钉函数体字节（`comiss xmm0(阈值),[ebp-0x210](max); ja`）；w25 R3 旧式「max >
/// 阈值」为读反（E-0264 增补节 ⑨ 消费刀勘误）。尺寸实参＝ecx 对＝**全 {w,h}**（增补三 D：
/// 分档输入用全对，0.5 只进 origin——见 [`CircleGeometry`]）。
pub fn shape_for(size_w: f32, size_h: f32, profile: &ShapeProfile<'_>, local: bool) -> CircleShape {
    CircleShape {
        tier: tiers::tier_chain(size_w, size_h, profile).tier,
        variant: CircleVariant::from_local_player(local),
    }
}

impl CircleShape {
    /// Profile 档键（`Size%02d`——Ordinal_578 拼名后查 Profile；档值面
    /// =显式输入，本面只产键名）。
    pub fn size_key(self) -> String {
        tiers::size_key(self.tier)
    }

    /// Profile 纹理键（`Texture{Dotted}%02d`）。
    pub fn texture_key(self) -> String {
        let dotted = self.variant == CircleVariant::Dotted;
        tiers::texture_key(self.tier, dotted)
    }
}

/// 建站几何（E-0264 增补三 D 勘正：**size＝全 {w,h}、origin＝{0.5·w, 0.5·h}**——0.5
/// 只进 origin；字节钉 0x6f76d617/d61b 两 `mulss xmm,[0x6f950d88]`（0.5）只写 origin 对
/// [ebp-0x110/-0x10c]，随后 0x6f76d671/d685 以原值覆写＝size 对；分档输入 ecx 亦是全
/// {w,h}——0.5 不进分档）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CircleGeometry {
    /// 尺寸全对 {w,h}（叠层 size 实参）。
    pub size: [f32; 2],
    /// 原点半对 {0.5·w, 0.5·h}（叠层 origin 实参；0.5 乘法 f32 精确无舍入）。
    pub origin: [f32; 2],
}

impl CircleGeometry {
    /// 世界侧建站形（FUN_6f76d5f0 建圈体／FUN_6f76f5f0 重建链：edx=&{w,h} 全对）。
    pub fn from_full_size(size: [f32; 2]) -> Self {
        Self {
            size,
            origin: [size[0] * 0.5, size[1] * 0.5],
        }
    }

    /// UI 侧建站形（FUN_6f74da00 建站/FUN_6f75e340 刷新：宿主 vt+0xf0 标量 s→
    /// size={s,s}、origin={s×0.5, s×0.5}、Dotted=0；字节钉 static §2 da1d/da71/da79/da52）。
    pub fn from_scalar(s: f32) -> Self {
        Self::from_full_size([s, s])
    }
}

/// 一个在册圈（柄=unit 槽位承载：本地 0x44/目标 0x278）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CircleEntry {
    /// 单位 id（E-0262 SelectionMember 同域）。
    pub unit: u32,
    /// 变体。
    pub variant: CircleVariant,
    /// 关系色（回退后落位值）。
    pub color: CircleColor,
    /// 形状档。
    pub shape: CircleShape,
    /// 建站几何（全尺寸 size＋半尺寸 origin——增补三 D）。
    pub geometry: CircleGeometry,
    /// 位置 vec3（edx=&pos 实参——调用链显式坐标；引擎源=vt+0xe0 读面，读体不在此）。
    pub pos: [f32; 3],
}

/// 圈生命周期 journal 行。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CircleOp {
    /// 建圈（FUN_6f637360 主支→FUN_6f76d5f0）。
    Created(CircleEntry),
    /// 隐藏（FUN_6f76f910）。
    Hidden { unit: u32 },
}

/// 选圈 presenter（三重门生命周期+选择域差分消费面）。
#[derive(Debug, Clone, Default)]
pub struct SelectionCircles {
    /// 在册圈（键=单位 id；柄槽位语义=本地/目标分域注记）。
    circles: BTreeMap<u32, CircleEntry>,
    /// journal（单调追加）。
    pub journal: Vec<CircleOp>,
}

/// 建圈输入（三重门读数+形状源=调用方显式供给）。
#[derive(Debug, Clone, Copy)]
pub struct ShowInput<'p> {
    /// `[gameobj+0x29c]` 门读数（AND 面）。
    pub gate_29c: bool,
    /// FUN_6f30e9a0()==0 门读数。
    pub gate_30e9a0_zero: bool,
    /// `unit+0x18&1` Friend 回退门。
    pub friend_fallback_gate_18: bool,
    /// 本地玩家位（Dotted 实参）。
    pub local: bool,
    /// 关系色请求。
    pub color: CircleColor,
    /// 建站尺寸**全对 {w,h}**（ecx 实参——增补三 D 勘正：分档与 size 输出都用全对，
    /// 旧「scale=半尺寸源」读法废；0.5 只进 [`CircleGeometry`] origin）。
    pub size: [f32; 2],
    /// 位置 vec3（edx=&pos 实参——增补三 D 勘正；调用链显式坐标）。
    pub pos: [f32; 3],
    /// Profile 分档面（'NumSizes'＋'Size%02d' 逐档阈值——生效档值见
    /// [`SelectionCircleConfig`]；借用生存期覆盖建圈调用）。
    pub profile: ShapeProfile<'p>,
}

impl SelectionCircles {
    pub fn new() -> Self {
        Self::default()
    }

    /// 生命周期建圈（FUN_6f637360 全式：`FUN_6f30e9a0()==0 ∧ gate_29c ∧
    /// unit+0x48==-1` 三重门→size 全对→建圈（分档=全对 max；size=全对、
    /// origin=半对、pos=edx 显式坐标——增补三 D）→ColorNeutral 首上色→
    /// 管理器关系色）。门败或已在册→零动作（`unit+0x48==-1` 门=幂等位）。
    pub fn show(&mut self, unit: u32, input: &ShowInput<'_>) -> Option<CircleEntry> {
        if !input.gate_30e9a0_zero || !input.gate_29c {
            return None;
        }
        if self.circles.contains_key(&unit) {
            return None;
        }
        let entry = CircleEntry {
            unit,
            variant: CircleVariant::from_local_player(input.local),
            color: input.color.resolve(input.friend_fallback_gate_18),
            shape: shape_for(input.size[0], input.size[1], &input.profile, input.local),
            geometry: CircleGeometry::from_full_size(input.size),
            pos: input.pos,
        };
        self.circles.insert(unit, entry);
        self.journal.push(CircleOp::Created(entry));
        Some(entry)
    }

    /// 隐藏（FUN_6f76f910；不在册=零动作）。
    pub fn hide(&mut self, unit: u32) -> bool {
        if self.circles.remove(&unit).is_some() {
            self.journal.push(CircleOp::Hidden { unit });
            true
        } else {
            false
        }
    }

    /// 在册圈读面。
    pub fn circle_of(&self, unit: u32) -> Option<CircleEntry> {
        self.circles.get(&unit).copied()
    }

    /// 在册集（快照差分对账面）。
    pub fn units(&self) -> Vec<u32> {
        self.circles.keys().copied().collect()
    }

    /// E-0262 选择域差分消费（选中集变更→新增建圈/退出隐藏；读数面=
    /// [`SelectionSnapshot`]——呈现侧不自持选择状态）。
    pub fn sync_selection<'p>(
        &mut self,
        snapshot: &SelectionSnapshot,
        input_for: impl Fn(u32) -> ShowInput<'p>,
    ) {
        let members: Vec<u32> = snapshot.members().iter().map(|m| m.0).collect();
        // 退出隐藏。
        for unit in self.units() {
            if !members.contains(&unit) {
                self.hide(unit);
            }
        }
        // 新增建圈（选择序=快照序）。
        for &unit in &members {
            if !self.circles.contains_key(&unit) {
                let input = input_for(unit);
                self.show(unit, &input);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_input::selection::SelectionMember;

    /// Profile 分档示意表（**值＝示意输入非证**：档值面盘上源文件身份沿留，测试只锁分档机械形；
    /// 表序＝档序升阈——E-0264 增补节 ⑨：首个「阈值 > max」的档即档，全不超→末档）。
    const TIERS: &[f32] = &[20.0, 40.0, 80.0];
    const PROFILE: ShapeProfile<'static> = ShapeProfile {
        num_sizes: 3,
        sizes: TIERS,
    };

    fn input(local: bool, color: CircleColor) -> ShowInput<'static> {
        ShowInput {
            gate_29c: true,
            gate_30e9a0_zero: true,
            friend_fallback_gate_18: false,
            local,
            color,
            size: [100.0, 100.0],
            pos: [0.0, 0.0, 0.0],
            profile: PROFILE,
        }
    }

    #[test]
    fn shape_tier_threshold_above_max_and_keys() {
        // 阈值 > max 即档：10→20>10 档 0；30→40>30 档 1；100 全不超→末档 2。
        let s = shape_for(10.0, 5.0, &PROFILE, true);
        assert_eq!(s.tier, 0);
        assert_eq!(s.size_key(), "Size00");
        assert_eq!(s.texture_key(), "Texture00");
        let s = shape_for(30.0, 0.0, &PROFILE, false);
        assert_eq!((s.tier, s.variant), (1, CircleVariant::Dotted));
        assert_eq!(s.texture_key(), "TextureDotted01");
        let s = shape_for(100.0, 60.0, &PROFILE, true);
        assert_eq!(s.tier, 2, "全不超→末档（档数−1 语义）");
        let s = shape_for(40.0, 40.0, &PROFILE, true);
        assert_eq!(s.tier, 2, "40>40 不成立→末档");
    }

    #[test]
    fn lifecycle_gates_and_idempotent() {
        let mut c = SelectionCircles::new();
        // 门败（gate_29c 假）零动作。
        let mut i = input(true, CircleColor::Neutral);
        i.gate_29c = false;
        assert!(c.show(1, &i).is_none());
        // 首建：Neutral 首上色（FUN_6f02a260("ColorNeutral")）。
        let e = c.show(1, &input(true, CircleColor::Neutral)).unwrap();
        assert_eq!(e.color, CircleColor::Neutral);
        assert_eq!(e.variant, CircleVariant::Plain);
        // 幂等位（unit+0x48!=-1）零动作。
        assert!(c.show(1, &input(true, CircleColor::Neutral)).is_none());
        // Friend 回退门：unit+0x18&1 置→Neutral。
        let mut i2 = input(true, CircleColor::Friend);
        i2.friend_fallback_gate_18 = true;
        let e2 = c.show(2, &i2).unwrap();
        assert_eq!(e2.color, CircleColor::Neutral, "Friend→Neutral 回退");
        // 回退门清→Friend 保留。
        let e3 = c.show(3, &input(true, CircleColor::Friend)).unwrap();
        assert_eq!(e3.color, CircleColor::Friend);
        // 隐藏+不在册零动作。
        assert!(c.hide(2));
        assert!(!c.hide(2));
        assert_eq!(c.units(), vec![1, 3]);
    }

    #[test]
    fn sync_selection_diff() {
        let mut c = SelectionCircles::new();
        let a = SelectionSnapshot::from_members(&[SelectionMember(1), SelectionMember(2)]);
        c.sync_selection(&a, |_| input(true, CircleColor::Enemy));
        assert_eq!(c.units(), vec![1, 2]);
        let b = SelectionSnapshot::from_members(&[SelectionMember(2), SelectionMember(3)]);
        c.sync_selection(&b, |_| input(true, CircleColor::Enemy));
        assert_eq!(c.units(), vec![2, 3], "退出隐藏+新增建圈");
        assert!(c
            .journal
            .iter()
            .any(|op| matches!(op, CircleOp::Hidden { unit: 1 })));
    }

    /// 建站几何（增补三 D 字节钉转录）：size=全对、origin=半对、pos 穿线；
    /// 0.5 乘法 f32 精确。
    #[test]
    fn build_site_geometry_full_size_and_half_origin() {
        // 世界侧（FUN_6f76d5f0/FUN_6f76f5f0：0x6f76d617/d61b mulss 0.5 只进 origin，
        // 0x6f76d671/d685 原值=size）。
        let g = CircleGeometry::from_full_size([100.0, 40.0]);
        assert_eq!(g.size, [100.0, 40.0], "size=全 {{w,h}}（0.5 不进 size）");
        assert_eq!(g.origin, [50.0, 20.0], "origin={{0.5w, 0.5h}}");
        // UI 侧（FUN_6f74da00/6f75e340：vt+0xf0 标量 s→{s,s}，origin={0.5s,0.5s}）。
        let u = CircleGeometry::from_scalar(60.0);
        assert_eq!(u.size, [60.0, 60.0]);
        assert_eq!(u.origin, [30.0, 30.0]);
        // 入口穿线：size 分档用全对（100 全不超→末档）、几何与 pos 落 entry。
        let mut c = SelectionCircles::new();
        let mut i = input(true, CircleColor::Neutral);
        i.size = [100.0, 40.0];
        i.pos = [7.0, -3.0, 2.5];
        let e = c.show(9, &i).unwrap();
        assert_eq!(e.geometry, g);
        assert_eq!(e.pos, [7.0, -3.0, 2.5]);
        assert_eq!(e.shape.tier, 2, "分档输入=max(100,40)=100 全不超→末档");
    }
}
