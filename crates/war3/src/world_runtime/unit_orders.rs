//! 单位命令执行域（E-0250 主班+增补班消费；P2 写码班线C，2026-11-17，纯消费
//! 零新取证）。
//!
//! 消费 E-0250 事实A/J/K 的接单集合、记录字段与位置写原语。
//! 接单成功不代表执行成功：位移合成、停止/驻守执行边、周期调度、位置通知
//! 同步均未闭合（R-UC-1..4/R-UM-1..5）；tick 只返回结构化 Pending，零写位。
//! 不生成方向×速度×时间的替代公式，不接客户端世界 tick，不推导寻路算法。

use std::collections::BTreeMap;

// ===== VA/常量锚（E-0250 主班+增补班 raw 钉值；只锚证据面） =====

/// 点单推入原语（thiscall ECX=单位；事实A）。
pub const FN_PUSH_POINT: u32 = 0x6f68_0620;
/// 立即单推入原语（事实A）。
pub const FN_PUSH_IMMEDIATE: u32 = 0x6f68_0540;
/// 即时点单推入原语（事实A）。
pub const FN_PUSH_INSTANT_POINT: u32 = 0x6f68_06d0;
/// 移动订单执行挂点（thiscall ECX=运动组件；事实H）。
pub const FN_MOVE_EXEC_HOOK: u32 = 0x6f11_fde0;
/// 施加体（事实M）。
pub const FN_APPLY_STEP: u32 = 0x6f11_fba0;
/// 步进计算体（事实M 八步）。
pub const FN_STEP_MATH: u32 = 0x6f11_ff20;
/// 位置写链内层（事实B：+0x78/7c 写+vt 槽21 通知）。
pub const FN_POS_WRITE: u32 = 0x6f10_cb20;
/// 位置变更通知槽（提供者 vt+0x54=槽 21；事实B）。
pub const PROVIDER_NOTIFY_SLOT: u32 = 21;
/// 世界→格换算（事实D：col/row=round((x−X0)×1/128+0.5)）。
pub const FN_WORLD_TO_GRID: u32 = 0x6f72_31a0;
/// CAbilityMove vtable（RTTI 直证 TD 0x6fba9940→COL 0x6fabb644；事实J）。
pub const VT_CABILITY_MOVE: u32 = 0x6fa3_4fd8;
/// 订单名表 .rdata 基（事实K：attack@+0x00/move@+0x2c/patrol@+0x3c/
/// holdposition@+0x44/stop@+0x60…）。
pub const ORDER_NAME_TABLE: u32 = 0x6f9a_cac0;
/// 到期批处理（事实L：mgr+0x68/+0x110 时间键控队列三步族）。
pub const FN_DUE_BATCH: u32 = 0x6f02_eef0;
/// 运动内部事件键（事实L：FUN_6f773bf0 param_7→尾 FUN_6f039010 事件）。
pub const MOTION_EVENT_KEY: u32 = 0xd019c;
/// ε 吸附阈值 DAT_6fb59398（事实M 引值 9.77e-4）。
pub const SNAP_EPSILON: f32 = 9.77e-4;
/// BSS 运行期值锚（磁盘零镜像警示沿用 E-0240 口径——值=显式供给不入常量）：
/// `DAT_6fbc6a48`=步进门（量纲 Δt² 候选）、`DAT_6fbc6a4c`=邻域乘窗（R-UM-2）、
/// `FUN_6f1064a0` 返回+0x48=步长夹取成员（运行期域）。

/// 订单 id：未/尾（记录 +0x24 0xffffffff；事实A）。
pub const ORDER_NONE: u32 = 0xffff_ffff;
/// 订单 id：move（点集成员；名↔id 对合注记=社区值+名表锚，赋值规则=沿留⑬）。
pub const ORDER_MOVE: u32 = 0xd0012;
/// 订单 id：stop（`FUN_6f680540` 前置门恒受理不入队；asm 直证+名表注记沿留⑬）。
pub const ORDER_STOP: u32 = 0xd0005;
/// 订单 id：holdposition（立即插队接受集成员；同上注记）。
pub const ORDER_HOLD: u32 = 0xd0016;
/// 订单 id：stop 邻位（asm 直证 {0xd0004,0xd0005} 前置门对；0xd0004=死亡门
/// 支；名↔id 注记张力【0xd0004=stop 社区值 vs asm 0xd0005 恒受理】如实并档）。
pub const ORDER_STOP_NEIGHBOR: u32 = 0xd0004;

/// 点单插队接受集（vt+0x300=FUN_6f5de360；事实J/V10）。
pub const POINT_INSERT_SET: &[u32] = &[
    0xd0012, 0xd0014, 0xd0016, 0xd0017, 0xd0002, 0xd0003, 0xd000f,
];
/// 立即单插队接受集（vt+0x304=FUN_6f5de320；事实J/V10）。
pub const IMMEDIATE_INSERT_SET: &[u32] = &[0xd0019, 0xd0012, 0xd0016, 0xd0017];
/// 点单 owner 支集（vt+0x25c 基推入失败 ∧ id∈此集→owner vt+0xec→FUN_6f1ccf30
/// 校验→0/0xdd；校验体未逐句=Unclosed 臂）。
pub const POINT_OWNER_SUPPORT_SET: &[u32] = &[0xd0002, 0xd0003, 0xd000f];
/// 立即单 owner 支集（vt+0x264 同构；事实J）。
pub const IMMEDIATE_OWNER_SUPPORT_SET: &[u32] = &[0xd0012, 0xd0016, 0xd0017, 0xd0019];

/// 返码：受理。
pub const ORDER_ACCEPTED: u32 = 0;
/// 返码：能力层拒（插队失败 ∧ vt+0x268 队空谓词假；事实J 三码分层）。
pub const ORDER_REJECT_CAPABILITY: u32 = 0xb8;
/// 返码：消费层计数解码拒（rec+0x3c/40/44；计数写方=沿留⑫）。
pub const ORDER_REJECT_QUEUE_COUNT: u32 = 0xb9;
/// 返码：未识别（掩码门关/不在接受集/owner 校验败/0xd0004 死亡门；事实A/J/K）。
pub const ORDER_REJECT_UNRECOGNIZED: u32 = 0xdd;

// ===== 订单记录（CAbilityMove 族模型） =====

/// CAbilityMove 订单记录模型（事实A SOrder 形+事实J 类定谳；字段名=偏移）。
#[derive(Debug, Clone, PartialEq)]
pub struct CUnitOrderRecord {
    /// +0x24 当前订单 id（0xffffffff=无/尾）。
    pub current_id: u32,
    /// +0x48/+0x4c 订单点 x/y（点单推入写面；立即单不写点=登记级缺席）。
    pub point: Option<[f32; 2]>,
    /// +0x3c/+0x40/+0x44 队列计数三槽（**写方=沿留⑫未逐句**——模型不增减，
    /// 审计承载位；0xb9 消费层计数拒码在本模型不可达=如实登记）。
    pub queue_counts: [u32; 3],
    /// +0x14/+0x18 链两域（`FUN_6f11fde0` 拷入运动组件 +0x68/+0x6c）。
    pub chain: [u32; 2],
}

impl Default for CUnitOrderRecord {
    fn default() -> Self {
        Self {
            current_id: ORDER_NONE,
            point: None,
            queue_counts: [0; 3],
            chain: [ORDER_NONE; 2],
        }
    }
}

// ===== 接单执行体 =====

/// 一次接单的结局（引擎返码+未闭臂结构化登记）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderIntake {
    /// 受理（返码 0）。
    Accepted,
    /// 拒（返码 0xb8/0xb9/0xdd；层别见常量档）。
    Rejected(u32),
    /// 未闭臂（登记不实现，不冒充返码）：owner 支校验体 FUN_6f1ccf30 未逐句。
    OwnerSupportUnclosed,
}

/// 点单推入（`FUN_6f680620` 模型；E-0250 事实A 门序+事实J 插队集）。
///
/// 判定序：掩码门 `[u+0x1e0]&[u+0x1dc]!=0xffffffff`（关→0xdd，V4）→
/// vt+0x25c 基推入=插队虚调用 vt+0x300（id∈集→受理写记录；id∉集→0xdd）→
/// owner 支集成员=Unclosed（校验体未逐句）→其余=0xdd。
pub fn push_point_order(
    masks: &UnitOrderMasks,
    record: &mut CUnitOrderRecord,
    order_id: u32,
    x: f32,
    y: f32,
) -> OrderIntake {
    if masks.mask_1e0 & masks.mask_1dc == 0xffff_ffff {
        return OrderIntake::Rejected(ORDER_REJECT_UNRECOGNIZED);
    }
    if POINT_INSERT_SET.contains(&order_id) {
        record.current_id = order_id;
        record.point = Some([x, y]);
        return OrderIntake::Accepted;
    }
    if POINT_OWNER_SUPPORT_SET.contains(&order_id) {
        return OrderIntake::OwnerSupportUnclosed;
    }
    OrderIntake::Rejected(ORDER_REJECT_UNRECOGNIZED)
}

/// 立即单推入（`FUN_6f680540` 模型；事实A/K 前置门+事实J 插队集）。
///
/// 前置门：0xd0005=**恒受理不入队**（队列/记录零触碰）；0xd0004=死亡门
/// `[u+0x5c]&0x100`（位在→0xdd）；其余→vt+0x264 基推入（id∉集→0xdd；
/// owner 支集成员=Unclosed）。返回 `(结局, 是否触及记录)`——stop 恒受理
/// 且不写记录（队列零触碰=asm 直证）。
pub fn push_immediate_order(
    death_flags_5c: u32,
    record: &mut CUnitOrderRecord,
    order_id: u32,
) -> (OrderIntake, bool) {
    if order_id == ORDER_STOP {
        return (OrderIntake::Accepted, false);
    }
    if order_id == ORDER_STOP_NEIGHBOR {
        if death_flags_5c & 0x100 != 0 {
            return (OrderIntake::Rejected(ORDER_REJECT_UNRECOGNIZED), false);
        }
        return (OrderIntake::Accepted, false);
    }
    if IMMEDIATE_INSERT_SET.contains(&order_id) {
        record.current_id = order_id;
        return (OrderIntake::Accepted, true);
    }
    if IMMEDIATE_OWNER_SUPPORT_SET.contains(&order_id) {
        return (OrderIntake::OwnerSupportUnclosed, false);
    }
    (OrderIntake::Rejected(ORDER_REJECT_UNRECOGNIZED), false)
}

// ===== 运动组件与步进（事实H/L/M） =====

/// 单位订单掩码对（C1 契约：+0x1dc/+0x1e0；0xffffffff=关）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitOrderMasks {
    /// +0x1dc。
    pub mask_1dc: u32,
    /// +0x1e0。
    pub mask_1e0: u32,
}

impl Default for UnitOrderMasks {
    /// 引擎关断位形（0xffffffff 掩码对=门关；事实A「0xffffffff=关」）。
    fn default() -> Self {
        Self {
            mask_1dc: 0xffff_ffff,
            mask_1e0: 0xffff_ffff,
        }
    }
}

impl UnitOrderMasks {
    /// 开门位形（位掩码对可过门；`a & b != 0xffffffff`）。值=调用方显式供给。
    pub fn open(a: u32, b: u32) -> Self {
        Self {
            mask_1dc: a,
            mask_1e0: b,
        }
    }
}

/// 位置提供者模型（事实B：+0x70/+0x74 现行位、+0x78/+0x7c 新位对+vt 槽21
/// 通知；同步边 R-UC-4 未闭，不把新位写回现行位）。
#[derive(Debug, Clone, PartialEq)]
pub struct PositionProvider {
    /// +0x70/+0x74 现行位 x/y（f32，世界单位）。
    pub current: [f32; 2],
    /// +0x78/+0x7c 新位对（`FUN_6f10cb20` 写面）。
    pub pending: [f32; 2],
    /// 位置写事件带（每次 `FUN_6f10cb20` 序一行：读旧→写新→vt 槽21 通知）。
    pub writes: Vec<PositionWriteEvent>,
}

/// 一次位置写（`FUN_6f10cb20` 序+vt 槽21 通知；事实B/V7）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PositionWriteEvent {
    /// 写前旧位。
    pub old: [f32; 2],
    /// 写后新位。
    pub new: [f32; 2],
    /// 通知旗（fun flag!=0→vt 槽21(arg=&p->0x78)；吸附/步进路径恒 1）。
    pub notified: bool,
}

impl PositionProvider {
    /// 构造（现行位=显式输入；W1-B 单位域供给）。
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            current: [x, y],
            pending: [x, y],
            writes: Vec::new(),
        }
    }

    /// `FUN_6f10bf00(&pos, flag)` 模型：读旧→[p+0x78/7c] 写新→vt 槽21 通知
    /// （flag!=0）。现行位同步=R-UC-4 未闭，本原语不更新 current。
    pub fn write(&mut self, pos: [f32; 2], flag: bool) -> PositionWriteEvent {
        let ev = PositionWriteEvent {
            old: self.current,
            new: pos,
            notified: flag,
        };
        self.pending = pos;
        self.writes.push(ev);
        ev
    }
}

/// 运动组件模型（事实H/L/M：+0x40/44 现位镜像、+0x48/4c 目标、+0x68/6c
/// 订单链域、+0x50..5c 施加域；字段语义候选级=沿留⑩）。
#[derive(Debug, Clone, PartialEq)]
pub struct MovementComponent {
    /// +0x40/+0x44 现位镜像（施加体每轮自提供者重读）。
    pub cur: [f32; 2],
    /// +0x48/+0x4c 目标点（None=无目标=param_3=0 清边）。
    pub target: Option<[f32; 2]>,
    /// +0x68/+0x6c 订单记录链域（记录非空=[rec+0x14]/[rec+0x18]；空=双
    /// 0xffffffff——`FUN_6f11fde0` 语义）。
    pub order_chain: [u32; 2],
    /// +0x50/+0x54 方向双槽（OUT_B 承载；R-UM-3）。
    pub dir_slots: [f32; 2],
}

impl Default for MovementComponent {
    fn default() -> Self {
        Self {
            cur: [0.0; 2],
            target: None,
            order_chain: [ORDER_NONE; 2],
            dir_slots: [0.0; 2],
        }
    }
}

/// 步进输入（运行期值=显式供给；V8/V9 他机输入口径）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepperInputs {
    /// *param_2 速度（unit+0x78 当前速度域；事实C 钳制域=调用方供给）。
    pub speed: f32,
    /// *param_4（夹取成员；量纲=时间预算候选，语义=沿留⑩）。
    pub param4: f32,
    /// DAT_6fbc6a48（BSS 运行期值；门 2「本 tick 可达」量纲 Δt² 候选）。
    pub dt_sq_gate: f32,
    /// [FUN_6f1064a0 返回+0x48]（步长夹取成员；运行期域=显式供给）。
    pub mgr_step_cap: f32,
}

/// 未闭合执行分支（不是引擎错误码）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovementPending {
    /// FUN_6f11ff20 尾段/软开方/施加中段与通知同步仍未闭合。
    StepComposition,
    /// 零速调度与吸附关系未闭合；不能据零输出瞬移。
    ZeroSpeedScheduling,
    /// 接单到停止/驻守等执行分支的边未闭合。
    OrderExecution,
}

/// 已证 COMISS/CMOVA 夹取的有限值面，不参与运动合成。
///
/// 勘误（E-0250 增补三消费刀，2026-11-17）：第二段 asm=JBE skip 形，NaN 取
/// 「不夹取」（COMISS unordered 置 CF→JBE 跳过）；原 `param4 <= t && t !=
/// param4` 在 NaN 边缘误取 p4，对齐为正向式 `t > param4`（有序值零差）。
pub fn clamp_step_time(out_c: f32, mgr_step_cap: f32, param4: f32) -> f32 {
    let mut t = out_c;
    if mgr_step_cap < t {
        t = mgr_step_cap;
    }
    if t > param4 {
        t = param4;
    }
    t
}

// ===== 执行挂点（FUN_6f11fde0 语义） =====

/// 执行挂点的订单记录链域拷入子集（`FUN_6f11fde0`）。
///
/// - 记录非空：comp+0x68=[rec+0x14]、comp+0x6c=[rec+0x18]；
/// - 记录空：双 0xffffffff；
/// 目标清边及其执行发起条件未接入；本原语只复制链域。
pub fn move_exec_hook(comp: &mut MovementComponent, record: &CUnitOrderRecord) {
    comp.order_chain = if record.current_id == ORDER_NONE {
        [ORDER_NONE, ORDER_NONE]
    } else {
        record.chain
    };
}

// ===== 单位运行时（命令执行域组装面） =====

/// 一条运行时 journal 行（审计带；单调追加）。
#[derive(Debug, Clone, PartialEq)]
pub enum UnitCmdJournalRow {
    /// 接单（来源=点/立即；结局+订单 id）。
    Intake {
        unit: u32,
        point_intake: bool,
        order_id: u32,
        outcome: OrderIntake,
    },
    /// 已接单、执行证据不足；不写位置也不发位置通知。
    ExecutionPending {
        unit: u32,
        order_id: u32,
        reason: MovementPending,
    },
}

/// 单单位运行状态（W1-B 单位域挂载；CreateUnit 工厂域=E-0253 面，本域不造单位）。
#[derive(Debug, Clone, PartialEq)]
struct UnitRuntimeState {
    masks: UnitOrderMasks,
    /// +0x5c 旗（bit 0x100=死亡门；显式供给）。
    death_flags_5c: u32,
    /// +0x78 当前速度（步进输入 speed 源；显式供给）。
    speed: f32,
    provider: PositionProvider,
    comp: MovementComponent,
    order: CUnitOrderRecord,
    pending_order: Option<u32>,
}

/// 单位接单与未闭合执行审计（tick 不执行运动）。
///
/// 单位身份=调用方域（u32 键——句柄/实体 id 映射归调用方，本域不造身份）。
/// 战斗伤害/AI/运动执行不在本层实现；不因未见可走性消费就推断可直线移动。
#[derive(Debug, Clone, Default)]
pub struct UnitCommandRuntime {
    units: BTreeMap<u32, UnitRuntimeState>,
    journal: Vec<UnitCmdJournalRow>,
}

impl UnitCommandRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    /// 挂载一个单位（掩码/死亡旗/速度/位置=显式输入；幂等覆写）。
    pub fn attach_unit(
        &mut self,
        unit: u32,
        masks: UnitOrderMasks,
        death_flags_5c: u32,
        speed: f32,
        x: f32,
        y: f32,
    ) {
        self.units.insert(
            unit,
            UnitRuntimeState {
                masks,
                death_flags_5c,
                speed,
                provider: PositionProvider::new(x, y),
                comp: MovementComponent::default(),
                order: CUnitOrderRecord::default(),
                pending_order: None,
            },
        );
    }

    /// 单位现行位（事实B 读面：vt 槽46→提供者 +0x70/+0x74）。
    pub fn position(&self, unit: u32) -> Option<[f32; 2]> {
        self.units.get(&unit).map(|s| s.provider.current)
    }

    /// 订单记录只读（审计面）。
    pub fn order_of(&self, unit: u32) -> Option<&CUnitOrderRecord> {
        self.units.get(&unit).map(|s| &s.order)
    }

    /// journal 只读。
    pub fn journal(&self) -> &[UnitCmdJournalRow] {
        &self.journal
    }

    /// 点单命令消费（CGroup 广播语义模型层；E-0250 事实I：
    /// `FUN_6f2110e0` 选中组逐句柄 callback(unit,req)→`FUN_6f216530` 读
    /// 订单id/目标点→`FUN_6f680620`）。`units`=选中组（调用方显式供给，
    /// R-UC-1 模型层承载）。
    pub fn consume_point_command(
        &mut self,
        order_id: u32,
        x: f32,
        y: f32,
        units: &[u32],
    ) -> Vec<(u32, OrderIntake)> {
        let mut out = Vec::with_capacity(units.len());
        for &unit in units {
            let outcome = match self.units.get_mut(&unit) {
                Some(st) => {
                    let o = push_point_order(&st.masks, &mut st.order, order_id, x, y);
                    if o == OrderIntake::Accepted {
                        st.pending_order = Some(order_id);
                    }
                    o
                }
                None => continue,
            };
            self.journal.push(UnitCmdJournalRow::Intake {
                unit,
                point_intake: true,
                order_id,
                outcome: outcome.clone(),
            });
            out.push((unit, outcome));
        }
        out
    }

    /// 立即单命令消费（同上模型层；`FUN_6f2163f0`→`FUN_6f680540`）。
    pub fn consume_immediate_command(
        &mut self,
        order_id: u32,
        units: &[u32],
    ) -> Vec<(u32, OrderIntake)> {
        let mut out = Vec::with_capacity(units.len());
        for &unit in units {
            let outcome = match self.units.get_mut(&unit) {
                Some(st) => {
                    let (o, _touched) =
                        push_immediate_order(st.death_flags_5c, &mut st.order, order_id);
                    if o == OrderIntake::Accepted {
                        st.pending_order = Some(order_id);
                    }
                    o
                }
                None => continue,
            };
            self.journal.push(UnitCmdJournalRow::Intake {
                unit,
                point_intake: false,
                order_id,
                outcome: outcome.clone(),
            });
            out.push((unit, outcome));
        }
        out
    }

    /// 返回未闭合的执行项。位置、组件和通知带保持不变；每单位至多一条
    /// 只是审计快照，不声明引擎调度频率。运行期 gate 不用于推算位移。
    pub fn tick(&mut self, _gate: &StepperInputs) -> Vec<(u32, MovementPending)> {
        let mut out = Vec::new();
        for (&unit, st) in &self.units {
            let Some(order_id) = st.pending_order else {
                continue;
            };
            let reason = if order_id != ORDER_MOVE {
                MovementPending::OrderExecution
            } else if st.speed <= 0.0 {
                MovementPending::ZeroSpeedScheduling
            } else {
                MovementPending::StepComposition
            };
            self.journal.push(UnitCmdJournalRow::ExecutionPending {
                unit,
                order_id,
                reason,
            });
            out.push((unit, reason));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_runtime::pathing::world_to_grid;

    #[test]
    fn accept_sets_are_disjoint_per_evidence() {
        // V10：0xd0012∈点集∧立即集；0xd0019∉点集∈立即集；0xd000f∈点集∉立即集。
        assert!(POINT_INSERT_SET.contains(&ORDER_MOVE));
        assert!(IMMEDIATE_INSERT_SET.contains(&ORDER_MOVE));
        assert!(!POINT_INSERT_SET.contains(&0xd0019));
        assert!(IMMEDIATE_INSERT_SET.contains(&0xd0019));
        assert!(POINT_INSERT_SET.contains(&0xd000f));
        assert!(!IMMEDIATE_INSERT_SET.contains(&0xd000f));
        // stop/hold 基本族位形。
        assert!(POINT_INSERT_SET.contains(&ORDER_HOLD));
        assert!(IMMEDIATE_INSERT_SET.contains(&ORDER_HOLD));
    }

    #[test]
    fn move_order_intake_path() {
        let mut rt = UnitCommandRuntime::new();
        rt.attach_unit(
            1,
            UnitOrderMasks::open(0xf3f3_f3f3, 0xf3f3_f3f3),
            0,
            100.0,
            0.0,
            0.0,
        );
        // 掩码门开→点集受理→记录写 id/点。
        let out = rt.consume_point_command(ORDER_MOVE, 100.0, 0.0, &[1]);
        assert_eq!(out, vec![(1, OrderIntake::Accepted)]);
        let rec = rt.order_of(1).unwrap();
        assert_eq!(rec.current_id, ORDER_MOVE);
        assert_eq!(rec.point, Some([100.0, 0.0]));
        assert_eq!(rec.chain, [ORDER_NONE, ORDER_NONE], "链域=记录 +0x14/18");
        // 掩码门关→0xdd（V4）。
        rt.attach_unit(2, UnitOrderMasks::default(), 0, 100.0, 0.0, 0.0);
        let out = rt.consume_point_command(ORDER_MOVE, 5.0, 5.0, &[2]);
        assert_eq!(
            out,
            vec![(2, OrderIntake::Rejected(ORDER_REJECT_UNRECOGNIZED))]
        );
        // 未知 id→0xdd。
        let out = rt.consume_point_command(0xd999, 5.0, 5.0, &[1]);
        assert_eq!(
            out,
            vec![(1, OrderIntake::Rejected(ORDER_REJECT_UNRECOGNIZED))]
        );
    }

    #[test]
    fn stop_and_hold_intake_paths() {
        let mut rt = UnitCommandRuntime::new();
        rt.attach_unit(1, UnitOrderMasks::open(1, 1), 0, 100.0, 0.0, 0.0);
        // hold=0xd0016：立即集受理（写 current_id；点面不写=登记级缺席）。
        let out = rt.consume_immediate_command(ORDER_HOLD, &[1]);
        assert_eq!(out, vec![(1, OrderIntake::Accepted)]);
        assert_eq!(rt.order_of(1).unwrap().current_id, ORDER_HOLD);
        assert_eq!(rt.order_of(1).unwrap().point, None);
        // stop=0xd0005：恒受理不入队（记录零触碰）。
        rt.attach_unit(2, UnitOrderMasks::open(1, 1), 0, 100.0, 0.0, 0.0);
        let out = rt.consume_immediate_command(ORDER_STOP, &[2]);
        assert_eq!(out, vec![(2, OrderIntake::Accepted)]);
        assert_eq!(rt.order_of(2).unwrap().current_id, ORDER_NONE, "队列零触碰");
        // 0xd0004 死亡门：旗在→0xdd。
        rt.attach_unit(3, UnitOrderMasks::open(1, 1), 0x100, 100.0, 0.0, 0.0);
        let out = rt.consume_immediate_command(ORDER_STOP_NEIGHBOR, &[3]);
        assert_eq!(
            out,
            vec![(3, OrderIntake::Rejected(ORDER_REJECT_UNRECOGNIZED))]
        );
        // 未知 id→0xdd。
        let out = rt.consume_immediate_command(0xd888, &[1]);
        assert_eq!(
            out,
            vec![(1, OrderIntake::Rejected(ORDER_REJECT_UNRECOGNIZED))]
        );
    }

    #[test]
    fn world_to_grid_is_e0250_mapping() {
        // V1 锚：x=X0+64→col=1；x=X0−64→col=0（1 格=128.0）。
        assert_eq!(world_to_grid(64.0, 64.0, 0.0, 0.0, 4, 4), Some((1, 1)));
        assert_eq!(world_to_grid(-64.0, -64.0, 0.0, 0.0, 4, 4), Some((0, 0)));
        assert_eq!(world_to_grid(1.0e9, 0.0, 0.0, 0.0, 4, 4), None);
    }
}
