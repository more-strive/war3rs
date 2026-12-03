//! `CAiCaptain`（`'AI-C'`）——攻防波队长状态机（AI5 消费面）。
//!
//! 依据 `docs/evidence/e0330.md` Q4.1（`CAiCaptain+0x6c` 5 枚位开关）、
//! Q4.2（攻防波与 5 组变形别名、`CaptainReadiness ≡ CaptainReadinessHP` 原版怪癖），
//! 与 `evidence/summaries/e0330-ai-natives-emu.txt` C20–C22 / D20–D25 真字节向量。

use crate::world_runtime::ai::player::AiPlayerKey;

/// `CAPTAIN_FULL`（`+0x6c` bit0：`InitAssault` 置 1；`AddAssault`/`AddDefenders`
/// 缺员清 0；`CaptainIsFull` 读）。
pub const CAPTAIN_FLAG_FULL: u32 = 0x0001;
/// `CAPTAIN_RETREATING`（bit1；`CaptainRetreating` 读）。
pub const CAPTAIN_FLAG_RETREATING: u32 = 0x0002;
/// `SetSmartArtillery`（bit 0x800；**同时写 Attack 与 Defense 两队长**）。
pub const CAPTAIN_FLAG_SMART_ARTILLERY: u32 = 0x0800;
/// `DisablePathing`（bit 0x4000；**仅置 Attack 队长**）。
pub const CAPTAIN_FLAG_DISABLE_PATHING: u32 = 0x4000;
/// `SetAmphibious`（bit 0x8000；**仅置 Attack 队长**）。
pub const CAPTAIN_FLAG_AMPHIBIOUS: u32 = 0x8000;

/// 5 组变形别名（`CAiPlayer::AddWaveUnits`；E-0330 Q4.2）：任一招募未满则清
/// `CAPTAIN_FULL` 并返 0。
pub const MORPH_ALIASES: [(u32, u32); 5] = [
    (0x6564_6F63, 0x6564_636D), // edoc ↔ edcm（利爪德鲁伊）
    (0x6564_6F74, 0x6564_746D), // edot ↔ edtm（猛禽德鲁伊）
    (0x6F68_756E, 0x6F74_626B), // ohun ↔ otbk（巨魔猎头/狂暴）
    (0x6F73_7077, 0x6F73_706D), // ospw ↔ ospm（灵魂行者）
    (0x7567_6172, 0x7567_726D), // ugar ↔ ugrm（石像鬼）
];

/// 缺员惩罚系数（`CAiCaptain::Readiness` 给非英雄 `hp_max` 加
/// `(desired - actual) * 400.0`；E-0330 Q4.2 / D24）。
pub const MISSING_UNIT_PENALTY: f32 = 400.0;

/// 队长可寻址的 Attack/Defense 两态（`SetCaptainHome` 位掩码 `which & 1` /
/// `which & 2`；`CaptainInCombat(attack)`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaptainSide {
    Attack,
    Defense,
}

impl CaptainSide {
    /// `CaptainInCombat(attack=true/false)` 选择。
    pub fn from_attack_flag(attack: bool) -> Self {
        if attack {
            CaptainSide::Attack
        } else {
            CaptainSide::Defense
        }
    }
}

/// `[CAiCaptain+0x64]` 阶段态（`CaptainAttack`/`AttackMoveXY` 置 2；T03/P01/X01）。
pub const CAPTAIN_STATE_ATTACK: i32 = 2;

/// `CAiCaptain` 具名投影。
#[derive(Debug, Clone, PartialEq)]
pub struct AiCaptain {
    /// `+0x6c` 位开关。
    pub flags: u32,
    /// `+0x64` 阶段态（0 初始／2 攻击）。
    pub state: i32,
    /// `+0xbc` 组员数（`CaptainGroupSize`）。
    pub group_size: i32,
    /// `+0xb8` desired 组员数（`Readiness` 缺员惩罚分母）。
    pub desired: i32,
    /// `+0xc4` 已回城数量（`CaptainGoHome` 半数判定）。
    pub home_count: i32,
    /// `+0xac` 组员链表头（`LoadZepWave` 空组判定）。
    pub group_head: Option<i32>,
    /// `+0xf8/+0x100` 回城**移动点对**（`SetCaptainHome` 写；`0x6f8abde0` 消费）。
    pub home_move: (f32, f32),
    /// `+0xfc/+0x104` 回城**广播点对**（`0x6f8a93e0` 消费；与 `home_move`
    /// 相隔 4 字节，是**两对独立字段**，消费时不得合并——E-0330 增补一 Q2.1 勘注）。
    pub home_notify: (f32, f32),
    /// `+0xe8/+0xf0` 阶段点（`SetStagePoint`）。
    pub stage_point: (f32, f32),
    /// `+0x70` 队长当前订单（`CaptainGoHome` 阶段外置 `0xd0012`；与 `+0x64` 阶段态分立）。
    pub current_order: i32,
    /// `+0x114/+0x120` 交战指示（`CaptainInCombat` 判非空）。
    pub engagement_attack: Option<i32>,
    pub engagement_defense: Option<i32>,
    /// `+0x238/+0x23c` ping 目标（`AttackMoveXY` 经 `0x6f8a9eb0` 写）。
    pub ping_target: Option<(f32, f32)>,
    /// `+0x22c/+0x230` 齐柏林 CAgentPtr（`PurchaseZeppelin` 绑定）。
    pub zeppelin: Option<i32>,
    /// `+0x68` 建造/单位 type 号（`PurchaseZeppelin` 构造实参 `[+0x68]`）。
    pub type_68: i32,
    /// `+0x34` 建造序号（`PurchaseZeppelin` 构造实参，**在 `0xd` 之前**）。
    pub type_34: i32,
    /// `+0x44` 浮点坐标对（`PurchaseZeppelin` 构造实参传地址 `&[+0x44]`）。
    pub pos_44: (f32, f32),
    /// `+0x98` 定时器槽（`CaptainAttack` 撤定时器目标）。
    pub timer_98: Option<i32>,
    /// `+0x130` 自杀/攻击目标玩家（`SuicidePlayer`）。
    pub suicide_player: Option<i32>,
    /// `+0x144[12]` 目标表（初值全 `-1`；`SuicidePlayer` 复位）。
    pub target_table: [i32; 12],
    /// `+0x1d8[12]` 距离表（初值全 `0xf423f`）。
    pub dist_table: [i32; 12],
    /// 所属 AI 玩家槽。
    pub owner: AiPlayerKey,
    /// 非英雄单位 `(cur_hp, max_hp)` 列表（`CaptainReadiness*` 数据源；世界层供给）。
    pub unit_hp: Vec<(f32, f32)>,
    /// 英雄 `(cur_hp, max_hp)` 列表。
    pub hero_hp: Vec<(f32, f32)>,
    /// 非英雄单位 `(cur_mana, max_mana)` 列表（`CaptainReadinessMa`）。
    pub unit_mana: Vec<(f32, f32)>,
    /// 英雄 `(cur_mana, max_mana)` 列表。
    pub hero_mana: Vec<(f32, f32)>,
}

impl AiCaptain {
    pub fn new(owner: AiPlayerKey) -> Self {
        AiCaptain {
            flags: 0,
            state: 0,
            group_size: 0,
            desired: 0,
            home_count: 0,
            group_head: None,
            home_move: (0.0, 0.0),
            home_notify: (0.0, 0.0),
            stage_point: (0.0, 0.0),
            current_order: 0,
            engagement_attack: None,
            engagement_defense: None,
            ping_target: None,
            zeppelin: None,
            type_68: 0,
            type_34: 0,
            pos_44: (0.0, 0.0),
            timer_98: None,
            suicide_player: None,
            target_table: [-1; 12],
            dist_table: [0xF423F; 12],
            owner,
            unit_hp: Vec::new(),
            hero_hp: Vec::new(),
            unit_mana: Vec::new(),
            hero_mana: Vec::new(),
        }
    }

    pub fn set_flag(&mut self, bit: u32, on: bool) {
        if on {
            self.flags |= bit;
        } else {
            self.flags &= !bit;
        }
    }

    pub fn has_flag(&self, bit: u32) -> bool {
        self.flags & bit != 0
    }

    /// `CaptainIsFull`（bit0）。
    pub fn is_full(&self) -> bool {
        self.has_flag(CAPTAIN_FLAG_FULL)
    }

    /// `CaptainIsEmpty`（`+0xbc == 0`）。
    pub fn is_empty(&self) -> bool {
        self.group_size == 0
    }

    /// `CaptainRetreating`（bit1）。
    pub fn retreating(&self) -> bool {
        self.has_flag(CAPTAIN_FLAG_RETREATING)
    }

    /// `CaptainGroupSize`（`+0xbc`）。
    pub fn group_size(&self) -> i32 {
        self.group_size
    }

    /// `CaptainInCombat(attack)`：按 `attack` 选队长判 `+0x114` 或 `+0x120` 非空
    /// （E-0330 Q4.2 / D22）。
    pub fn in_combat(&self, side: CaptainSide) -> bool {
        match side {
            CaptainSide::Attack => self.engagement_attack.is_some(),
            CaptainSide::Defense => self.engagement_defense.is_some(),
        }
    }

    /// `InitAssault`：置 `CAPTAIN_FULL`（D21）。
    pub fn init_assault(&mut self) {
        self.set_flag(CAPTAIN_FLAG_FULL, true);
    }

    /// `SetCaptainHome(which, x, y)`：`which & 1`→写 `home_move`（Attack 视角），
    /// `which & 2`→Defense。原版写 `+0xf8/+0x100`（**移动点对**）。
    ///
    /// 返回被写的 side 列表（双位时可同时两队长；世界层据此广播）。
    pub fn set_captain_home(&mut self, which: i32, x: f32, y: f32) -> Vec<CaptainSide> {
        let mut sides = Vec::new();
        // `SetCaptainHome` 静态锚只写 `+0xf8/+0x100`（move 对）；调用方按 side 决定队长。
        self.home_move = (x, y);
        if which & 1 != 0 {
            sides.push(CaptainSide::Attack);
        }
        if which & 2 != 0 {
            sides.push(CaptainSide::Defense);
        }
        sides
    }

    /// `SetStagePoint(x,y)`：写 `+0xe8/+0xf0`。
    pub fn set_stage_point(&mut self, x: f32, y: f32) {
        self.stage_point = (x, y);
    }

    /// `SetSmartArtillery(on)`：**双队长**同置 bit 0x800（E-0330 Q4.1 / C20）。
    /// 本方法在单队长投影上执行一次，双队长写入由 [`crate::world_runtime::ai`]
    /// 聚合根 [`super::AiWorldState::set_smart_artillery`] 负责。
    pub fn set_smart_artillery(&mut self, on: bool) {
        self.set_flag(CAPTAIN_FLAG_SMART_ARTILLERY, on);
    }

    /// `DisablePathing`（仅 Attack 队长置 0x4000；C21）。
    pub fn disable_pathing(&mut self) {
        self.set_flag(CAPTAIN_FLAG_DISABLE_PATHING, true);
    }

    /// `SetAmphibious`（仅 Attack 队长置 0x8000；C22）。
    pub fn set_amphibious(&mut self) {
        self.set_flag(CAPTAIN_FLAG_AMPHIBIOUS, true);
    }

    /// `AddWaveUnits` 变形别名寻根：给定 unit id，若属 5 组别名之一，
    /// 返回别名对（原形, 变形），否则 `None`（E-0330 Q4.2）。
    pub fn morph_alias_for(unit_id: u32) -> Option<(u32, u32)> {
        MORPH_ALIASES
            .iter()
            .copied()
            .find(|&(a, b)| unit_id == a || unit_id == b)
    }

    /// `CaptainGoHome` 阶段内判定（E-0330 增补一 Q2.1 / T01/T02）：
    /// `home >= group_size >> 1` → **清 bit1 且不发单**；否则保留退却位。
    ///
    /// 返回 `true`＝已清退却位（不发单）；`false`＝保留退却位。
    pub fn go_home_in_stage(&mut self, at_stage: bool) -> bool {
        if !at_stage {
            return false;
        }
        let half = (self.group_size >> 1) as i32;
        if self.home_count >= half {
            self.set_flag(CAPTAIN_FLAG_RETREATING, false);
            true
        } else {
            false
        }
    }

    /// `CaptainGoHome` 阶段外：`+0xbc == 0` 或 `+0x64 == 1` → 以 `home_move` 移动、
    /// 广播 `home_notify`、置 `+0x70 = 0xd0012`（T03）。
    ///
    /// 返回 `Some((stage_state, order, move_pt, notify_pt))`＝需世界层下发；
    /// `None`＝条件不成立（不动作）。
    pub fn go_home_out_of_stage(&mut self) -> Option<(i32, i32, (f32, f32), (f32, f32))> {
        if self.group_size == 0 || self.state == 1 {
            self.current_order = 0xD0012;
            self.set_flag(CAPTAIN_FLAG_RETREATING, false);
            Some((
                self.current_order,
                0xD0012,
                self.home_move,
                self.home_notify,
            ))
        } else {
            None
        }
    }

    /// `CaptainAttack(x,y)`（`0x6f8a6580`）：撤定时器 `+0x98`、置 `+0x64 = 2`、
    /// 清退却位、广播（P01）。
    pub fn captain_attack(&mut self, x: f32, y: f32) -> (i32, (f32, f32)) {
        self.state = CAPTAIN_STATE_ATTACK;
        self.set_flag(CAPTAIN_FLAG_RETREATING, false);
        (self.state, (x, y))
    }

    /// `AttackMoveXY(x,y)`（`0x6f8a4fa0`）：置 `+0x64 = 2`、清退却位、广播、
    /// 写 ping 目标 `+0x238/+0x23c`（X01）。
    pub fn attack_move_xy(&mut self, x: f32, y: f32) {
        self.state = CAPTAIN_STATE_ATTACK;
        self.set_flag(CAPTAIN_FLAG_RETREATING, false);
        self.ping_target = Some((x, y));
    }

    /// `CaptainReadiness`／`CaptainReadinessHP`（**二者等价**；E-0330 Q4.2 / D24/D25）。
    ///
    /// 核：非英雄 `hp_max` 加缺员惩罚 `(desired - actual) * 400.0`；各项累计初值
    /// `1.0f`；末段只检查 `arg1`（**完全忽略 mana flag**）——返回
    /// `trunc(min(unit_hp%, hero_hp%))`。
    ///
    /// `units`/`heroes` 各为 `(cur_hp, max_hp)` 列表；空列表项分母＝`1.0f`。
    pub fn readiness_hp(
        units: &[(f32, f32)],
        heroes: &[(f32, f32)],
        desired: i32,
        actual: i32,
    ) -> i32 {
        let penalty = (desired - actual).max(0) as f32 * MISSING_UNIT_PENALTY;
        // unit_hp%：cum_cur / cum_max，cums 初值 1.0f；非英雄 max 加惩罚。
        let mut u_cur = 1.0f32;
        let mut u_max = 1.0f32 + penalty;
        for &(c, m) in units {
            u_cur += c;
            u_max += m;
        }
        let unit_pct = 100.0 * u_cur / u_max;
        // hero_hp%：同上，但英雄不加惩罚。
        let mut h_cur = 1.0f32;
        let mut h_max = 1.0f32;
        for &(c, m) in heroes {
            h_cur += c;
            h_max += m;
        }
        let hero_pct = 100.0 * h_cur / h_max;
        let m = if unit_pct < hero_pct {
            unit_pct
        } else {
            hero_pct
        };
        m as i32 // trunc（正值向零截断）
    }

    /// `CaptainReadinessMa`（`arg2` 生效）：返回 `trunc(mana%)`（D24）。
    pub fn readiness_mana(units: &[(f32, f32)], heroes: &[(f32, f32)]) -> i32 {
        let mut cur = 1.0f32;
        let mut max = 1.0f32;
        for &(c, m) in units.iter().chain(heroes.iter()) {
            cur += c;
            max += m;
        }
        (100.0 * cur / max) as i32
    }
}

impl Default for AiCaptain {
    fn default() -> Self {
        AiCaptain::new(0)
    }
}
