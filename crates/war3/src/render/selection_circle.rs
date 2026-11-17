//! 选圈呈现生命周期（E-0264 面① 消费；纯消费零新取证，2026-11-18）。
//!
//! 可执行转录（e0264.md 面①/摘要 t1..t10）：生命周期 FUN_6f637360（三重
//! 门→建圈→`FUN_6f02a260("ColorNeutral")` 上色）×建圈体 FUN_6f76d5f0
//! （**Dotted 实参=!本地玩家**——三圈管理器 FUN_6f67a2e0 钉）×形状锚
//! FUN_6f703a70（`max(scaleX,scaleY)` 对 Profile 阈值**首超即档**→键
//! `Size%02d`/`Texture{Dotted}%02d`）×隐藏 FUN_6f76f910；消费面=E-0262
//! 选择域快照差分（[`SelectionCircles::sync_selection`]）。
//!
//! 未闭边界（结构化，不猜不吞）：
//! - 半径来源 FUN_6f635d00=**推断级**（未决②——精确乘链 ECX 折叠未逐）→
//!   scale=显式输入；
//! - Profile 键值面（`Size%02d`/`Texture%02d` 的档值与纹理名——源文件
//!   未决⑨）→阈值表与档值=显式输入，本模块只产**键名**；
//! - 叠层装载 FUN_6f713250/FUN_6f6fe6d0 纹理读面=render 装载域（另刀）；
//! - 顶点色施加/玩家→TeamColor 索引解析（未决③④）；目标指示环
//!   FUN_6f3634f0 8 槽族=另刀。

use crate::game_input::selection::SelectionSnapshot;
use std::collections::BTreeMap;

// ===== 常量锚（E-0264 面① 摘要 t1..t8） =====

/// 选圈生命周期体（FUN_6f637360：门→建圈→Neutral 上色→unit+0x48）。
pub const FN_LIFECYCLE: u32 = 0x6f63_7360;
/// 三圈管理器（FUN_6f67a2e0：unit+0x44 本地/unit+0x278 非本地；Dotted=!
/// 本地玩家；ColorFriend→ColorNeutral 回退 unit+0x18&1 门）。
pub const FN_CIRCLE_MANAGER: u32 = 0x6f67_a2e0;
/// 建圈体（FUN_6f76d5f0：半尺寸×2 组→形状锚→叠层系统 FUN_6f713250）。
pub const FN_CIRCLE_BUILD: u32 = 0x6f76_d5f0;
/// 形状锚（FUN_6f703a70：max→档数→`Size%02d`/`Texture%s%02d` 键）。
pub const FN_SHAPE_ANCHOR: u32 = 0x6f70_3a70;
/// 隐藏站（FUN_6f76f910；callers 九站含 vt+0x80 体）。
pub const FN_CIRCLE_HIDE: u32 = 0x6f76_f910;
/// 析构释放三柄 0x44/0x48/0x278（FUN_6f67a100）。
pub const FN_CIRCLE_FREE: u32 = 0x6f67_a100;
/// CUnit vtable（呈现域 26 槽全表锚）。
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

/// 形状档（FUN_6f703a70：`max(scaleX,scaleY)` 对阈值表**首超即档**）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CircleShape {
    /// 档序（0 起；Profile 键 `Size%02d` 的档值面=显式输入）。
    pub tier: u8,
    /// 变体。
    pub variant: CircleVariant,
}

/// 形状档选择（FUN_6f703a70 转录：`FUN_6f701fb0(0)-1` 档数→逐档
/// `FUN_6f701dd0(0)` 阈值首超即档；阈值=Profile 域显式输入升序表）。
///
/// `thresholds` 空或全不超→末档（`档数−1` 语义：FUN_6f701fb0 返回档数）。
pub fn shape_for(scale_x: f32, scale_y: f32, thresholds: &[f32], local: bool) -> CircleShape {
    let m = scale_x.max(scale_y);
    let mut tier = thresholds.len().saturating_sub(1) as u8;
    for (i, t) in thresholds.iter().enumerate() {
        if m > *t {
            tier = i as u8;
            break;
        }
    }
    CircleShape {
        tier,
        variant: CircleVariant::from_local_player(local),
    }
}

impl CircleShape {
    /// Profile 档键（`Size%02d`——Ordinal_578 拼名后查 Profile；档值面
    /// =显式输入，本面只产键名）。
    pub fn size_key(self) -> String {
        format!("Size{:02}", self.tier)
    }

    /// Profile 纹理键（`Texture{Dotted}%02d`）。
    pub fn texture_key(self) -> String {
        match self.variant {
            CircleVariant::Plain => format!("Texture{:02}", self.tier),
            CircleVariant::Dotted => format!("TextureDotted{:02}", self.tier),
        }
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
pub struct ShowInput {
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
    /// scale 两轴（半径源=推断级未决②→显式）。
    pub scale: [f32; 2],
    /// Profile 阈值表（升序；源文件未决⑨→显式）。
    pub thresholds: &'static [f32],
}

impl SelectionCircles {
    pub fn new() -> Self {
        Self::default()
    }

    /// 生命周期建圈（FUN_6f637360 全式：`FUN_6f30e9a0()==0 ∧ gate_29c ∧
    /// unit+0x48==-1` 三重门→scale 三轴→建圈→ColorNeutral 首上色→
    /// 管理器关系色）。门败或已在册→零动作（`unit+0x48==-1` 门=幂等位）。
    pub fn show(&mut self, unit: u32, input: &ShowInput) -> Option<CircleEntry> {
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
            shape: shape_for(
                input.scale[0],
                input.scale[1],
                input.thresholds,
                input.local,
            ),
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
    pub fn sync_selection(
        &mut self,
        snapshot: &SelectionSnapshot,
        input_for: impl Fn(u32) -> ShowInput,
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

    /// Profile 阈值表（语料三档 Large/Med/Small 对位——**值=示意输入非
    /// 证**：档值面未决⑨，测试只锁首超即档的机械形；表序=档序降阈）。
    const TIERS: &[f32] = &[80.0, 40.0, 20.0];

    fn input(local: bool, color: CircleColor) -> ShowInput {
        ShowInput {
            gate_29c: true,
            gate_30e9a0_zero: true,
            friend_fallback_gate_18: false,
            local,
            color,
            scale: [100.0, 100.0],
            thresholds: TIERS,
        }
    }

    #[test]
    fn shape_tier_first_exceed_and_keys() {
        // 首超即档：100>80→档 0；50>40→档 1；30 全不超→末档 2。
        let s = shape_for(100.0, 60.0, TIERS, true);
        assert_eq!(s.tier, 0);
        assert_eq!(s.size_key(), "Size00");
        assert_eq!(s.texture_key(), "Texture00");
        let s = shape_for(50.0, 0.0, TIERS, false);
        assert_eq!((s.tier, s.variant), (1, CircleVariant::Dotted));
        assert_eq!(s.texture_key(), "TextureDotted01");
        let s = shape_for(30.0, 30.0, TIERS, true);
        assert_eq!(s.tier, 2, "末档阈值 20 首超");
        let s = shape_for(10.0, 5.0, TIERS, true);
        assert_eq!(s.tier, 2, "全不超→末档（档数−1 语义）");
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
}
