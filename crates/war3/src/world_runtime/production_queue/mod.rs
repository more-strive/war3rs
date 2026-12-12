//! 生产队列世界模型（E-0256 消费刀二，2026-11-18 采集与生产窗；纯消费零新 job）。
//!
//! 可执行转录（`e0256.md` §二/§三/§四/§八 + 本窗对 raw dump
//! `evidence/parsers/_dump/e0258-g/0x6f3eeec0.c`〔入队真扣账站——
//! **闭合 e0256 沿留②**：训练/研究扣账时机=入队时〕与
//! `0x6f3dd7e0.c`〔取消/退款站——退款率=gameplay 常量
//! Train/Research/ReviveRefundRate〕的体级消费）：
//!
//! - **入队** [`ProductionQueue::enqueue`]（`FUN_6f3eeec0`）：门序（验价
//!   码〔研究=vt+0x300/训练=vt+0x348〕+科技门 vt+0x310+队列语境）→价格对
//!   读取（研究=`6f3dc150(techId)` 四出参〔含 costs-food 旗〕/训练=
//!   `6f3dc270(unitId)`）→**扣账 `db10/db50(−价, 0,0,0)`**（负值全关旗
//!   ——「先门→后扣」惯用形的真身）→预定格 `∓(costs_food?1:0)`〔ECX
//!   折叠格，身份未钉〕→**槽写入**（slot0 空位谓词 vt+0x324→slot0；
//!   否则首空槽扫描〔容量 +0xa0 内〕；单槽容量且 slot0 占用=不写）。
//! - **取消/退款** [`ProductionQueue::cancel`]（`FUN_6f3dd7e0(slot, …)`）：
//!   槽界门→研究族（`6f6ace60`）**无条件退款** ResearchRefundRate→训练族
//!   （`6f66ec30`）按 `this+0x9c` 位域〔bit=slot〕分叉：位清→退款
//!   TrainRefundRate〔或 revive 旗→ReviveRefundRate+`6f3dc270` 价〕；
//!   位置→预定格 +1（释放，无退款）→slot0 特例（vt+0x314 停当前+
//!   `6f400650`）vs 他槽（`6f359b00`）→槽清除 `FUN_6f3e9500(slot)`。
//!   退款=当前价×率/100（整数截断——价格/率域内与软浮点截断等价）。
//! - **人口门** [`target_order_gate`]（`FUN_6f3e00c0`=Queue +0x34c 目标单
//!   受理门）：目标缺失 0x15/**人口不足 7**（`单位类型粮耗+玩家食物占用 >
//!   FoodCeiling`——`FUN_6f029ec0` 闭 e0256 沿留④：常量钳 [1,300]、
//!   默认表显式输入）/科技前置 3/受理 0。
//! - **完成面** [`ProductionQueue::complete_head`]：**推进站未证**
//!   （e0256 负观察③——`FUN_6f471810` 唯一 caller=native，引擎不经该站
//!   推进；完成体未见=沿留③）——本面=调用方显式完成输入的承载：
//!   弹槽首+12 事件类锚记名（`production::prod_events`）+经实体工厂回调
//!   创建单位（`EntityStore` 第三源接口——不另立单位仓）。
//!
//! 复用 [`crate::world_runtime::production`]（同证据面既有转录：门序六站
//! `train_gate_with_target`/验价 `verify_cost`/队列常量/返码表）。

use crate::world_runtime::economy::{Economy, LedgerNote};
use crate::world_runtime::production::{self, CostPair};

/// E-0256 增补八（PO1）：生产真完成站 `0xd01c4 -> 0x6f3f0360`、排程站 START 三臂与取消站全额退款。
pub mod complete_station;
pub use complete_station::*;

/// 队列地址锚。
pub mod va {
    /// 入队真扣账站（训练/研究共体）。
    pub const FN_ENQUEUE: u32 = 0x6f3e_ee_c0;
    /// 取消/退款站。
    pub const FN_CANCEL_REFUND: u32 = 0x6f3d_d7e0;
    /// 目标单受理门（Queue +0x34c；人口门所在）。
    pub const FN_TARGET_ORDER_GATE: u32 = 0x6f3e_00c0;
    /// FoodCeiling 读取（缓存 DAT_6fb5930c）。
    pub const FN_FOOD_CEILING: u32 = 0x6f02_9ec0;
    /// 槽清除体。
    pub const FN_SLOT_CLEAR: u32 = 0x6f3e_9500;
    /// 退款率 gameplay 常量读取（FUN_6f02a4b0(name, 0)）。
    pub const FN_CONST_READ: u32 = 0x6f02_a4b0;
}

/// 退款率 gameplay 常量名（`FUN_6f02a4b0` 实参串）。
pub mod refund_rate_keys {
    /// 训练退款率。
    pub const TRAIN: &str = "TrainRefundRate";
    /// 研究退款率。
    pub const RESEARCH: &str = "ResearchRefundRate";
    /// 复活（英雄）退款率。
    pub const REVIVE: &str = "ReviveRefundRate";
}

/// 队列条目（槽内容；成本快照=退款基数外的当前价读数由取消时另行供给）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QueueEntry {
    /// 目标（单位/科技 fourCC）。
    pub target_id: u32,
    /// 已付价格对（显示域；e0256 §5.1 族价格读取面——数据域显式输入）。
    pub paid: CostPair,
    /// 价格读取器第四出参（costs-food 旗；入队预定格 ∓1 面）。
    pub costs_food: bool,
}

/// 生产事件类（12 锚 `production::prod_events` 的枚举面；发射站未定位=
/// e0256 §八沿留⑥——journal 锚记名承载，不接触发器 fire）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProdEventKind {
    /// 训练开始（CPlayerUnitTrainStartEventData）。
    TrainStart,
    /// 训练完成。
    TrainFinish,
    /// 训练取消。
    TrainCancel,
    /// 建造开始。
    ConstructStart,
    /// 建造完成。
    ConstructFinish,
    /// 建造取消。
    ConstructCancel,
    /// 升级开始。
    UpgradeStart,
    /// 升级完成。
    UpgradeFinish,
    /// 升级取消。
    UpgradeCancel,
    /// 研究开始。
    ResearchStart,
    /// 研究完成。
    ResearchFinish,
    /// 研究取消。
    ResearchCancel,
}

impl ProdEventKind {
    /// 事件类虚表锚（`production::prod_events` 表）。
    pub fn vtable_anchor(self) -> u32 {
        use crate::world_runtime::production::prod_events as pe;
        match self {
            ProdEventKind::TrainStart => pe::TRAIN_START_VT,
            ProdEventKind::TrainFinish => pe::TRAIN_FINISH_VT,
            ProdEventKind::TrainCancel => pe::TRAIN_CANCEL_VT,
            ProdEventKind::ConstructStart => pe::CONSTRUCT_START_VT,
            ProdEventKind::ConstructFinish => pe::CONSTRUCT_FINISH_VT,
            ProdEventKind::ConstructCancel => pe::CONSTRUCT_CANCEL_VT,
            ProdEventKind::UpgradeStart => pe::UPGRADE_START_VT,
            ProdEventKind::UpgradeFinish => pe::UPGRADE_FINISH_VT,
            ProdEventKind::UpgradeCancel => pe::UPGRADE_CANCEL_VT,
            ProdEventKind::ResearchStart => pe::RESEARCH_START_VT,
            // Finish/Cancel 研究锚=表尾两值（§八表 0x6f97256c/0x6f9725e8）。
            ProdEventKind::ResearchFinish => pe::RESEARCH_FINISH_VT,
            ProdEventKind::ResearchCancel => pe::RESEARCH_CANCEL_VT,
        }
    }

    /// 十一座生产事件发射站事件键（E-0256 增补八 §8.5；`0x80240..=0x8024a`）。
    /// `ConstructStart` 不在此 11 键单位级表内，诚实返回 `None`。
    pub fn event_key(self) -> Option<u32> {
        match self {
            ProdEventKind::ConstructCancel => Some(0x80240),
            ProdEventKind::ConstructFinish => Some(0x80241),
            ProdEventKind::UpgradeStart => Some(0x80242),
            ProdEventKind::UpgradeCancel => Some(0x80243),
            ProdEventKind::UpgradeFinish => Some(0x80244),
            ProdEventKind::TrainStart => Some(0x80245),
            ProdEventKind::TrainCancel => Some(0x80246),
            ProdEventKind::TrainFinish => Some(0x80247),
            ProdEventKind::ResearchStart => Some(0x80248),
            ProdEventKind::ResearchCancel => Some(0x80249),
            ProdEventKind::ResearchFinish => Some(0x8024a),
            ProdEventKind::ConstructStart => None,
        }
    }

    /// 十一座生产事件发射站入口 VA（E-0256 增补八 §8.5）。
    pub fn emitter_va(self) -> Option<u32> {
        self.event_key()
            .and_then(production::prod_events::emitter_by_key)
            .map(|e| e.emitter_va)
    }
}

/// 生产事件（journal 行）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProdEvent {
    /// 事件类。
    pub kind: ProdEventKind,
    /// 队列槽（完成/取消面）。
    pub slot: Option<usize>,
    /// 目标 id。
    pub target_id: u32,
}

/// 队列通知（journal 承载）。
#[derive(Debug, Clone, PartialEq)]
pub enum QueueNote {
    /// 事件发射（锚类记名）。
    Event(ProdEvent),
    /// 扣账（入队：负值全关旗）。
    Deducted { gold: i32, lumber: i32 },
    /// 退款（正账 (refund,0,0,0)）。
    Refunded { gold: i32, lumber: i32 },
    /// 预定格 ∓（入队 −(costs_food)/取消 +1；ECX 折叠格原向转录）。
    ReserveCell { delta: i32 },
    /// 槽写入。
    SlotWritten { slot: usize, target_id: u32 },
    /// 槽清除（FUN_6f3e9500）。
    SlotCleared { slot: usize },
    /// slot0 特例停当前（vt+0x314+FUN_6f400650）。
    StoppedCurrent,
    /// 他槽拆除面（FUN_6f359b00）。
    SlotDetached,
}

/// 生产建筑队列（训练 7 槽主队列 + 研究单槽；建造队列=单槽哨兵
/// e0256 §三——建造入口门已在 `production::build_order_gate`）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProductionQueue {
    /// 主队列 7 槽（+0xa4..+0xbc；None=空）。
    pub slots: [Option<QueueEntry>; production::QUEUE_CAPACITY],
    /// 研究单槽（建造/研究无容量常量=单槽哨兵）。
    pub research: Option<QueueEntry>,
    /// `this+0x9c` 位域（bit=槽；取消分叉判——语义=退款项分类候选，
    /// 原样承载）。
    pub reserve_bits: u32,
}

/// 入队门输入（`FUN_6f3eeec0` 头部门序的读数面）。
#[derive(Debug, Clone, Copy)]
pub struct EnqueueGate {
    /// 验价码（研究=vt+0x300/训练=vt+0x348 读数；0=过 8/9=金木不足）。
    pub verify_code: u32,
    /// 科技门（vt+0310≠0；0→不入队块）。
    pub tech_ok: bool,
    /// 队列语境（slot0 有项∨族旗——短路灯序的合并读数）。
    pub queue_context: bool,
}

/// 入队目标族。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnqueueTarget {
    /// 研究（param_2==0 支：价格=`6f3dc150(techId)` 四出参）。
    Research(u32),
    /// 训练（param_2≠0 支：价格=`6f3dc270(unitId)`）。
    Train(u32),
}

/// 入队结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnqueueOutcome {
    /// 受理（槽号）。
    Accepted(usize),
    /// 验价拒（透传码）。
    VerifyRejected(u32),
    /// 科技门拒。
    TechRejected,
    /// 队列满（容量 ≤1 且 slot0 占用=不写路径；或 7 槽满——
    /// 引擎返码面见 `production::train_ret`）。
    QueueFull,
}

impl ProductionQueue {
    /// slot0 空位谓词（`FUN_6f3ff8c0`：`return *(int*)(ECX+0xa4)!=0` 取反）。
    pub fn slot0_free(&self) -> bool {
        self.slots[0].is_none()
    }

    /// 首空槽（slot0 优先；否则 1..容量 扫描——`FUN_6f3eeec0` 尾段）。
    pub fn first_free_slot(&self) -> Option<usize> {
        if self.slot0_free() {
            return Some(0);
        }
        self.slots
            .iter()
            .position(|s| s.is_none())
            .map(|i| i.max(1))
    }

    /// 入队（`FUN_6f3eeec0` 全式：门→扣账→预定格→槽写入）。
    ///
    /// `price`=族价格读取面（显式输入：CostPair+costs_food）；扣账经
    /// [`Economy`]（负值 (−gold,0,0,0)/(−lumber,0,0,0)）；事件=Start 锚类。
    pub fn enqueue(
        &mut self,
        target: EnqueueTarget,
        gate: &EnqueueGate,
        price: CostPair,
        costs_food: bool,
        owner: i32,
        eco: &mut Economy,
        notes: &mut Vec<QueueNote>,
        eco_notes: &mut Vec<LedgerNote>,
    ) -> EnqueueOutcome {
        if gate.verify_code != 0 {
            return EnqueueOutcome::VerifyRejected(gate.verify_code);
        }
        if !gate.tech_ok {
            return EnqueueOutcome::TechRejected;
        }
        let _ = gate.queue_context; // 短路灯序合并读数（透传面）。
        let slot = if let EnqueueTarget::Research(_) = target {
            // 研究单槽：占用即不写（容量 ≤1 且 slot0 占用=返路径）。
            if self.research.is_some() {
                return EnqueueOutcome::QueueFull;
            }
            0
        } else {
            match self.first_free_slot() {
                Some(s) => s,
                None => return EnqueueOutcome::QueueFull,
            }
        };
        // 扣账：db10/db50 负值全关旗（入队时点——沿留②闭合）。
        if price.gold != 0 {
            eco.gold_display(owner, -price.gold, false, false, false, eco_notes);
        }
        if price.lumber != 0 {
            eco.lumber_display(owner, -price.lumber, false, false, false, eco_notes);
        }
        notes.push(QueueNote::Deducted {
            gold: price.gold,
            lumber: price.lumber,
        });
        // 预定格 −(costs_food?1:0)。
        if costs_food {
            let p = eco.ledger(owner);
            p.reserve_cell -= 1;
            notes.push(QueueNote::ReserveCell { delta: -1 });
        }
        // 槽写入。
        let entry = QueueEntry {
            target_id: match target {
                EnqueueTarget::Research(id) | EnqueueTarget::Train(id) => id,
            },
            paid: price,
            costs_food,
        };
        let kind = match target {
            EnqueueTarget::Research(_) => ProdEventKind::ResearchStart,
            EnqueueTarget::Train(_) => ProdEventKind::TrainStart,
        };
        match target {
            EnqueueTarget::Research(_) => self.research = Some(entry),
            EnqueueTarget::Train(_) => self.slots[slot] = Some(entry),
        }
        notes.push(QueueNote::SlotWritten {
            slot,
            target_id: entry.target_id,
        });
        notes.push(QueueNote::Event(ProdEvent {
            kind,
            slot: Some(slot),
            target_id: entry.target_id,
        }));
        EnqueueOutcome::Accepted(slot)
    }

    /// 取消/退款（`FUN_6f3dd7e0(slot, param_2, param_3)` 全式）。
    ///
    /// `rates`=三退款率（Train/Research/Revive；`FUN_6f02a4b0(name,0)`
    /// 常量读数）；`current_price`=当前价对（退款基数=当前价非已付快照）；
    /// `revive`=revive 旗（训练族内 `6f1b9690` 链读数——Revive 价分支）。
    /// 返=Some(())（槽界外=None——`in_ECX[0x28] <= param_1` 早退）。
    #[allow(clippy::too_many_arguments)]
    pub fn cancel(
        &mut self,
        slot: usize,
        research_family: bool,
        train_family: bool,
        revive: bool,
        rates: RefundRates,
        current_price: CostPair,
        owner: i32,
        eco: &mut Economy,
        notes: &mut Vec<QueueNote>,
        eco_notes: &mut Vec<LedgerNote>,
    ) -> Option<()> {
        let research_entry = self.research;
        let train_entry = self.slots.get(slot).copied().flatten();
        let entry = if research_family {
            research_entry
        } else {
            train_entry
        }?;
        // 研究族：无条件退款（ResearchRefundRate）。
        if research_family {
            self.refund(owner, rates.research, current_price, eco, notes, eco_notes);
        }
        // 训练族：+0x9c 位域分叉。
        if train_family {
            let bit_set = self.reserve_bits & (1 << (slot & 0x1f)) != 0;
            if !bit_set {
                let rate = if revive { rates.revive } else { rates.train };
                self.refund(owner, rate, current_price, eco, notes, eco_notes);
            } else {
                let p = eco.ledger(owner);
                p.reserve_cell += 1; // 释放（无退款）。
                notes.push(QueueNote::ReserveCell { delta: 1 });
            }
        }
        // 槽位收尾：slot0 特例 vs 他槽；槽清除。
        if slot == 0 {
            notes.push(QueueNote::StoppedCurrent);
        } else {
            notes.push(QueueNote::SlotDetached);
        }
        if research_family {
            self.research = None;
        } else {
            self.slots[slot] = None;
        }
        notes.push(QueueNote::SlotCleared { slot });
        let kind = if research_family {
            ProdEventKind::ResearchCancel
        } else if revive {
            ProdEventKind::TrainCancel
        } else {
            ProdEventKind::TrainCancel
        };
        notes.push(QueueNote::Event(ProdEvent {
            kind,
            slot: Some(slot),
            target_id: entry.target_id,
        }));
        Some(())
    }

    /// 退款原语（正账 `(refund,0,0,0)`；refund=当前价×率/100——整数截断
    /// 与软浮点截断在价格/率域内等价〔乘积 <2²⁴ 精确、/100 小数部
    /// k/100<0.99 不跨整〕）。
    fn refund(
        &mut self,
        owner: i32,
        rate: i32,
        price: CostPair,
        eco: &mut Economy,
        notes: &mut Vec<QueueNote>,
        eco_notes: &mut Vec<LedgerNote>,
    ) {
        let gold = ((price.gold as i64) * (rate as i64) / 100) as i32;
        let lumber = ((price.lumber as i64) * (rate as i64) / 100) as i32;
        if gold != 0 {
            eco.gold_display(owner, gold, false, false, false, eco_notes);
        }
        if lumber != 0 {
            eco.lumber_display(owner, lumber, false, false, false, eco_notes);
        }
        notes.push(QueueNote::Refunded { gold, lumber });
    }

    /// 完成面（**推进站未证**——e0256 负观察③：引擎不由已证站推进；
    /// 本面=调用方显式完成输入）：弹槽首+Finish 锚类事件+经工厂回调
    /// 创建单位（实体接口——`EntityStore::instantiate_script_unit` 第三源）。
    ///
    /// 返=Some(创建产物)（空队列=None——无完成可言）。
    pub fn complete_head<F, T>(
        &mut self,
        research_family: bool,
        factory: F,
        notes: &mut Vec<QueueNote>,
    ) -> Option<T>
    where
        F: FnOnce(u32) -> T,
    {
        let entry = if research_family {
            self.research.take()
        } else {
            self.slots.first_mut().and_then(|s| s.take())
        }?;
        let made = factory(entry.target_id);
        let kind = if research_family {
            ProdEventKind::ResearchFinish
        } else {
            ProdEventKind::TrainFinish
        };
        notes.push(QueueNote::SlotCleared { slot: 0 });
        notes.push(QueueNote::Event(ProdEvent {
            kind,
            slot: Some(0),
            target_id: entry.target_id,
        }));
        Some(made)
    }
}

/// 三退款率（gameplay 常量读数）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefundRates {
    /// TrainRefundRate（%）。
    pub train: i32,
    /// ResearchRefundRate（%）。
    pub research: i32,
    /// ReviveRefundRate（%）。
    pub revive: i32,
}

// ===== E-0256 增补七（2026-11-20 w43 R3：vt+0x32c 队首推进校验槽） =====

/// vt+0x32c 转发桩（0x6f39c950：`mov eax,[ecx]; push 0; call
/// [eax+0x32c]; ret`——call@0x6f39c954=**虚槽桩农场**成员〔0x6f39c8c0..
/// 0x6f39c980 带：8×恒真桩+3×域测试桩+本桩+2×域对象桩——Instance
/// Generator 模板墙实体；块边界手解=e0256i read_bytes〕；与
/// FUN_6f3ff8a0（BuildQueue +0x324 内联形态）同构对偶）。
pub const FN_VT32C_THUNK: u32 = 0x6f39_c950;
/// BuildQueue vt+0x32c 槽值（FUN_6f4002d0=恒 0——建造出队恒放行）。
pub const VT32C_BUILDQUEUE_RET: i32 = 0;
/// Queue vt+0x32c 槽值（FUN_6f41bd40=恒 0x2100001——常量返回，
/// 语义未证如实承载）。
///
/// E-0256 增补九对合（WSIM-W11 消费对齐）：值语义静态到顶——imm32
/// `0x2100001` 五形（B8/3D/81F8/05/2D）全域零命中＝无比较消费方；
/// callers(FUN_6f41bd40)=[]、桩 0x6f39c950 xrefs=[]；xrefs={0x6f9a9910
/// 槽唯一}＝零运行期写方（vtable 镜像常量）。勘误候选二（对增补五
/// 「0x6f39c954 唯一真站」）：`FF ?? 2C 03 00 00` 全带 51 站甄别＝真
/// call [reg+0x32c] 站 42＋伪影 9（push/inc/mov 字节族；本桩站 0x6f39c954
/// 属 not_in_proc 标注、桩体在档不变）。事件锚：FUN_6f406410（0xd01c1→
/// vt+0x32c(param) 返值透传）/FUN_6f406900（0xd0166→返值丢弃）——Queue
/// 恒返非零×Research「0=放行/0xdd/8/9=错误码」并存，返值消费在泵上游。
/// 槽字面地址 0x6f9a9910=槽数据位置非 vt 基址（vt 基=0x6f9a95e4——增补九
/// 勘误候选一记法对齐）。
///
/// **解锁项已闭（E-0256 增补十〔WSIM-EV13 R256〕；R257 落注）**：全 .text
/// 真 `call [reg+0x32c]` 站 census=45（capstone 甄别；带内 42＋带外 3=
/// 0x6f89ff66/0x6f8a0521/0x6f8a1726）；消费形四类（call 后 EAX 首用）＝Z
/// 零/非零门 28／P 透传 5／D 丢弃 4／V 值用 8；类面五槽直读（Queue=
/// FUN_6f41bd40 恒 0x2100001〔唯一引用 0x6f9a9910〕/BuildQueue=FUN_6f4002d0
/// 恒 0/Research=FUN_6f3dcb10 0/0xdd/8/9/BaseSell vt 0x6f9ab180 +0x32c=
/// FUN_6f41c9e0 槽定时器到期派发返 1/HarvestBase vt 0x6f99d580 +0x32c=
/// FUN_6f41adc0〔thunk FUN_6f3e7dd0〕）；事件锚两体补全（子类 slot3 覆写
/// FUN_6f407cd0/FUN_6f407f90＝id<0xc||id==0xd01c1→透传基类/FUN_6f588540=
/// default→FUN_6f406900；Agile fire 体 FUN_6f0370f0 不读 observer 返值＝
/// 事件链级返值死值）；代表宿主 FUN_6f3a9d20（命令卡训练键使能；同构
/// FUN_6f3ad030：`vt[0x32c](0)!=0→错` 三态键写 [+0x138]/[+0x130]/[+0x134]）
/// ＝Queue 恒返 0x2100001≠0 恒走「拒」支静态到顶维持；0x2100001 业务名
/// 静态到顶维持（语义未证如实承载）。
///
/// **级联上壳三体已闭（E-0256 增补十一〔WSIM-EV14 R258〕；R259 落注）**：
/// FUN_6f407cd0←恰一 caller FUN_6f406c70（`[p+8]==0x80261/0xd01a2` 臂返 1＋
/// else 透传；vt 槽 0x6f9ac248 承载）；FUN_6f406ae0←恰一 caller FUN_6f406a00
/// （xrefs 0x6f4068cc＋vt 槽 0x6f99dc3c）；FUN_6f4068b0（0xd0182/0xd0183/
/// 0xd0191 臂＋else 透传 FUN_6f406a00；vt 槽 0x6f99df94 承载）＝链顶三层
/// 「壳臂返 1＋缺省透传」形，返值级级原样上返至 InstanceGenerator 族 vt 槽
/// ＝增补十消费形 P 透传类的宿主壳（Z/P/D/V 计数不变）。外层 vt COL→TD
/// 双通道对合＝{0x6fa8ff50→TD 0x6fb9242c／0x6fa8bb08→TD 0x6fb90868}=
/// '.?AV?$InstanceGenerator@VCAbilit…'（模板生成器联名）——增补十
/// 「CAbilityBaseSell vt 0x6f9ab180 slot3/HarvestBase slot3」＝内层 +0x10
/// 子对象 vt 命名，复合 vt 簇双身份站坐标两读法不冲突（0x6f9ab18c=外层
/// +0x1c=内层 slot3）。体级补钉＝FUN_6f407cd0（12 组白名单扫描∧FUN_6f63bb40
/// 门→退款 FUN_6f23db10/6f23db50→售卖距离门 FUN_6f5e35e0＋收物门
/// FUN_6f651470）/FUN_6f407f90（FUN_6f66ec30 训练族门→FUN_6f650cb0 产出→
/// FUN_6f65a140 落地 0x502→退款三连→FUN_6f46f440('Aneu')→FUN_6f3f9370
/// GetBuyer），两体缺省臂＝基类原样透传。
pub const VT32C_QUEUE_RET: i32 = 0x0210_0001;

/// Research vt+0x32c 队首推进前置校验（FUN_6f3dcb10 体序直录）：
/// 依赖门（FUN_6f6ace60==0→**0xdd**——增补段三科技依赖迭代体）→
/// FUN_6f1c3330（世界编排族）+FUN_6f6ac3c0→门一（FUN_6f6ac570 域
/// vs FUN_6f039860 读 /10——读<需求→**8**）→门二（FUN_6f6ad240 域
/// vs 读 /10→**9**）→0 放行。两门域语义未证（8/9=E-0256 §4 返码
/// 分层已登记族成员）——`domain1_ok`/`domain2_ok` 显式输入承载。
pub fn research_advance_gate(deps_met: bool, domain1_ok: bool, domain2_ok: bool) -> i32 {
    if !deps_met {
        return 0xdd;
    }
    if !domain1_ok {
        return 8;
    }
    if !domain2_ok {
        return 9;
    }
    0
}

/// 目标单受理门（`FUN_6f3e00c0`=Queue +0x34c：订单族门〔`FUN_6f3ffff0`
/// →thunk `6f31f800`→`FUN_6f3dd040` 链——体未 dump，族属=显式输入；
/// 体内 `order−0xd003b` 为下游单位槽索引算术非族过滤〕+目标活性〔+agl
/// tag+活门〕+归属门→目标项缺失 **0x15**→**人口门 7**（`单位类型粮耗
/// FUN_6f662960 + 玩家食物占用 FUN_6f247d20 > FoodCeiling FUN_6f029ec0`）
/// →科技前置 **3**→受理 0；通用拒 0xdd）。
///
/// 读数面显式输入（域数据体未逐不推导）；`food_ceiling`=
/// [`crate::world_runtime::economy::food_ceiling`]。
pub fn target_order_gate(
    order_in_target_family: bool,
    target_active: bool,
    owner_resolved: bool,
    target_item_present: bool,
    unit_type_food_used: i32,
    player_food_used: i32,
    food_ceiling: i32,
    tech_gate_ok: bool,
) -> u32 {
    if !target_active || !owner_resolved {
        return 0xdd;
    }
    if !order_in_target_family {
        return 0xdd;
    }
    if !target_item_present {
        return 0x15;
    }
    if unit_type_food_used != 0 && food_ceiling < unit_type_food_used + player_food_used {
        return 7; // 人口不足。
    }
    if !tech_gate_ok {
        return 3; // 前置不足。
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_runtime::economy::player_state;

    fn price(g: i32, l: i32) -> CostPair {
        CostPair { gold: g, lumber: l }
    }

    fn gate_ok() -> EnqueueGate {
        EnqueueGate {
            verify_code: 0,
            tech_ok: true,
            queue_context: true,
        }
    }

    #[test]
    fn enqueue_deducts_at_accept_and_writes_slot0() {
        // 沿留②闭合面：入队=验价过→负扣→预定格→slot0。
        let mut q = ProductionQueue::default();
        let mut eco = Economy::default();
        eco.ledger(0).gold = 10_000;
        eco.ledger(0).lumber = 5_000;
        eco.ledger(0).own_slot = 0;
        let mut n = Vec::new();
        let mut en = Vec::new();
        let out = q.enqueue(
            EnqueueTarget::Train(u32::from_be_bytes(*b"hpea")),
            &gate_ok(),
            price(90, 30),
            true,
            0,
            &mut eco,
            &mut n,
            &mut en,
        );
        assert_eq!(out, EnqueueOutcome::Accepted(0), "slot0 空位谓词→slot0");
        let p = eco.peek(0).unwrap();
        assert_eq!(p.gold, 10_000 - 900, "扣 90 显示（负值全关旗）");
        assert_eq!(p.lumber, 5_000 - 300);
        assert_eq!(p.gold_gathered, 0, "扣费不动累计格");
        assert_eq!(p.reserve_cell, -1, "costs_food → 预定格 −1");
        assert!(n.iter().any(|x| matches!(
            x,
            QueueNote::Event(ProdEvent {
                kind: ProdEventKind::TrainStart,
                slot: Some(0),
                ..
            })
        )));
        assert_eq!(
            ProdEventKind::TrainStart.vtable_anchor(),
            production::prod_events::TRAIN_START_VT
        );
    }

    #[test]
    fn enqueue_first_free_slot_and_full() {
        let mut q = ProductionQueue::default();
        for i in 0..production::QUEUE_CAPACITY {
            q.slots[i] = Some(QueueEntry {
                target_id: i as u32,
                paid: price(0, 0),
                costs_food: false,
            });
        }
        assert_eq!(q.first_free_slot(), None, "7 槽满");
        let mut eco = Economy::default();
        let mut n = Vec::new();
        let mut en = Vec::new();
        let out = q.enqueue(
            EnqueueTarget::Train(1),
            &gate_ok(),
            price(0, 0),
            false,
            0,
            &mut eco,
            &mut n,
            &mut en,
        );
        assert_eq!(out, EnqueueOutcome::QueueFull);
        // slot0 占用、slot1 空 → 首空槽=1。
        q.slots[1] = None;
        assert_eq!(q.first_free_slot(), Some(1));
        // 验价拒透传（8=金不足）。
        let g8 = EnqueueGate {
            verify_code: 8,
            ..gate_ok()
        };
        let out = q.enqueue(
            EnqueueTarget::Train(2),
            &g8,
            price(0, 0),
            false,
            0,
            &mut eco,
            &mut n,
            &mut en,
        );
        assert_eq!(out, EnqueueOutcome::VerifyRejected(8));
        // 科技门拒。
        let g3 = EnqueueGate {
            tech_ok: false,
            ..gate_ok()
        };
        assert_eq!(
            q.enqueue(
                EnqueueTarget::Train(2),
                &g3,
                price(0, 0),
                false,
                0,
                &mut eco,
                &mut n,
                &mut en
            ),
            EnqueueOutcome::TechRejected
        );
    }

    #[test]
    fn research_enqueue_uses_research_slot() {
        let mut q = ProductionQueue::default();
        let mut eco = Economy::default();
        eco.ledger(1).gold = 5_000;
        eco.ledger(1).own_slot = 1;
        let mut n = Vec::new();
        let mut en = Vec::new();
        let out = q.enqueue(
            EnqueueTarget::Research(u32::from_be_bytes(*b"Rhme")),
            &gate_ok(),
            price(100, 150),
            false,
            1,
            &mut eco,
            &mut n,
            &mut en,
        );
        assert_eq!(out, EnqueueOutcome::Accepted(0));
        assert!(q.research.is_some(), "研究单槽");
        assert!(q.slots[0].is_none(), "训练主队列不写");
        assert!(n.iter().any(|x| matches!(
            x,
            QueueNote::Event(ProdEvent {
                kind: ProdEventKind::ResearchStart,
                ..
            })
        )));
    }

    #[test]
    fn cancel_refunds_by_rate_and_releases() {
        // 位清→退款（TrainRefundRate 100% 全退）；位置→预定格 +1 无退款。
        let mut q = ProductionQueue::default();
        q.slots[0] = Some(QueueEntry {
            target_id: 7,
            paid: price(90, 30),
            costs_food: true,
        });
        let mut eco = Economy::default();
        eco.ledger(0).own_slot = 0;
        let rates = RefundRates {
            train: 100,
            research: 100,
            revive: 100,
        };
        let mut n = Vec::new();
        let mut en = Vec::new();
        assert!(q
            .cancel(
                0,
                false,
                true,
                false,
                rates,
                price(90, 30),
                0,
                &mut eco,
                &mut n,
                &mut en
            )
            .is_some());
        let p = eco.peek(0).unwrap();
        assert_eq!(p.gold, 900, "当前价 90×100% 退");
        assert_eq!(p.lumber, 300);
        assert_eq!(p.reserve_cell, 0, "位清支=只退款（预定格不动）");
        assert!(q.slots[0].is_none(), "槽清除");
        assert!(n.iter().any(|x| matches!(
            x,
            QueueNote::Refunded {
                gold: 90,
                lumber: 30
            }
        )));
        assert!(
            n.iter().any(|x| matches!(x, QueueNote::StoppedCurrent)),
            "slot0 特例"
        );
        // 位置→释放无退款。
        let mut q2 = ProductionQueue::default();
        q2.slots[1] = Some(QueueEntry {
            target_id: 8,
            paid: price(50, 0),
            costs_food: true,
        });
        q2.reserve_bits = 1 << 1;
        let mut eco2 = Economy::default();
        eco2.ledger(0).own_slot = 0;
        let mut n2 = Vec::new();
        let mut en2 = Vec::new();
        q2.cancel(
            1,
            false,
            true,
            false,
            rates,
            price(50, 0),
            0,
            &mut eco2,
            &mut n2,
            &mut en2,
        );
        let p2 = eco2.peek(0).unwrap();
        assert_eq!(p2.gold, 0, "位置=无退款");
        assert_eq!(p2.reserve_cell, 1, "预定格 +1 释放");
        assert!(n2.iter().any(|x| matches!(x, QueueNote::SlotDetached)));
    }

    #[test]
    fn cancel_partial_rate_truncates() {
        // 90×75%=67.5 → 截断 67（整数域与软浮点截断等价注记）。
        let mut q = ProductionQueue::default();
        q.slots[0] = Some(QueueEntry {
            target_id: 9,
            paid: price(90, 0),
            costs_food: false,
        });
        let mut eco = Economy::default();
        eco.ledger(0).own_slot = 0;
        let rates = RefundRates {
            train: 75,
            research: 50,
            revive: 100,
        };
        let mut n = Vec::new();
        let mut en = Vec::new();
        q.cancel(
            0,
            false,
            true,
            false,
            rates,
            price(90, 0),
            0,
            &mut eco,
            &mut n,
            &mut en,
        );
        assert!(n.iter().any(|x| matches!(
            x,
            QueueNote::Refunded {
                gold: 67,
                lumber: 0
            }
        )));
        assert_eq!(eco.peek(0).unwrap().gold, 670);
        // 研究族 50%。
        let mut q2 = ProductionQueue::default();
        q2.research = Some(QueueEntry {
            target_id: 1,
            paid: price(100, 40),
            costs_food: false,
        });
        let mut n2 = Vec::new();
        let mut en2 = Vec::new();
        q2.cancel(
            0,
            true,
            false,
            false,
            rates,
            price(100, 40),
            0,
            &mut eco,
            &mut n2,
            &mut en2,
        );
        assert!(n2.iter().any(|x| matches!(
            x,
            QueueNote::Refunded {
                gold: 50,
                lumber: 20
            }
        )));
    }

    #[test]
    fn food_gate_codes() {
        // 0x15 目标缺失 / 7 人口不足 / 3 前置 / 0 受理 / 0xdd 通用拒。
        let g = |food_type: i32, food_used: i32, ceiling: i32, tech: bool| {
            target_order_gate(true, true, true, true, food_type, food_used, ceiling, tech)
        };
        assert_eq!(g(1, 10, 100, true), 0, "10+1 ≤ 100");
        assert_eq!(g(5, 96, 100, true), 7, "96+5 > 100 人口不足");
        assert_eq!(g(0, 999, 1, true), 0, "粮耗 0=跳过人口门（iVar5≠0 门）");
        assert_eq!(g(1, 10, 100, false), 3, "前置不足");
        assert_eq!(
            target_order_gate(true, true, true, false, 1, 10, 100, true),
            0x15,
            "目标项缺失"
        );
        assert_eq!(
            target_order_gate(false, true, true, true, 1, 10, 100, true),
            0xdd,
            "订单族门（FUN_6f3ffff0 链读数）"
        );
        assert_eq!(
            target_order_gate(true, false, true, true, 1, 10, 100, true),
            0xdd,
            "目标失活"
        );
    }

    #[test]
    fn complete_head_explicit_face() {
        // 完成面=显式输入承载（推进站未证注记）；经工厂创建单位。
        let mut q = ProductionQueue::default();
        q.slots[0] = Some(QueueEntry {
            target_id: u32::from_be_bytes(*b"hpea"),
            paid: price(90, 30),
            costs_food: true,
        });
        let mut n = Vec::new();
        let made: u32 = q
            .complete_head(false, |id| id + 1, &mut n)
            .expect("槽首完成");
        assert_eq!(
            made,
            u32::from_be_bytes(*b"hpea") + 1,
            "工厂回调收到目标 id"
        );
        assert!(q.slots[0].is_none());
        assert!(n.iter().any(|x| matches!(
            x,
            QueueNote::Event(ProdEvent {
                kind: ProdEventKind::TrainFinish,
                ..
            })
        )));
        // 空队列=None。
        assert!(q.complete_head::<_, u32>(false, |id| id, &mut n).is_none());
    }

    #[test]
    fn queue_economy_roundtrip_with_upkeep_zero() {
        // 入队扣→取消全退：账本回环（无维护费面=退款零旗不触费率格）。
        let mut q = ProductionQueue::default();
        let mut eco = Economy::default();
        eco.ledger(0).gold = 9_000; // 显示 900。
        eco.ledger(0).own_slot = 0;
        let mut n = Vec::new();
        let mut en = Vec::new();
        q.enqueue(
            EnqueueTarget::Train(1),
            &gate_ok(),
            price(90, 0),
            false,
            0,
            &mut eco,
            &mut n,
            &mut en,
        );
        assert_eq!(eco.peek(0).unwrap().gold, 8_100);
        let mut n2 = Vec::new();
        let mut en2 = Vec::new();
        q.cancel(
            0,
            false,
            true,
            false,
            RefundRates {
                train: 100,
                research: 100,
                revive: 100,
            },
            price(90, 0),
            0,
            &mut eco,
            &mut n2,
            &mut en2,
        );
        assert_eq!(eco.peek(0).unwrap().gold, 9_000, "100% 退款回环");
        assert_eq!(
            eco.peek(0)
                .unwrap()
                .get_player_state(player_state::RESOURCE_GOLD),
            900
        );
    }
}
