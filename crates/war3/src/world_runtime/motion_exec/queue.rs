// ===== 到期队列与重臂（事实P/walker；增补四事实W 条目布局） =====

use super::*;

/// 条目的 comp 指针槽（FUN_6f11e410 入队时由调用方体决定存入 comp+0x1c
/// 还是 comp+0x20；产品=条目身份标签）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntrySlot {
    /// 定时条目（FUN_6f11dfc0 存 `[comp+0x1c]`；fba0 重臂）。
    Timer,
    /// 后续请求条目（FUN_6f11df40 存 `[comp+0x20]`；FUN_6f1203a0 惰建，键 'e~jp'）。
    Sched,
}

/// 到期条目（池化节点 entry，基=节点+4：键=float due、+0x08 t′、+0x10 旗、
/// +0x14 序号、+0x18 comp、+0x1c argC——增补四事实W）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QueueEntry {
    /// 键=float due（[queue+0x40]+t′）。
    pub due: f32,
    /// t′（重插间隔；重插臂 `due′=last+t′`）。
    pub interval: f32,
    /// 入队序（[queue+0x50] serial++；平键裁决；产品=条目身份）。
    pub serial: u32,
    /// 目标 comp（entry+0x18）。
    pub comp: u32,
    /// argC（entry+0x1c；定时条目=0、后续请求条目=fourCC 键）。
    pub argc: u32,
    /// 旗（新=0x20000；重臂旧条目 |=0x10000；弹出清 0x20000）。
    pub flags: u32,
    /// comp 侧指针槽（+0x1c／+0x20）。
    pub slot: EntrySlot,
}

/// 到期队列（walker 域：+0x40 last/+0x44 帧计数/+0x48 顶 due/+0x4c 旗
/// bit0 暂停/+0x50 serial）。
#[derive(Debug, Clone, PartialEq)]
pub struct MotionQueue {
    /// +0x40 last（walker 基时；时同步后=重定基余量 carry）。
    pub last: f32,
    /// +0x44 帧计数（FUN_6f035010 时同步 ++；快照第二槽——位拷贝；刀2
    /// 定谳=计数器非未档槽）。
    pub frame_44: u32,
    /// +0x48 顶条目 due（空=FLT_MAX 位型）。
    pub next_due: f32,
    /// +0x4c 旗（bit0=暂停门）。
    pub flags_4c: u32,
    /// +0x50 serial。
    pub serial: u32,
    /// 条目池（队内序=(due,serial) 模型级）。
    pub entries: Vec<QueueEntry>,
}

impl Default for MotionQueue {
    fn default() -> Self {
        Self {
            last: 0.0,
            frame_44: 0,
            next_due: f32::MAX,
            flags_4c: 0,
            serial: 0,
            entries: Vec::new(),
        }
    }
}

impl MotionQueue {
    /// FUN_6f1064a0 队选位（模型面=单队列恒主队；mgr+0xbc/+0x110 二选一由
    /// [comp+0x14] bit31 决定——多队列宿主域=调用方持有多个 MotionQueue）。
    pub fn paused(&self) -> bool {
        self.flags_4c & 1 != 0
    }

    /// 只读快照（FUN_6f106520）：`{last(+0x40), +0x44 位拷贝}`→comp
    /// +0x60/+0x64（+0x44=帧计数 dword，按位入 f32 槽）。
    pub fn snapshot(&self) -> [f32; 2] {
        [self.last, f32::from_bits(self.frame_44)]
    }

    /// 重臂（FUN_6f11dfc0 全式）：旧条目 |=0x10000；`t'=max(t,1e-4)`（NaN
    /// 照传）；`serial++`；`due=soft_add(last,t′)`；池化插入（(due,serial)
    /// 序）；顶 due 刷新。返回新条目下标（comp+0x1c 承载位）。
    ///
    /// 旧条目标记的 Vec 模型加固：引擎 old=[comp+0x1c] 指向池节点（到期
    /// 弹出后=池内节点，标记无队列效果）；Vec 模型下标在弹出后漂移——仅
    /// 当下标仍在队内且 `comp` 同源才标记（同源旧条目=重下令抑制幂等；
    /// 异源/越界=池节点语义零效果）。
    pub fn re_arm(&mut self, old_entry: Option<usize>, comp: u32, t: f32) -> usize {
        if let Some(i) = old_entry {
            if let Some(e) = self.entries.get_mut(i) {
                if e.comp == comp {
                    e.flags |= REARM_OLD_FLAG;
                }
            }
        }
        self.enqueue(comp, t, 0, EntrySlot::Timer).0
    }

    /// FUN_6f11dfc0／6f11df40 公共尾（FUN_6f11e410 池化插入）：`t′=max(t,
    /// 1e-4)`（COMISS/CMOVA 正向式，NaN 照传）→`serial++`→`due=软加(last,t′)`→
    /// 入堆（FUN_6f032700；产品=按 (due,serial) 有序 Vec）。返回 (下标, serial)。
    pub(crate) fn enqueue(
        &mut self,
        comp: u32,
        t: f32,
        argc: u32,
        slot: EntrySlot,
    ) -> (usize, u32) {
        let t_prime = if FLUSH_EPS > t { FLUSH_EPS } else { t };
        self.serial = self.serial.wrapping_add(1);
        let due = soft_add(self.last, t_prime);
        let entry = QueueEntry {
            due,
            interval: t_prime,
            serial: self.serial,
            comp,
            argc,
            flags: ENTRY_FLAG,
            slot,
        };
        let idx = self
            .entries
            .partition_point(|e| (e.due, e.serial) < (due, entry.serial));
        self.entries.insert(idx, entry);
        if due < self.next_due {
            self.next_due = due;
        }
        (idx, self.serial)
    }

    /// walker 推进（FUN_6f036fb0 全式 + FUN_6f0351a0 弹环 + FUN_6f035010
    /// 时同步；this=queue、ECX=时间指针）。
    ///
    /// **lane 身份注记（WSIM-W2 勘正对账，2026-12-11）**：comp 队列=族3
    /// （事实W#1 选队位）→引擎 walker=0x6f036f10、弹环 0x6f035150、时同步
    /// 0x6f034fd0（WS12 复钉/WS15 勘正）；本实现转录基=增补三 6f036fb0 lane
    /// 模板（三族 52 条逐字节同构，WS12 机械对拍）——机制承载不区分 lane。
    ///
    /// 暂停门→零动作；`now=soft_add(last,t)`；`next_due>now`→`last=now`
    /// 零派发；否则到期臂：`carry=soft_sub(now,next_due)`、
    /// `|carry−zero|<2.13e-6`（CMOVA 正向式）→carry=零元、`last=next_due`、
    /// **弹环**（0351a0：while 顶 due≤队列时 全弹——弹出条目
    /// `flags&=~0x20000`；逐条派发时队列时钉至该条 due 后恢复；派发门=
    /// 037190 [`dispatch_outcome`]）、**时同步**（035010：余项 due−=due 软减、
    /// `frame_44+=1`；next_due=新顶）、`last=carry`。返回弹出集（含派发
    /// 抑制条目——按 037190 门分类）。
    pub fn walk(&mut self, t: f32, cells: &MotionCells) -> Vec<QueueEntry> {
        if self.paused() {
            return Vec::new();
        }
        let now = soft_add(self.last, t);
        if self.next_due > now {
            self.last = now;
            return Vec::new();
        }
        let fired_due = self.next_due;
        let mut carry = soft_sub(now, fired_due);
        let diff = soft_sub(carry, cells.zero_cell);
        if WALKER_TOL > f32::from_bits(diff.to_bits() & 0x7fff_ffff) {
            carry = cells.zero_cell;
        }
        self.last = fired_due;
        // 弹环（0351a0）：顶 due ≤ 队列时（=fired_due）全弹；bit17 清位。
        let mut fired = Vec::new();
        while self.entries.first().is_some_and(|e| !(e.due > fired_due)) {
            let mut e = self.entries.remove(0);
            e.flags &= !ENTRY_FLAG;
            fired.push(e);
        }
        // 时同步（035010）：余项 due −= fired_due（软减）；帧计数++。
        for e in &mut self.entries {
            e.due = soft_sub(e.due, fired_due);
        }
        self.frame_44 = self.frame_44.wrapping_add(1);
        self.next_due = self.entries.first().map(|e| e.due).unwrap_or(f32::MAX);
        self.last = carry;
        fired
    }
}

// ===== 派发门（FUN_6f037140／037190 同模板）与到期批处理泵（FUN_6f02eef0） =====

/// 弹出条目的派发结局（FUN_6f037140 门模型；`037190≡037140` 零差异——
/// 增补四事实W）。
///
/// 序（asm 直读）：`movzx eax,word[entry+0x12]; not; test al,1`＝**bit16 清**
/// →`obj->vt[0x48](entry)`（目标体＝[`super::super::motion_dispatch::vt48_dispatch`]）；
/// 派发后 `bit0 置∧bit16 清`→重插臂（类型 #1＝FUN_6f0364c0，
/// [`MotionQueue::reinsert_364c0`]）**且不池归还**；否则池归还；bit16 置→
/// 不派发直接池归还。运动定时条目（bit0 恒 0）=派发+池归还；重臂/预步旧
/// 条目 `|=0x10000`（bit16）=**派发抑制**。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchOutcome {
    /// bit16 清∧bit0 清：vt 槽48 派发+池归还（运动定时条目恒此路）。
    Fired,
    /// bit16 清∧bit0 置：派发+重插臂 FUN_6f0364c0（`due′=last+t′`），不池归还。
    FiredReinsert,
    /// bit16 置（重臂/预步旧条目）：不派发，池归还。
    SuppressedOld,
}

/// 派发门分类（FUN_6f037140／FUN_6f037190 头部门同式）。
pub fn dispatch_outcome(e: &QueueEntry) -> DispatchOutcome {
    if e.flags & REARM_OLD_FLAG != 0 {
        DispatchOutcome::SuppressedOld
    } else if e.flags & 1 != 0 {
        DispatchOutcome::FiredReinsert
    } else {
        DispatchOutcome::Fired
    }
}

/// 泵步 journal 行（FUN_6f02eef0 审计带）。
#[derive(Debug, Clone, PartialEq)]
pub enum PumpStep {
    /// 宿主门 `[host+0x3c]≠0`→整泵跳过。
    GateSkip,
    /// 快环一轮（量子步长）：本轮各队弹出数。
    QuantumRound(Vec<usize>),
    /// 尾段（余量 t）：各队弹出数。
    TailRemainder(Vec<usize>),
    /// 余量 < 零元（JC 正向式）零动作。
    TailBelowZero,
}

/// 到期批处理泵（FUN_6f02eef0 全式；AsyncIdle 下游，GameTick→运动驱动边）。
///
/// 门 `[宿主+0x3c]≠0`→跳过；快环 `t>quantum`（JBE 正向式）：三队各以
/// `quantum` 步进（FUN_6f0325c0=[宿主+0x44] 游戏域队/032600=mgr+0x68/
/// 0325e0=mgr+0x110；三体与 walker 036fb0 体级同一性=E-0231 四族同形注记
/// 级），`t=soft_sub(t,quantum)`；尾段 `t≥零元`（JC 正向式）→三队各以
/// 余量 t 步进。返回 journal（弹出的条目经各队 walk 落位，消费面=037190）。
pub fn pump_due_batches(
    host_gate_3c: u32,
    t: f32,
    cells: &MotionCells,
    queues: &mut [&mut MotionQueue],
) -> Vec<PumpStep> {
    let mut journal = Vec::new();
    if host_gate_3c != 0 {
        journal.push(PumpStep::GateSkip);
        return journal;
    }
    let mut t = t;
    while t > cells.quantum {
        let mut counts = Vec::with_capacity(queues.len());
        for q in queues.iter_mut() {
            counts.push(q.walk(cells.quantum, cells).len());
        }
        journal.push(PumpStep::QuantumRound(counts));
        t = soft_sub(t, cells.quantum);
    }
    if !(t < cells.zero_cell) {
        let mut counts = Vec::with_capacity(queues.len());
        for q in queues.iter_mut() {
            counts.push(q.walk(t, cells).len());
        }
        journal.push(PumpStep::TailRemainder(counts));
    } else {
        journal.push(PumpStep::TailBelowZero);
    }
    journal
}
