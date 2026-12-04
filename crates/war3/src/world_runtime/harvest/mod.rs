//! 采集状态机（E-0258 消费刀，2026-11-18 采集与生产窗；纯消费零新 job）。
//!
//! 可执行转录（`e0258.md` §二/§三/§四/§五/§六/§七/§八 + dump
//! `evidence/parsers/_dump/e0258-{a,k,n,g}/` 体级复核）：
//!
//! - **六段状态机**（§3.1）：①受理 [`HarvestUnit::accept_order`]（`FUN_6f3e8220`
//!   返码 {0xdd,0x2c,0x2d,0x63}）→②前往（设目标+订阅键+`player+0x5c|=2`）
//!   →③驻留（金=矿内驻留 bit15、木=砍伐计时键 0xd01b2）→④装载
//!   [`HarvestUnit::load`]（`FUN_6f3ddd60`：同型叠加/异型先清〔**do_fx=0
//!   不入账**——本刀勘误 e0258 §八.3「静默入账」读法，raw `if (param_1==0)
//!   goto 清尾` 直证〕+cap 钳位）→⑤返程（订单 `0xd0032`）→⑥入账
//!   [`HarvestUnit::deposit`]（`FUN_6f3eda10`：`db10/db50(amt,1,1,1)` 正账
//!   全开→清 carry→`6f3d8ae0` 尾）。
//! - **金**（§4）：矿量=目标单位能力记录 `+0x6c`（`'Agld'`；产品承载=
//!   `UnitRecord::resource_amount`）；请求量=载金上限（`6f8a1480` 单位化
//!   旗→1）；取金核 `6f5c8d80`=钳到矿量；**两道钳位**；耗尽面
//!   `6f668e40`（余量<1=Depleted/时间节奏不符=RhythmMismatch 两因同出口）。
//! - **木**（§5）：节奏 `+0x1d4` float 硬钳 ≥0.01f（DAT_6fb5939c）；单次
//!   量 `+0x1d8`；树有效性 `6f3e1ec0` 失效=0xdd 自然退出（不装载）；
//!   伐木位 `+0x20` bit14。
//! - **落账**（§7.2）：三条件门 `6f3e0f80`（非空载+己方建筑+对应落点能力
//!   →否则 0xdd+订单态复位 `[0x6e]/[0x6f]=-1`）；`6f41b140` 到位序
//!   （距离过→订单 0xd0032+`deposit(1)`；目标失效→退订 0xd0150+复位+
//!   重订阅 {0xd0186,0xd0174}，**不自动重选目标**）。
//! - **打断**（§八）：`6f3fbc40`——禁打断位 `self[8]&0x40000000` 置位时
//!   **不复位订单态**；清退订 {0xd0166,0xd014a,0xd0148,0xd0152}；有目标
//!   重订阅采集键 {0xd0191,0xd0183,0xd0182,0xd0151}；无目标推 0xd0032+
//!   0xd016e{目标坐标}。
//!
//! 移动边界：**本模块不驱动位移**——前往/返程的到达=显式输入
//! （[`HarvestInput::ArrivedAtSource`]/[`HarvestInput::ArrivedAtDropoff`]，
//! E-0250 运动域公开接口的消费方注入）；`HarvestOutcome` 结构化返回。
//! 增补一消费（2026-12-03 PROD-ATK-GATH-W，H1..H4）：
//! - [`possessed_mine`]：UD 侍僧 `'Aaha'` + 闹鬼金矿 `'Abgm'` 5 槽周期直入账、NE 小精灵 `'Awha'`
//!   周期直入木与缠绕金矿 `'Aegm'`；
//! - [`mine_tree_cap`]：普通金矿 `check_harvester` / `take_gold` 爆矿、树 `TARGET_TREE (0x40)` 对接、
//!   SLK `DataC/DataB/DataA` 容量装载、`'rlum'` 升级非零门、`0x40000000` 后摇锁门与 `FUN_6f668e40` 四种族表。

use crate::world_runtime::economy::{Economy, LedgerNote};

/// H3/H4：普通金矿、树目标对接、SLK 容量装载、升级非零门与四种族表。
pub mod mine_tree_cap;
/// H1/H2：UD 侍僧闹鬼金矿 5 槽周期直入账与 NE 小精灵采木/缠绕金矿。
pub mod possessed_mine;

pub use mine_tree_cap::*;
pub use possessed_mine::*;

/// 采集域地址锚（e0258.md §九）。
pub mod va {
    /// 订单受理门（CAbility 族 +0x324，四采集类同体）。
    pub const FN_ACCEPT_GATE: u32 = 0x6f3e_8220;
    /// 类型门（+0x31c：能力可得→0xdd；游戏类型门 FUN_6f5ac490）。
    pub const FN_TYPE_GATE: u32 = 0x6f3d_f230;
    /// 装载（全链唯一，金木共用）。
    pub const FN_LOAD: u32 = 0x6f3d_dd60;
    /// 入账（全链唯一）。
    pub const FN_DEPOSIT: u32 = 0x6f3e_da10;
    /// 落账合法性门（金木共用）。
    pub const FN_DROP_GATE: u32 = 0x6f3e_0f80;
    /// 落账到位序体（CAbilityHarvestReturn 订单体）。
    pub const FN_DROPOFF: u32 = 0x6f41_b140;
    /// 采方取金站（Harvest +0x32c 侧）。
    pub const FN_GOLD_TAKE: u32 = 0x6f41_ab80;
    /// 取金量核（钳到矿量）。
    pub const FN_TAKE_CORE: u32 = 0x6f5c_8d80;
    /// 伐木装载站（唯一入口；自重臂计时键 0xd01b2）。
    pub const FN_LUMBER_CHOP: u32 = 0x6f3e_79d0;
    /// 树有效性判定（资源节点位 vt+0x114&0x40）。
    pub const FN_TREE_VALID: u32 = 0x6f3e_1ec0;
    /// 停止清理（Harvest +0x330）。
    pub const FN_STOP: u32 = 0x6f3f_bc40;
    /// 耗尽面（返回值域=未决⑥）。
    pub const FN_EXHAUST_FACE: u32 = 0x6f66_8e40;
    /// 入账后继动作族。
    pub const FN_POST_DEPOSIT: u32 = 0x6f3d_8ae0;
}

/// 采集订单 id（落账订单；`0xd003x` 段=e0250 订单命名空间）。
pub const ORDER_RETURN_DEPOSIT: u32 = 0xd0032;
/// 砍伐计时键（`0xd01xx` 段=事件键命名空间）。
pub const KEY_LUMBER_TIMER: u32 = 0xd01b2;
/// 砍伐节奏下限（DAT_6fb5939c = 0x3c23d70a = 0.01f）。
pub const PACE_MIN: f32 = 0.01;
/// 金支起步订阅键（6f3fae40）。
pub const SUBSCRIBE_GOLD_START: [u32; 5] = [0xd0191, 0xd0183, 0xd0182, 0xd0151, 0xd0171];
/// 停止清退订键（6f3fbc40）。
pub const UNSUBSCRIBE_STOP: [u32; 4] = [0xd0166, 0xd014a, 0xd0148, 0xd0152];
/// 停止后有目标重订阅键。
pub const SUBSCRIBE_RETARGET: [u32; 4] = [0xd0191, 0xd0183, 0xd0182, 0xd0151];
/// 落账体重订阅键（0xd0186 相邻两键成对〔带参 +0〕+0xd0174）。
pub const SUBSCRIBE_DROPOFF: [u32; 2] = [0xd0186, 0xd0174];
/// 落账退订键。
pub const UNSUBSCRIBE_DROPOFF: [u32; 1] = [0xd0150];
/// 无目标停止推送事件键（带目标坐标 {+0x14,+0x10}）。
pub const KEY_RETURN_PUSH: u32 = 0xd016e;
/// 载荷类型位（+0x20 bit8；0=金 1=木）。
pub const BIT_CARRY_LUMBER: u32 = 0x100;
/// 伐木中位（+0x20 bit14）。
pub const BIT_LUMBERING: u32 = 0x4000;
/// 矿内驻留位（+0x20 bit15；写方=矿侧进入链，显式输入）。
pub const BIT_MINE_RESIDENCE: u32 = 0x8000;
/// 禁打断位（self[8] 即能力记录 +0x20 域 bit30；置位者未定位=未决③）。
pub const BIT_NO_INTERRUPT: u32 = 0x4000_0000;

/// 采集资源类型（载荷类型位域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CarryKind {
    /// 金（bit8=0）。
    Gold,
    /// 木（bit8=1）。
    Lumber,
}

impl CarryKind {
    /// db90 资源 id（金 1/木 2）。
    pub fn res_id(self) -> i32 {
        match self {
            CarryKind::Gold => 1,
            CarryKind::Lumber => 2,
        }
    }
}

/// 受理门返码（FUN_6f3e8220；`-0x23` 即 0xdd 域）。
pub mod accept_ret {
    /// 拒（订单 0xd0003 直拒/能力目标双缺）。
    pub const REJECT: u32 = 0xdd;
    /// 能力可得+目标不可得。
    pub const ABILITY_ONLY: u32 = 0x2c;
    /// 能力可得+目标可得。
    pub const BOTH_OK: u32 = 0x2d;
    /// 能力不可得+目标可得。
    pub const TARGET_ONLY: u32 = 0x63;
}

/// 订单受理门（`FUN_6f3e8220(order, …)`：order==0xd0003 直拒 0xdd；
/// ok1=+0x308 能力可得、ok2=+0x30c 目标可得；ok1≠0→`(ok2≠0)+0x2c`；
/// 否则 ok2≠0→0x63、双缺→0xdd）。
pub fn accept_order(order_id: u32, ability_available: bool, target_available: bool) -> u32 {
    if order_id == 0xd0003 {
        return accept_ret::REJECT;
    }
    match (ability_available, target_available) {
        (true, t) => {
            if t {
                accept_ret::BOTH_OK
            } else {
                accept_ret::ABILITY_ONLY
            }
        }
        (false, true) => accept_ret::TARGET_ONLY,
        (false, false) => accept_ret::REJECT,
    }
}

/// 类型门（`FUN_6f3df230`（+0x31c）：+0x308 为 0→0xdd；否则游戏类型门
/// `FUN_6f5ac490` 返回值——melee/自定义允许采集的判定，显式输入）。
pub fn type_gate(ability_available: bool, game_allows_harvest: bool) -> u32 {
    if !ability_available {
        return 0xdd;
    }
    game_allows_harvest as u32
}

/// 落账门结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropGate {
    /// 过（三条件全满足）。
    Ok,
    /// 拒（0xdd：空载/无落账建筑/非己方/无对应落点能力）。
    Reject,
}

/// 落账合法性门（`FUN_6f3e0f80`：carry≠0 ∧ 落账建筑在场 ∧ 己方 ∧
/// 对应落点能力〔木→`FUN_6f6525f0`/金→`FUN_6f6525d0`——建筑侧能力谓词，
/// 显式输入〕）。
pub fn drop_gate(
    carry_some: bool,
    dropoff_present: bool,
    own_building: bool,
    kind: CarryKind,
    has_drop_ability: bool,
) -> DropGate {
    if !carry_some || !dropoff_present || !own_building || !has_drop_ability {
        return DropGate::Reject;
    }
    let _ = kind;
    DropGate::Ok
}

/// 采集状态机相位（六段映射；②⑤的推进=显式到达输入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// 无订单。
    Idle,
    /// ②前往目标（矿/树）。
    ToSource,
    /// ③驻留（金=矿内；木=砍伐计时已布防）。
    AtSource,
    /// ⑤返程（携带非空，落账订单 0xd0032 已发）。
    Returning,
    /// ⑥落账点（距离已过——入账即触发）。
    AtDropoff,
}

/// 采集单位状态（载域定谳 e0258 §六表）。
#[derive(Debug, Clone, PartialEq)]
pub struct HarvestUnit {
    /// 所属玩家槽（unit+0x30）。
    pub owner: i32,
    /// 当前载荷量（+0x1c4 单格；金木不共存）。
    pub carry: i32,
    /// 载荷类型位状态（None=空载）。
    pub carry_kind: Option<CarryKind>,
    /// 载金上限（+0x194；赋值站点未定位=未决⑦，显式输入）。
    pub gold_cap: i32,
    /// 载木上限（+0x198）。
    pub lumber_cap: i32,
    /// 砍伐节奏秒（+0x1d4；装载时钳 ≥0.01）。
    pub lumber_pace: f32,
    /// 单次砍伐量（+0x1d8）。
    pub lumber_per_chop: i32,
    /// 矿内驻留位（+0x20 bit15；写方=矿侧，显式输入）。
    pub mine_residence: bool,
    /// 伐木中位（+0x20 bit14）。
    pub lumbering: bool,
    /// 目标（矿/树；失效=clear）。
    pub target: Option<u32>,
    /// 目标坐标（+0x180/+0x184；无目标停止推送 0xd016e 载荷）。
    pub target_pos: (f32, f32),
    /// 落账建筑目标。
    pub dropoff: Option<u32>,
    /// 订单状态对（能力记录 +0x1b8/+0x1bc；−1 哨兵复位）。
    pub order_state: (i32, i32),
    /// 订阅事件键集（订阅/退订直证面）。
    pub subscribed: std::collections::BTreeSet<u32>,
    /// 禁打断位（self[8]&0x40000000）。
    pub no_interrupt: bool,
    /// 相位。
    pub phase: Phase,
}

impl Default for HarvestUnit {
    fn default() -> Self {
        HarvestUnit {
            owner: 0,
            carry: 0,
            carry_kind: None,
            gold_cap: 0,
            lumber_cap: 0,
            lumber_pace: 0.0,
            lumber_per_chop: 0,
            mine_residence: false,
            lumbering: false,
            target: None,
            target_pos: (0.0, 0.0),
            dropoff: None,
            order_state: (-1, -1),
            subscribed: std::collections::BTreeSet::new(),
            no_interrupt: false,
            phase: Phase::Idle,
        }
    }
}

/// 装载结果（`FUN_6f3ddd60` 返 `cap <= cur+amount` 的「是否已满」）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadOutcome {
    /// 是否已满（cap ≤ 装后量）。
    pub full: bool,
    /// 实际装入量（钳位后）。
    pub loaded: i32,
    /// 异类型先清面（do_fx=0 不入账——勘误注记：载荷被丢弃）。
    pub dropped_previous: Option<CarryKind>,
}

/// 采集系统输出通知（journal 承载；不含位移——移动域边界）。
#[derive(Debug, Clone, PartialEq)]
pub enum HarvestNote {
    /// ②起步：订阅键+采集订阅标志（player+0x5c|=2）。
    Started { keys: Vec<u32> },
    /// 退订键。
    Unsubscribed { keys: Vec<u32> },
    /// 订阅键。
    Subscribed { keys: Vec<u32> },
    /// 推送返程订单（0xd0032）。
    ReturnOrderPushed,
    /// 推送事件键（0xd016e 带目标坐标）。
    EventPushed { key: u32, pos: (f32, f32) },
    /// 装载（amount/kind/满位）。
    Loaded {
        amount: i32,
        kind: CarryKind,
        full: bool,
    },
    /// 异类型载荷丢弃（do_fx=0 清面）。
    CarryDropped { kind: CarryKind, amount: i32 },
    /// 伐木计时布防（键 0xd01b2，节奏值）。
    ChopTimerArmed { pace: f32 },
    /// 树被砍表现（vt+0x120）。
    TreeChopped,
    /// 矿量耗尽面（两因）。
    ExhaustFace { reason: ExhaustReason },
    /// 入账（正账全开 (amt,1,1,1)）。
    Deposited { kind: CarryKind, amount: i32 },
    /// 入账尾继（amt>0 → FUN_6f3d8ae0(kind, 0)）。
    PostDeposit,
    /// 提示/音效 id（金 0x23/木 0x24/装载 '#'+type/落账 0x10,0x16）。
    Prompt { id: i32 },
    /// 订单状态复位（[0x6e]/[0x6f]=-1）。
    OrderStateReset,
    /// 落账门拒（0xdd）。
    DropGateRejected,
}

/// 耗尽面两因（§4.1：余量<1=矿量耗尽；时间/量比对失败=节奏不符）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExhaustReason {
    /// 矿量 <1。
    Depleted,
    /// 时间/量比对失败（矿量充足但节奏不符）。
    RhythmMismatch,
}

impl HarvestUnit {
    /// ④装载（`FUN_6f3ddd60(amount, type)` 全式）：
    /// amount==0→false；空载或同类型→叠加；**异类型→先清载荷**（
    /// `FUN_6f3eda10(0)`：raw 直证 do_fx=0 **不入账**——提示 id `'#'+type`
    /// 后直接清 carry；e0258 §八.3「静默入账」为读法勘误）；cap 钳位
    /// （金 +0x194/木 +0x198）；类型位写。
    pub fn load(&mut self, amount: i32, kind: CarryKind, notes: &mut Vec<HarvestNote>) -> bool {
        if amount == 0 {
            return false;
        }
        let mut cur = self.carry;
        let mut dropped = None;
        if cur != 0 && self.carry_kind != Some(kind) {
            // 异类型：静默清载荷（无 db10——勘误注记）。
            dropped = self.carry_kind;
            notes.push(HarvestNote::CarryDropped {
                kind: self.carry_kind.unwrap_or(kind),
                amount: cur,
            });
            cur = 0;
        } else if cur == 0 {
            notes.push(HarvestNote::Prompt {
                id: b'#' as i32 + (kind != CarryKind::Gold) as i32,
            });
        }
        let cap = match kind {
            CarryKind::Lumber => self.lumber_cap,
            CarryKind::Gold => self.gold_cap,
        };
        let full = cap <= cur + amount;
        cur = (cur + amount).min(cap);
        self.carry = cur;
        self.carry_kind = Some(kind);
        notes.push(HarvestNote::Loaded {
            amount: cur,
            kind,
            full,
        });
        let _ = dropped;
        full
    }

    /// ⑥入账（`FUN_6f3eda10(do_fx)` 全式）：amt=carry；0→返；
    /// 提示（金 0x23/木 0x24）+player vt+0x8c(4,0,1)；**do_fx=0→直接清
    /// carry 返**（raw 直证——不入账）；do_fx=1→木侧 `6f8a1480` 单位化旗
    /// →量:=1；`db10/db50(amt,1,1,1)` 正账全开（维护费/分享/统计随
    /// [`Economy::apply`] 全链）；amt>0→`6f3d8ae0` 尾继；清 carry。
    pub fn deposit(
        &mut self,
        eco: &mut Economy,
        one_unit_flag: bool,
        do_fx: bool,
        notes: &mut Vec<HarvestNote>,
        eco_notes: &mut Vec<LedgerNote>,
    ) -> i32 {
        let amt = self.carry;
        if amt == 0 {
            return 0;
        }
        let kind = self.carry_kind.unwrap_or(CarryKind::Gold);
        match kind {
            CarryKind::Gold => notes.push(HarvestNote::Prompt { id: 0x23 }),
            CarryKind::Lumber => notes.push(HarvestNote::Prompt { id: 0x24 }),
        }
        if !do_fx {
            // do_fx=0：不入账直接清（`goto LAB_6f3edb63`）。
            self.carry = 0;
            self.carry_kind = None;
            return 0;
        }
        let applied = match kind {
            CarryKind::Lumber if one_unit_flag => 1,
            CarryKind::Lumber => amt,
            CarryKind::Gold => amt,
        };
        let remaining = match kind {
            CarryKind::Gold => eco.gold_display(self.owner, applied, true, true, true, eco_notes),
            CarryKind::Lumber => {
                eco.lumber_display(self.owner, applied, true, true, true, eco_notes)
            }
        };
        notes.push(HarvestNote::Deposited {
            kind,
            amount: applied,
        });
        if remaining > 0 {
            notes.push(HarvestNote::PostDeposit);
        }
        self.carry = 0;
        self.carry_kind = None;
        remaining
    }

    /// ③→④金支取矿（`FUN_6f41ab80` 核：矿内驻留门+目标门+矿量读
    /// 〔目标单位 `'Agld'` 能力记录 +0x6c〕+请求量=载金上限〔单位化旗→1〕
    /// +取金核钳到矿量+装载二次钳+耗尽面）。
    ///
    /// `mine_amount`=目标矿当前余量（产品承载=`UnitRecord::resource_amount`）；
    /// 返=(实取量, 矿余量)。
    pub fn gold_take(
        &mut self,
        mine_amount: i32,
        one_unit_flag: bool,
        owner_is_player: bool,
        notes: &mut Vec<HarvestNote>,
    ) -> (i32, i32) {
        if !self.mine_residence {
            return (0, mine_amount); // +0x20 bit15 门未过。
        }
        if self.target.is_none() {
            return (0, mine_amount); // FUN_6f3fa8a0()==0。
        }
        let request = if one_unit_flag { 1 } else { self.gold_cap };
        // 取金核 6f5c8d80：钳到矿量（矿量随取扣减——取后复查 <1 直证）。
        let take = request.min(mine_amount);
        let remaining_mine = mine_amount - take;
        let full = self.load(take, CarryKind::Gold, notes);
        let _ = full;
        if take != 0 && owner_is_player {
            if remaining_mine < 1 {
                notes.push(HarvestNote::ExhaustFace {
                    reason: ExhaustReason::Depleted,
                });
            } else {
                // 时间/量比对失败支（节奏不符——同出口）。
                notes.push(HarvestNote::ExhaustFace {
                    reason: ExhaustReason::RhythmMismatch,
                });
            }
        }
        (take, remaining_mine)
    }

    /// ③→④木支砍伐计时到点（`FUN_6f3e79d0`：先重臂计时键 0xd01b2〔节奏
    /// 硬钳 ≥0.01〕；树有效性 `6f3e1ec0` 失效→0xdd 自然退出〔提示+0x10
    /// 号消息，不装载〕；有效→树被砍表现 vt+0x120+装载 `+0x1d8` 量+
    /// 伐木位 bit14）。
    pub fn lumber_chop(&mut self, tree_valid: bool, notes: &mut Vec<HarvestNote>) -> bool {
        // 重臂（体内首段：节奏钳→布防）。
        let pace = if self.lumber_pace < PACE_MIN {
            PACE_MIN
        } else {
            self.lumber_pace
        };
        notes.push(HarvestNote::ChopTimerArmed { pace });
        if !tree_valid {
            // 树失效：0xdd 面——提示链+0x10 号消息，不装载（自然退出）。
            notes.push(HarvestNote::Prompt { id: 0x10 });
            return false;
        }
        notes.push(HarvestNote::TreeChopped);
        self.load(self.lumber_per_chop, CarryKind::Lumber, notes);
        self.lumbering = true; // +0x20 |= 0x4000。
        true
    }

    /// ⑥落账到位序（`FUN_6f41b140`：目标失效或落账门拒→退订 0xd0150+
    /// 订单态复位+重订阅 {0xd0186,0xd0174}，不自动重选；过→订单 0xd0032+
    /// `deposit(1)`）。
    pub fn dropoff_arrival(
        &mut self,
        own_building: bool,
        has_drop_ability: bool,
        eco: &mut Economy,
        one_unit_flag: bool,
        notes: &mut Vec<HarvestNote>,
        eco_notes: &mut Vec<LedgerNote>,
    ) -> DropGate {
        let carry_some = self.carry != 0;
        let kind = self.carry_kind.unwrap_or(CarryKind::Gold);
        let gate = drop_gate(
            carry_some,
            self.dropoff.is_some(),
            own_building,
            kind,
            has_drop_ability,
        );
        match gate {
            DropGate::Ok => {
                notes.push(HarvestNote::ReturnOrderPushed);
                self.deposit(eco, one_unit_flag, true, notes, eco_notes);
                self.phase = Phase::Idle;
                self.dropoff = None;
            }
            DropGate::Reject => {
                for k in UNSUBSCRIBE_DROPOFF {
                    self.subscribed.remove(&k);
                }
                notes.push(HarvestNote::Unsubscribed {
                    keys: UNSUBSCRIBE_DROPOFF.to_vec(),
                });
                self.order_state = (-1, -1);
                notes.push(HarvestNote::OrderStateReset);
                notes.push(HarvestNote::DropGateRejected);
                for k in SUBSCRIBE_DROPOFF {
                    self.subscribed.insert(k);
                }
                notes.push(HarvestNote::Subscribed {
                    keys: SUBSCRIBE_DROPOFF.to_vec(),
                });
            }
        }
        gate
    }

    /// ②前往起步（金支 `6f3fae40` 首段：设目标+订阅五键+`player+0x5c|=2`；
    /// 运动需求=移动域——本模块只立相位）。
    pub fn start_to_source(&mut self, target: u32, pos: (f32, f32), notes: &mut Vec<HarvestNote>) {
        self.target = Some(target);
        self.target_pos = pos;
        for k in SUBSCRIBE_GOLD_START {
            self.subscribed.insert(k);
        }
        notes.push(HarvestNote::Started {
            keys: SUBSCRIBE_GOLD_START.to_vec(),
        });
        self.phase = Phase::ToSource;
    }

    /// 打断/停止（`FUN_6f3fbc40`：禁打断位 `self[8]&0x40000000` 置位→
    /// **不复位订单态**只做退订+重订阅；清位→复位+动画复位+计时清零
    /// 〔`6f675070(0)`〕+退订四键；有目标→重订阅采集键；无目标→推
    /// 0xd0032+0xd016e{目标坐标}）。
    pub fn stop(&mut self, notes: &mut Vec<HarvestNote>) {
        for k in UNSUBSCRIBE_STOP {
            self.subscribed.remove(&k);
        }
        notes.push(HarvestNote::Unsubscribed {
            keys: UNSUBSCRIBE_STOP.to_vec(),
        });
        if !self.no_interrupt {
            self.order_state = (-1, -1);
            notes.push(HarvestNote::OrderStateReset);
        }
        if self.target.is_some() {
            for k in SUBSCRIBE_RETARGET {
                self.subscribed.insert(k);
            }
            notes.push(HarvestNote::Subscribed {
                keys: SUBSCRIBE_RETARGET.to_vec(),
            });
        } else {
            notes.push(HarvestNote::ReturnOrderPushed);
            notes.push(HarvestNote::EventPushed {
                key: KEY_RETURN_PUSH,
                pos: self.target_pos,
            });
        }
        self.phase = Phase::Idle;
        self.lumbering = false;
    }

    /// 目标失效（上游订单派发负责重选——本面不自动重选；§八.4）。
    pub fn target_lost(&mut self, notes: &mut Vec<HarvestNote>) {
        self.target = None;
        self.mine_residence = false;
        notes.push(HarvestNote::OrderStateReset);
        self.order_state = (-1, -1);
    }

    /// H4：从 SLK 装载容量与砍伐参数（`DataC→+0x194`、`DataB→+0x198`、`DataA→+0x1d8`、`Dur→+0x1d4`）。
    pub fn apply_slk_load_data(&mut self, slk: &HarvestSlkData) {
        self.gold_cap = slk.data_c_gold_cap;
        self.lumber_cap = slk.data_b_lumber_cap;
        self.lumber_per_chop = slk.data_a_tree_dmg;
        self.lumber_pace = slk.dur_1d4;
    }

    /// H4：`AddGoldCap (0x6f3de190, vt+0x338)` 非零门升级加成。
    pub fn add_gold_cap(&mut self, delta: i32) -> bool {
        add_gold_cap_6f3de190(&mut self.gold_cap, delta)
    }

    /// H4：`AddLumberCap (0x6f3de1c0, vt+0x33c)` 非零门升级加成（`'rlum'` / `'Rhlh'`）。
    pub fn add_lumber_cap(&mut self, delta: i32) -> bool {
        add_lumber_cap_6f3de1c0(&mut self.lumber_cap, delta)
    }

    /// H4：置位 `0x40000000` 后摇等待锁（唯一写位点 `0x6f3edd14` + 挂 `0xd01bd`）。
    pub fn lock_backswing_0x40000000(&mut self) {
        self.no_interrupt = true;
    }

    /// H4：解除 `0x40000000` 后摇等待锁。
    pub fn unlock_backswing_0x40000000(&mut self) {
        self.no_interrupt = false;
    }

    /// H4：是否允许抢切下一目标（`0x6f3e1d20` / `0x6f3e1e5a` 门：后摇锁 `0x40000000` 置位时阻止切换）。
    pub fn can_switch_target(&self) -> bool {
        !self.no_interrupt
    }
}

/// 显式驱动输入（移动/计时/订单到达=调用方注入；本模块零自驱）。
#[derive(Debug, Clone, Copy)]
pub enum HarvestInput {
    /// ②到达目标（矿/树）。
    ArrivedAtSource,
    /// ④砍伐计时到点（树有效性=显式输入）。
    ChopTimerFired { tree_valid: bool },
    /// ⑤返程订单已发（携带非空后的落账订单 0xd0032）。
    ReturnStarted { dropoff: u32 },
    /// ⑥到达落账点（距离已过）。
    ArrivedAtDropoff {
        /// 落账建筑是否己方。
        own_building: bool,
        /// 建筑是否具备对应资源落点能力。
        has_drop_ability: bool,
    },
    /// 打断。
    Stop,
}

/// 单位采集系统（多单位；输入驱动）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HarvestSystem {
    /// 单位表（键=单位句柄）。
    pub units: std::collections::BTreeMap<u32, HarvestUnit>,
    /// `FUN_6f8a1480` 单位化旗（装载量强制 1——产品=显式输入）。
    pub one_unit_flag: bool,
}

impl HarvestSystem {
    /// 取单位状态（缺席即建）。
    pub fn unit(&mut self, handle: u32) -> &mut HarvestUnit {
        self.units.entry(handle).or_default()
    }

    /// 驱动一步（返回结构化结果；缺单位=结构化 None）。
    pub fn drive(
        &mut self,
        handle: u32,
        input: HarvestInput,
        eco: &mut Economy,
        notes: &mut Vec<HarvestNote>,
        eco_notes: &mut Vec<LedgerNote>,
    ) -> Option<DropGate> {
        let one = self.one_unit_flag;
        let unit = self.units.get_mut(&handle)?;
        match input {
            HarvestInput::ArrivedAtSource => {
                unit.phase = Phase::AtSource;
                None
            }
            HarvestInput::ChopTimerFired { tree_valid } => {
                unit.lumber_chop(tree_valid, notes);
                None
            }
            HarvestInput::ReturnStarted { dropoff } => {
                unit.dropoff = Some(dropoff);
                for k in SUBSCRIBE_DROPOFF {
                    unit.subscribed.insert(k);
                }
                notes.push(HarvestNote::Subscribed {
                    keys: SUBSCRIBE_DROPOFF.to_vec(),
                });
                unit.phase = Phase::Returning;
                None
            }
            HarvestInput::ArrivedAtDropoff {
                own_building,
                has_drop_ability,
            } => {
                unit.phase = Phase::AtDropoff;
                Some(unit.dropoff_arrival(
                    own_building,
                    has_drop_ability,
                    eco,
                    one,
                    notes,
                    eco_notes,
                ))
            }
            HarvestInput::Stop => {
                unit.stop(notes);
                None
            }
        }
    }
}

#[cfg(test)]
mod tests;
