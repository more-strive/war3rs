//! 运动执行核（E-0250 主班+增补一/二/三消费；纯消费零新取证，2026-11-17）。
//!
//! 可执行转录链（asm 权威，`_dump/e0250-c3/c4/d1`）：
//! 步进合成 [`step_compose`]（FUN_6f11ff20 全式）×施加体主序 [`apply_step`]
//! （FUN_6f11fba0 自 e4f0(1,0,0) 起）×位置双域 [`MotionProvider`]（现行位=
//! 锚/帧外插读 FUN_6f1095f0+对解 FUN_6f03ebf0+仿射写 FUN_6f10cb20）×重臂
//! [`MotionQueue::re_arm`]（FUN_6f11dfc0）×到期推进 [`MotionQueue::walk`]
//! （FUN_6f036fb0 walker）。软浮点全族=[`super::softfloat`]。
//!
//! **BSS 零镜像纪律**（E-0250 增补三【九】）：零元 DAT_6fbb81d4、步进门
//! DAT_6fbc6a48、尾乘窗 DAT_6fbc6a4c、夹取减数 DAT_6fbb81d8 磁盘零≠运行期值
//! ——一律经 [`MotionCells`] 显式供给，不入常量。
//!
//! 未闭边界（结构化登记，不猜不吞）：
//! - 角度主臂：FUN_6f1b6f70 门后 FUN_6f052db0 体未档 → [`AngleValue::Unclosed`]；
//! - FLT_MAX 三连（FUN_6f10c690/6f11f460/6f11f480）：体未档 → 装位序 journal
//!   [`ApplyStep::TrioUnclosed`]，不改 provider 状态（三连若触及
//!   vel/pos 域=风险披露，非证）；
//! - ce30（增量写第二原语）体未档：`vel += delta` 语义按两调用点实参构造
//!   闭环（预步 {−v0x80,−v0x84} 清零 / 装位 {target−v} 到值）；
//! - 预步 FUN_6f11f9d0 主体已入 [`apply_step`]（asm 直读：门=[comp+0x1c]
//!   非空→再锚定+清零）；callee 6f11e060/6f1203a0 体未档（journal 承载）；
//! - 派发目标：037190 `[obj vt+0x48]` 调用体=0xd019c 到期链（供给层缺口，
//!   见 [`dispatch_outcome`]）；FUN_6f036530 重插臂体未档；
//!   堆弹核 FUN_6f0321e0/入队 sift-up FUN_6f032700 体未档（序=(due,serial)
//!   模型级）；泵三 walker（0325c0/032600/0325e0）与 036fb0 体级同一性=
//!   E-0231 四族同形注记级；
//! - 派发对 FUN_6f10cc20/cce0（变更节点通知）与 vt 槽21 通知 → journal 行。

use super::softfloat::{int_to_f32, soft_add, soft_div, soft_mul, soft_rcp, soft_sqrt, soft_sub};

// ===== 常量锚（E-0250 增补三【九】read_bytes 钉值） =====

/// 外插 flush 阈 DAT_6fb59394（位型 0x38d1b717≈1e-4）；重臂下限同 cell。
const FLUSH_EPS: f32 = 1.0e-4;
/// 吸附阈 DAT_6fb59398（位型 0x3a83126f=9.7656e-4）。
const SNAP_EPS: f32 = 9.765_6e-4;
/// walker 冲零容差 DAT_6fb59470（位型 0x3556bf95≈2.133e-6）。
const WALKER_TOL: f32 = 2.133e-6;
/// FLT_MAX DAT_6fb59478（0x7f7fffff）——速度装位三连实参钉值。
const FLT_MAX_BITS: u32 = 0x7f7f_ffff;
/// 角度门比较数（位型域比较，0x3727c5ac）。
const ANGLE_GATE_BITS: u32 = 0x3727_c5ac;
/// 重入队旗（dfc0 旧条目 |=0x10000）。
const REARM_OLD_FLAG: u32 = 0x1_0000;
/// 到期条目旗（池化节点 entry+0x10=0x20000）。
const ENTRY_FLAG: u32 = 0x2_0000;

// ===== BSS 零镜像 cell 组（运行期值=显式供给） =====

/// BSS 零镜像 cell 组（磁盘零≠运行期值；E-0250 增补三【九】留界五处之四，
/// 第五处 DAT_6fbb8238=地图域钳制界属 0xd019c 供给层；另加泵步长
/// DAT_6fbb82d4=刀2 补列）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionCells {
    /// DAT_6fbb81d4 零元 cell（步进门 1/零臂输出/冲零/walker 五处同用）。
    pub zero_cell: f32,
    /// DAT_6fbc6a48 步进门 2 乘子（「本 tick 可达」量纲候选）。
    pub step_gate: f32,
    /// DAT_6fbc6a4c 尾乘窗（OUT_A 两输出式的 t=D6a4c·p5）。
    pub tail_window: f32,
    /// DAT_6fbb81d8 夹取减数（cap=[queue+0x48]−D81d8；兼线扫步长）。
    pub cap_subtrahend: f32,
    /// DAT_6fbb82d4 泵步长（到期批处理快环量子；运行期值显式供给）。
    pub quantum: f32,
}

impl Default for MotionCells {
    /// 显式供给面（默认 0 仅为构造便利；调用方须按运行期域给值）。
    fn default() -> Self {
        Self {
            zero_cell: 0.0,
            step_gate: 0.0,
            tail_window: 0.0,
            cap_subtrahend: 0.0,
            quantum: 0.0,
        }
    }
}

// ===== 位置双域（事实R：现行位=锚/帧外插读，非直存） =====

/// 时钟节点（FUN_6f1095f0 域：node+0x40/+0x44/+0x48={锚 x,锚帧 u32,速率}；
/// 装配方沿留⑲——显式输入）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClockNode {
    /// node+0x40 锚 x（f32）。
    pub anchor: f32,
    /// node+0x44 锚帧（u32 帧计数域）。
    pub anchor_frame: u32,
    /// node+0x48 速率。
    pub rate: f32,
}

/// 位置提供者（prov：+0x70 锚 x/+0x74 帧/+0x78·0x7c 基点/+0x80·0x84 方向）。
///
/// 基点=位置、方向=速度（速度装位 bf30 写 0x80/0x84 域）；现行位=对解
/// `基点+方向·syn`（FUN_6f03ebf0），syn=锚/帧外插（FUN_6f1095f0）。
#[derive(Debug, Clone, PartialEq)]
pub struct MotionProvider {
    /// +0x70 锚 x（f32）。
    pub anchor: f32,
    /// +0x74 帧（u32）。
    pub frame: u32,
    /// +0x78/+0x7c 位置基点 {x,y}。
    pub pos: [f32; 2],
    /// +0x80/+0x84 速度（方向）对 {vx,vy}。
    pub vel: [f32; 2],
    /// 写序 journal（每次 cb20 一行；派发对/通知=journal 承载）。
    pub writes: Vec<ProviderWrite>,
}

/// 一次仿射写（FUN_6f10cb20 序 + 派发对；bf00 加通知位）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProviderWrite {
    /// 写前基点。
    pub old_pos: [f32; 2],
    /// 写后基点（=漂移 vel·syn+delta）。
    pub new_pos: [f32; 2],
    /// 本次写携带的漂移量（vel·syn）。
    pub drift: [f32; 2],
    /// delta 实参。
    pub delta: [f32; 2],
    /// vt 槽21 通知位（bf00 flag≠0）。
    pub notified: bool,
}

impl MotionProvider {
    /// 构造（锚/帧/基点/速度=显式输入）。
    pub fn new(anchor: f32, frame: u32, pos: [f32; 2], vel: [f32; 2]) -> Self {
        Self {
            anchor,
            frame,
            pos,
            vel,
            writes: Vec::new(),
        }
    }

    /// syn=锚/帧外插读（FUN_6f10d790→6f108e10→FUN_6f1095f0 全式）。
    ///
    /// `v=node.anchor−prov.anchor`（软减）；`|v|<1e-4`（COMISS JBE 正向式=
    /// `FLUSH_EPS > |v|` 时冲零元）；帧不等（整数域比较）→
    /// `v += node.rate·int_to_f32(node.anchor_frame−prov.frame)`。
    pub fn syn(&self, node: &ClockNode, cells: &MotionCells) -> f32 {
        let mut v = soft_sub(node.anchor, self.anchor);
        // 冲零门（asm=AND 0x7fffffff 位域幅值后 COMISS；JBE 正向式）。
        let abs = f32::from_bits(v.to_bits() & 0x7fff_ffff);
        if FLUSH_EPS > abs {
            v = cells.zero_cell;
        }
        if node.anchor_frame != self.frame {
            let fd = int_to_f32(node.anchor_frame.wrapping_sub(self.frame) as i32);
            v = soft_add(v, soft_mul(node.rate, fd));
        }
        v
    }

    /// 对解（FUN_6f03ebf0）：`{pos.x+vel.x·v, pos.y+vel.y·v}`（软乘软加）。
    pub fn resolve(&self, v: f32) -> [f32; 2] {
        [
            soft_add(self.pos[0], soft_mul(self.vel[0], v)),
            soft_add(self.pos[1], soft_mul(self.vel[1], v)),
        ]
    }

    /// 仿射写（FUN_6f10cb20 全式）：syn 重读→`pos += vel·syn + delta`（软乘
    /// 软加×2）→派发对（FUN_6f10cc20/cce0 经 d7e0；体未档→journal 承载零
    /// 状态效果，锚/帧写方沿留⑲）。`notified`=bf00 的 vt 槽21 通知位。
    pub fn affine_write(
        &mut self,
        delta: [f32; 2],
        node: &ClockNode,
        cells: &MotionCells,
        notified: bool,
    ) -> [f32; 2] {
        let syn = self.syn(node, cells);
        let drift = [soft_mul(self.vel[0], syn), soft_mul(self.vel[1], syn)];
        let old = self.pos;
        self.pos = [
            soft_add(soft_add(old[0], drift[0]), delta[0]),
            soft_add(soft_add(old[1], drift[1]), delta[1]),
        ];
        self.writes.push(ProviderWrite {
            old_pos: old,
            new_pos: self.pos,
            drift,
            delta,
            notified,
        });
        self.pos
    }

    /// 速度装位尾段（FUN_6f120320 转录面）：三连未档（journal 标记由
    /// [`apply_step`] 记）→`delta={vel.x−prov.vel.x, vel.y−prov.vel.y}`（软
    /// 减×2）→bf30=cb20({0,0}) 先漂移+ce30 增量 `prov.vel += delta`（语义=
    /// 两调用点实参构造闭环；flag=1 挂 ce30 段——漂移行不带通知位）。
    pub fn install_velocity(&mut self, vel: [f32; 2], node: &ClockNode, cells: &MotionCells) {
        self.affine_write([cells.zero_cell, cells.zero_cell], node, cells, false);
        let delta = [soft_sub(vel[0], self.vel[0]), soft_sub(vel[1], self.vel[1])];
        self.vel = [
            soft_add(self.vel[0], delta[0]),
            soft_add(self.vel[1], delta[1]),
        ];
    }
}

// ===== 步进合成（FUN_6f11ff20 全式） =====

/// 步进输出三槽（p4=comp+0x38 OUT_A 两输出式、p5=comp+0x50 OUT_B 速度向量、
/// p6=OUT_C）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepOutputs {
    /// OUT_A（comp+0x38/+0x3c）：{t·speed·inv, dz·inv−t·speed}。
    pub out_a: [f32; 2],
    /// OUT_B（comp+0x50/+0x54）：速度向量 {dx·inv, dy·inv}。
    pub out_b: [f32; 2],
    /// OUT_C：dist/speed。
    pub out_c: f32,
    /// 零臂（门 1 `zero_cell ≥ speed` 或门 2 `speed²·D6a48 > dist2`）。
    pub zero_arm: bool,
}

/// 步进合成（FUN_6f11ff20；asm 栈槽复用面已按语义展开）。
///
/// 序：`dist2=dx²+dy²`→门 1→门 2→`dist=√dist2`→`OUT_C=dist/speed`→
/// `inv=rcp(OUT_C)`→`OUT_B={dx·inv,dy·inv}`→`t=D6a4c·p5`→
/// `OUT_A={t·speed·inv, dz·inv−t·speed}`。零臂=三槽全写零元运行期值。
/// NaN 门语义=COMISS 正向式（门 1 `zero_cell ≥ speed`、门 2 `g2 > dist2`，
/// NaN 均不入零臂照算）。
pub fn step_compose(delta: [f32; 3], speed: f32, p5: f32, cells: &MotionCells) -> StepOutputs {
    let dist2 = soft_add(soft_mul(delta[0], delta[0]), soft_mul(delta[1], delta[1]));
    let zero_arm_out = StepOutputs {
        out_a: [cells.zero_cell; 2],
        out_b: [cells.zero_cell; 2],
        out_c: cells.zero_cell,
        zero_arm: true,
    };
    if cells.zero_cell >= speed {
        return zero_arm_out;
    }
    let g2 = soft_mul(soft_mul(speed, speed), cells.step_gate);
    if g2 > dist2 {
        return zero_arm_out;
    }
    let dist = soft_sqrt(dist2);
    let out_c = soft_div(dist, speed);
    let inv = soft_rcp(out_c);
    let out_b = [soft_mul(delta[0], inv), soft_mul(delta[1], inv)];
    let t = soft_mul(cells.tail_window, p5);
    let t_speed = soft_mul(t, speed);
    StepOutputs {
        out_a: [
            soft_mul(t_speed, inv),
            soft_sub(soft_mul(delta[2], inv), t_speed),
        ],
        out_b,
        out_c,
        zero_arm: false,
    }
}

/// 夹取（FUN_6f11fba0 0x6f11fca1..0x6f11fcc3）：`t=min(min(OUT_C,
/// [queue+0x48]−D81d8), *p4)`（cap=软减；CMOVA/JBE 正向式=两段 `t>x 则取
/// x`，NaN 不夹取第一段/夹取第二段照 asm）。
pub fn clamp_step(out_c: f32, queue_next_due: f32, cells: &MotionCells, p4: f32) -> f32 {
    let cap = soft_sub(queue_next_due, cells.cap_subtrahend);
    let mut t = out_c;
    if t > cap {
        t = cap;
    }
    if t > p4 {
        t = p4;
    }
    t
}

// ===== 角度（FUN_6f1b6f70 门面；主臂体未档） =====

/// comp+0x5c 角度槽：门 `|v²|>0x3727c5ac`（位域幅值比较）过→主臂
/// FUN_6f052db0 体未档；不过→零元。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AngleValue {
    /// 零元 cell 值。
    ZeroCell,
    /// 主臂未档（结构化登记，不猜值）。
    Unclosed,
}

fn angle_of(v2: f32) -> AngleValue {
    if v2.to_bits() & 0x7fff_ffff > ANGLE_GATE_BITS {
        AngleValue::Unclosed
    } else {
        AngleValue::ZeroCell
    }
}

// ===== 到期队列与重臂（事实P/walker） =====

/// 到期条目（池化节点 entry：键=float due、+0x10 旗、+0x18 comp）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QueueEntry {
    /// 键=float due（[queue+0x40]+t′）。
    pub due: f32,
    /// 入队序（[queue+0x50] serial++）。
    pub serial: u32,
    /// 目标 comp（entry+0x18）。
    pub comp: u32,
    /// 旗（新=0x20000；重臂旧条目 |=0x10000；弹出清 0x20000）。
    pub flags: u32,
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
            if i < self.entries.len() && self.entries[i].comp == comp {
                self.entries[i].flags |= REARM_OLD_FLAG;
            }
        }
        let t_prime = if FLUSH_EPS > t { FLUSH_EPS } else { t };
        self.serial = self.serial.wrapping_add(1);
        let due = soft_add(self.last, t_prime);
        let entry = QueueEntry {
            due,
            serial: self.serial,
            comp,
            flags: ENTRY_FLAG,
        };
        let idx = self
            .entries
            .partition_point(|e| (e.due, e.serial) < (due, entry.serial));
        self.entries.insert(idx, entry);
        if due < self.next_due {
            self.next_due = due;
        }
        idx
    }

    /// walker 推进（FUN_6f036fb0 全式 + FUN_6f0351a0 弹环 + FUN_6f035010
    /// 时同步；this=queue、ECX=时间指针）。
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

// ===== 派发门（FUN_6f037190）与到期批处理泵（FUN_6f02eef0） =====

/// 弹出条目的派发结局（FUN_6f037190 门模型）。
///
/// 序（.c 直读）：`flags bit16`（u16@entry+0x12 低序位=+0x10 dword bit16）
/// **清**→`[obj vt+0x48]` 派发（=0xd019c 到期链入口；目标体未档）；派发后
/// `bit0 置∧bit16 清`→FUN_6f036530 重插臂（体未档）**且不池归还**，否则池
/// 归还；bit16 置→不派发直接池归还。运动条目（bit0 恒 0）=派发+池归还；
/// 重臂旧条目 |=0x10000（bit16）=**派发抑制**。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchOutcome {
    /// bit16 清∧bit0 清：vt 槽48 派发+池归还（运动条目恒此路）。
    Fired,
    /// bit16 清∧bit0 置：派发+FUN_6f036530 重插臂（体未档=结构化登记，
    /// 不池归还）。
    FiredReinsertUnclosed,
    /// bit16 置（重臂旧条目）：不派发，池归还。
    SuppressedOld,
}

/// 派发门分类（FUN_6f037190 头部门；vt 槽 48 目标体未档=0xd019c 链）。
pub fn dispatch_outcome(e: &QueueEntry) -> DispatchOutcome {
    if e.flags & REARM_OLD_FLAG != 0 {
        DispatchOutcome::SuppressedOld
    } else if e.flags & 1 != 0 {
        DispatchOutcome::FiredReinsertUnclosed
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

// ===== 施加体主序（FUN_6f11fba0 自 e4f0(1,0,0) 起） =====

/// 运动组件槽位（comp：+0x30 旗/+0x38 OUT_A/+0x40 镜像/+0x48·4c z 域/
/// +0x50 OUT_B/+0x58 |v|/+0x5c 角度/+0x60·64 快照/+0x74·78 镜像/+0x1c 队条目）。
#[derive(Debug, Clone, PartialEq)]
pub struct MotionComp {
    /// +0x30 旗（bit1=e4f0 位）。
    pub state_30: u32,
    /// +0x38/+0x3c OUT_A 两输出式。
    pub out_a: [f32; 2],
    /// +0x40/+0x44 现位镜像（施加体每轮自对解重写）。
    pub cur_mirror: [f32; 2],
    /// +0x48（*p1 写槽；z 基域——p1 业务名沿留⑯）。
    pub z_basis: f32,
    /// +0x4c（p3[2] 写槽）。
    pub z_target: f32,
    /// +0x50/+0x54 OUT_B 速度向量。
    pub out_b: [f32; 2],
    /// +0x58 |v|。
    pub v_magnitude: f32,
    /// +0x5c 角度（主臂未档）。
    pub angle: AngleValue,
    /// +0x60/+0x64 快照槽（queue.last/queue.+0x44）。
    pub snap_slots: [f32; 2],
    /// +0x74 speed 镜像。
    pub speed_mirror: f32,
    /// +0x78 *p4 镜像。
    pub p4_mirror: f32,
    /// +0x1c 队条目下标（comp 承载位）。
    pub queue_entry: Option<usize>,
    /// +0x68/+0x6c 当前锚对（E-0284 G2：fde0 步进尾段 p3 锚写——
    /// Some({+0x14,+0x18})→位对直写；p3==0→双槽 0xFFFFFFFF（NaN 位型
    /// 无效锚）。位对承载（消费侧 from_bits）。
    pub anchor_current: [u32; 2],
    /// +0x20 排程链（E-0284 G4b：FUN_6f1203a0 门域——==0 未挂→
    /// FUN_6f11df40(zero_cell, 0x706a7e65) 惰建重臂）。
    pub sched_link: u32,
}

impl Default for MotionComp {
    fn default() -> Self {
        Self {
            state_30: 0,
            out_a: [0.0; 2],
            cur_mirror: [0.0; 2],
            z_basis: 0.0,
            z_target: 0.0,
            out_b: [0.0; 2],
            v_magnitude: 0.0,
            angle: AngleValue::ZeroCell,
            snap_slots: [0.0; 2],
            speed_mirror: 0.0,
            p4_mirror: 0.0,
            queue_entry: None,
            anchor_current: [0; 2],
            sched_link: 0,
        }
    }
}

/// 施加体实参（fba0 五参+宿主域）。
#[derive(Debug, Clone, Copy)]
pub struct ApplyArgs {
    /// *p1（comp+0x48 写槽；opx 域）。
    pub opx: f32,
    /// *p2 速度。
    pub speed: f32,
    /// p3 三元组 {t0,t1,t2}。
    pub target: [f32; 3],
    /// *p4（BSS 8240 运行期值；夹取第二成员）。
    pub p4: f32,
    /// *p5（下单域 param_5；尾乘窗乘子源）。
    pub p5: f32,
    /// comp 身份（队条目 entry+0x18）。
    pub comp_id: u32,
}

/// 施加序 journal 步（审计带；未闭体=显式行）。
#[derive(Debug, Clone, PartialEq)]
pub enum ApplyStep {
    /// 预步（fba0 头 `CALL 6f11f9d0`；门=[comp+0x1c] 队条目非空）：
    /// bf30({−vy,−vx},1)=cb20({0,0}) 再锚定（base+=vel·syn）+ce30 增量
    /// 速度清零（asm_6f11f9d0 主体直读；callee 6f11e060/6f1203a0 体未档）。
    /// 首施加（装载时 comp+0x1c 空）跳过。
    PreStep { base: [f32; 2] },
    /// e4f0 置位（+0x30|=2）。
    StateOn,
    /// e4f0 清位（+0x30&=~2；p1=0 支）。
    StateOff,
    /// 步进合成零臂触发。
    StepZeroArm,
    /// 吸附臂写（bf00：对解重读+目标 delta+通知）。
    SnapWrite { target: [f32; 2], landed: [f32; 2] },
    /// 快照（comp+0x60/+0x64）。
    Snapshot([f32; 2]),
    /// 重臂（due/serial）。
    ReArmed { due: f32, serial: u32 },
    /// 速度装位三连（FUN_6f10c690/6f11f460/6f11f480 体未档；不改状态）。
    TrioUnclosed { arg_bits: u32 },
    /// 速度装位尾段完成（vel 新值）。
    VelocityInstalled([f32; 2]),
}

/// 施加体主序结果。
#[derive(Debug, Clone, PartialEq)]
pub struct ApplyOutcome {
    /// 施加后 comp 槽位（调用方持有方为真源；此为快照）。
    pub journal: Vec<ApplyStep>,
    /// 步进输出（OUT_A/OUT_B/OUT_C+零臂位）。
    pub step: StepOutputs,
    /// 夹取后 t（重臂实参）。
    pub clamped_t: f32,
    /// 吸附臂是否触发（到达判据之一：门 2 零臂→|v|≈0→吸附；调用方
    /// 消费=到达脱离决策）。
    pub snapped: bool,
}

/// 施加体主序（FUN_6f11fba0 含头段预步 6f11f9d0）。
///
/// 全序：**预步**（门=[comp+0x1c] 非空：再锚定+速度清零）→e4f0(1,0,0)→
/// speed/p4 镜像→syn 读+对解→镜像/槽写→三槽软减→
/// [`step_compose`]→[`clamp_step`]→|v|/角度→吸附臂（`SNAP_EPS>|v|−zero|`
/// JBE 正向式）→快照→[`MotionQueue::re_arm`]（夹取 t）→速度装位→
/// e4f0(0,1,1)。
pub fn apply_step(
    comp: &mut MotionComp,
    prov: &mut MotionProvider,
    queue: &mut MotionQueue,
    node: &ClockNode,
    args: &ApplyArgs,
    cells: &MotionCells,
) -> ApplyOutcome {
    let mut journal = Vec::new();
    // 预步（asm_6f11f9d0）：门=[comp+0x1c] 队条目非空（首施加空=跳过）→
    // bf30({−vy,−vx},1)：cb20({0,0}) 再锚定（base+=vel·syn）+vel 清零。
    if comp.queue_entry.is_some() {
        let base = prov.affine_write([0.0, 0.0], node, cells, false);
        let d = [soft_sub(0.0, prov.vel[0]), soft_sub(0.0, prov.vel[1])];
        prov.vel = [soft_add(prov.vel[0], d[0]), soft_add(prov.vel[1], d[1])];
        journal.push(ApplyStep::PreStep { base });
    }
    comp.state_30 |= 2;
    journal.push(ApplyStep::StateOn);
    comp.speed_mirror = args.speed;
    comp.p4_mirror = args.p4;

    let syn = prov.syn(node, cells);
    let cur = prov.resolve(syn);
    comp.cur_mirror = cur;
    comp.z_basis = args.opx;
    comp.z_target = args.target[2];
    let delta = [
        soft_sub(args.target[0], cur[0]),
        soft_sub(args.target[1], cur[1]),
        soft_sub(args.target[2], args.opx),
    ];
    let step = step_compose(delta, args.speed, args.p5, cells);
    comp.out_a = step.out_a;
    comp.out_b = step.out_b;
    if step.zero_arm {
        journal.push(ApplyStep::StepZeroArm);
    }

    let clamped_t = clamp_step(step.out_c, queue.next_due, cells, args.p4);
    let v2 = soft_add(
        soft_mul(comp.out_b[0], comp.out_b[0]),
        soft_mul(comp.out_b[1], comp.out_b[1]),
    );
    comp.v_magnitude = soft_sqrt(v2);
    comp.angle = angle_of(v2);

    let diff = soft_sub(comp.v_magnitude, cells.zero_cell);
    let mut snapped = false;
    if SNAP_EPS > f32::from_bits(diff.to_bits() & 0x7fff_ffff) {
        let syn2 = prov.syn(node, cells);
        let resolved2 = prov.resolve(syn2);
        let snap_delta = [
            soft_sub(args.target[0], resolved2[0]),
            soft_sub(args.target[1], resolved2[1]),
        ];
        let landed = prov.affine_write(snap_delta, node, cells, true);
        journal.push(ApplyStep::SnapWrite {
            target: [args.target[0], args.target[1]],
            landed,
        });
        snapped = true;
    }

    let snap = queue.snapshot();
    comp.snap_slots = snap;
    journal.push(ApplyStep::Snapshot(snap));

    let old = comp.queue_entry;
    let idx = queue.re_arm(old, args.comp_id, clamped_t);
    comp.queue_entry = Some(idx);
    journal.push(ApplyStep::ReArmed {
        due: queue.entries[idx].due,
        serial: queue.entries[idx].serial,
    });

    // 速度装位（FUN_6f120320）：三连未档→journal；尾段=bf30 转录面。
    journal.push(ApplyStep::TrioUnclosed {
        arg_bits: FLT_MAX_BITS,
    });
    prov.install_velocity(comp.out_b, node, cells);
    journal.push(ApplyStep::VelocityInstalled(prov.vel));

    comp.state_30 &= !2;
    journal.push(ApplyStep::StateOff);
    ApplyOutcome {
        journal,
        step,
        clamped_t,
        snapped,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cells(step_gate: f32, tail_window: f32) -> MotionCells {
        MotionCells {
            zero_cell: 0.0,
            step_gate,
            tail_window,
            cap_subtrahend: 0.0,
            quantum: 1.0,
        }
    }

    #[test]
    fn step_compose_velocity_vector_and_out_a() {
        // delta=(3,4,0)/speed=5：dist=5、OUT_C=1、inv≈1、OUT_B=(3,4)（速度
        // 向量幅值=speed）；t=tail·p5=1、OUT_A={5·1·1, 0−5}。
        let c = cells(1.0, 1.0);
        let s = step_compose([3.0, 4.0, 0.0], 5.0, 1.0, &c);
        assert!(!s.zero_arm);
        // 容差=软浮点截断+rcp 插值固有误差量级（非 IEEE 精确）。
        assert!((s.out_c - 1.0).abs() < 1e-4, "OUT_C={}", s.out_c);
        assert!((s.out_b[0] - 3.0).abs() < 1e-3 && (s.out_b[1] - 4.0).abs() < 1e-3);
        let mag = soft_sqrt(soft_add(
            soft_mul(s.out_b[0], s.out_b[0]),
            soft_mul(s.out_b[1], s.out_b[1]),
        ));
        assert!((mag - 5.0).abs() < 1e-3, "|OUT_B|={mag}");
        assert!((s.out_a[0] - 5.0).abs() < 1e-3, "OUT_A[0]={}", s.out_a[0]);
        assert!((s.out_a[1] - -5.0).abs() < 1e-3, "OUT_A[1]={}", s.out_a[1]);
    }

    #[test]
    fn step_compose_zero_arms() {
        let c = cells(1.0, 1.0);
        // 门 1：zero_cell ≥ speed（speed=0）→零臂全输出=零元值。
        let z = cells_zero_cell();
        let s = step_compose([3.0, 4.0, 0.0], 0.0, 1.0, &z);
        assert!(s.zero_arm);
        assert_eq!(s.out_b, [0.125; 2], "零臂输出=零元运行期值非字面 0");
        assert_eq!(s.out_c, 0.125);
        // 门 2：speed²·gate > dist2 →零臂。
        let s2 = step_compose([3.0, 4.0, 0.0], 5.0, 1.0, &cells(100.0, 1.0));
        assert!(s2.zero_arm);
        // NaN speed：两门均不入零臂（COMISS 正向式）照算。
        let s3 = step_compose([3.0, 4.0, 0.0], f32::NAN, 1.0, &c);
        assert!(!s3.zero_arm, "NaN 不入零臂");
    }

    fn cells_zero_cell() -> MotionCells {
        MotionCells {
            zero_cell: 0.125,
            step_gate: 1.0,
            tail_window: 1.0,
            cap_subtrahend: 0.0,
            quantum: 1.0,
        }
    }

    #[test]
    fn clamp_two_level_min() {
        let c = cells(1.0, 1.0);
        // min(min(OUT_C, next_due−sub), p4)。
        assert_eq!(clamp_step(5.0, 10.0, &c, 100.0), 5.0);
        assert_eq!(clamp_step(5.0, 3.0, &c, 100.0), 3.0, "第一层 cap");
        assert_eq!(clamp_step(5.0, 10.0, &c, 2.0), 2.0, "第二层 p4");
        // cap 经软减（cap_subtrahend 参与软算术）。
        let c2 = MotionCells {
            cap_subtrahend: 1.0,
            ..c
        };
        assert_eq!(clamp_step(5.0, 4.0, &c2, 100.0), 3.0);
    }

    #[test]
    fn provider_syn_extrapolation_and_resolve() {
        // 锚差 0（|v|<1e-4 冲零）+帧差 10·rate 0.5 → syn=5；对解=base+vel·5。
        let node = ClockNode {
            anchor: 10.0,
            anchor_frame: 100,
            rate: 0.5,
        };
        let prov = MotionProvider::new(10.0, 90, [0.0, 0.0], [2.0, 3.0]);
        let c = cells(1.0, 1.0);
        let syn = prov.syn(&node, &c);
        assert!((syn - 5.0).abs() < 1e-4, "syn={syn}");
        let pos = prov.resolve(syn);
        assert!((pos[0] - 10.0).abs() < 1e-3 && (pos[1] - 15.0).abs() < 1e-3);
        // 帧相等且锚差 ≥1e-4 → v=锚差保留。
        let prov2 = MotionProvider::new(9.0, 100, [0.0, 0.0], [0.0, 0.0]);
        let syn2 = prov2.syn(&node, &c);
        assert!((syn2 - 1.0).abs() < 1e-4);
    }

    #[test]
    fn affine_write_drift_and_delta() {
        let node = ClockNode {
            anchor: 0.0,
            anchor_frame: 0,
            rate: 0.0,
        };
        let c = cells(1.0, 1.0);
        let mut prov = MotionProvider::new(0.0, 0, [1.0, 2.0], [2.0, 3.0]);
        // 同锚同帧 → syn 冲零 → 漂移 0；pos += delta。
        let np = prov.affine_write([0.5, 0.5], &node, &c, true);
        assert_eq!(np, [1.5, 2.5]);
        assert_eq!(prov.writes.len(), 1);
        assert!(prov.writes[0].notified);
        assert_eq!(prov.writes[0].drift, [0.0, 0.0]);
    }

    #[test]
    fn re_arm_floor_serial_and_old_flag() {
        let mut q = MotionQueue::default();
        let i0 = q.re_arm(None, 7, 0.0);
        // t=0 → t'=1e-4 下限；due=last+1e-4。
        assert!((q.entries[i0].due - 1.0e-4).abs() < 1e-9);
        assert_eq!(q.entries[i0].serial, 1);
        assert_eq!(q.entries[i0].flags, ENTRY_FLAG);
        assert_eq!(q.next_due, q.entries[i0].due);
        // 重臂：旧条目 |=0x10000；serial 递增。
        q.last = 10.0;
        let i1 = q.re_arm(Some(i0), 7, 5.0);
        assert_eq!(q.entries[i0].flags, ENTRY_FLAG | REARM_OLD_FLAG);
        assert_eq!(q.entries[i1].serial, 2);
        assert!((q.entries[i1].due - 15.0).abs() < 1e-4);
        // NaN t：CMOVA 不取 → t'=NaN 照传（soft_add NaN 传播）。
        let i2 = q.re_arm(None, 7, f32::NAN);
        assert!(q.entries[i2].due.is_nan());
    }

    #[test]
    fn walk_pause_due_and_carry_flush() {
        let c = cells(1.0, 1.0);
        // 暂停门。
        let mut q = MotionQueue {
            flags_4c: 1,
            ..Default::default()
        };
        q.re_arm(None, 1, 1.0);
        assert!(q.walk(100.0, &c).is_empty());
        // 未到期：last=now 零派发。
        let mut q = MotionQueue::default();
        q.re_arm(None, 1, 10.0);
        assert!(q.walk(5.0, &c).is_empty());
        assert!((q.last - 5.0).abs() < 1e-5);
        // 到期：弹发+carry（now−due 保留）+帧计数++。
        let mut q = MotionQueue::default();
        q.re_arm(None, 42, 10.0);
        let fired = q.walk(12.0, &c);
        assert_eq!(fired.len(), 1);
        assert_eq!(fired[0].comp, 42);
        assert_eq!(fired[0].flags & ENTRY_FLAG, 0, "0351a0 弹出清 bit17");
        assert!((q.last - 2.0).abs() < 1e-4, "carry=now−due");
        assert!(q.entries.is_empty());
        assert_eq!(q.next_due, f32::MAX);
        assert_eq!(q.frame_44, 1, "035010 时同步帧计数++");
        // 冲零：|carry−zero|<2.13e-6 → carry=零元。
        let mut q = MotionQueue::default();
        q.re_arm(None, 42, 10.0);
        let _ = q.walk(10.0 + 1.0e-9, &c);
        assert_eq!(q.last, 0.0, "容差内冲零");
    }

    #[test]
    fn walk_pop_set_and_resync() {
        // 同 due 双条目同批弹出；余项 due 重定基（−fired_due）+帧计数++。
        let c = cells(1.0, 1.0);
        let mut q = MotionQueue::default();
        let _a = q.re_arm(None, 1, 10.0); // due=10 serial=1
        let _b = q.re_arm(None, 2, 10.0); // due=10 serial=2（t′=1e-4→due≈10+1e-4 实为软加）
        let _d = q.re_arm(None, 3, 10.0); // 顶三连
        let fired = q.walk(10.5, &c);
        // 三条目 due 均 ≤ now（10、10+1e-4、10+2e-4）→全弹（软加截断下同批）。
        assert_eq!(fired.len(), 3);
        assert!(q.entries.is_empty());
        // 余项重定基场景：due 20 的条目在 due 10 批发后剩 → 20−10=10。
        let mut q = MotionQueue::default();
        q.re_arm(None, 1, 10.0);
        q.last = 10.0; // 手工对齐基时，再造 due=20 条目。
        let _ = q.re_arm(None, 2, 10.0);
        assert!((q.entries[1].due - 20.0).abs() < 1e-4);
        let fired = q.walk(0.5, &c); // now=10.5 → 顶 due 10 到期
        assert_eq!(fired.len(), 1);
        assert!((q.next_due - 10.0).abs() < 1e-4, "余项 20−10 重定基");
        assert!((q.last - 0.5).abs() < 1e-4, "carry=10.5−10");
        assert_eq!(q.frame_44, 1);
    }

    #[test]
    fn dispatch_gate_outcomes() {
        // 新条目（0x20000）：bit16 清→Fired。
        let fresh = QueueEntry {
            due: 1.0,
            serial: 1,
            comp: 1,
            flags: ENTRY_FLAG,
        };
        assert_eq!(dispatch_outcome(&fresh), DispatchOutcome::Fired);
        // 重臂旧条目（|=0x10000）：bit16 置→SuppressedOld（重臂=派发抑制）。
        let old = QueueEntry {
            flags: ENTRY_FLAG | REARM_OLD_FLAG,
            ..fresh
        };
        assert_eq!(dispatch_outcome(&old), DispatchOutcome::SuppressedOld);
        // bit0 置（周期位）∧bit16 清→重插臂未档。
        let periodic = QueueEntry {
            flags: ENTRY_FLAG | 1,
            ..fresh
        };
        assert_eq!(
            dispatch_outcome(&periodic),
            DispatchOutcome::FiredReinsertUnclosed
        );
    }

    #[test]
    fn pump_quantum_chopping_and_tail() {
        let c = MotionCells {
            zero_cell: 0.0,
            step_gate: 1.0,
            tail_window: 1.0,
            cap_subtrahend: 0.0,
            quantum: 0.1,
        };
        // 宿主门非零→整泵跳过。
        let j = pump_due_batches(1, 1.0, &c, &mut []);
        assert_eq!(j, vec![PumpStep::GateSkip]);
        // t=0.25·quantum=0.025<0.1：快环零轮+尾段 0.025。
        let mut q1 = MotionQueue::default();
        let mut q2 = MotionQueue::default();
        q1.re_arm(None, 1, 0.02);
        let j = pump_due_batches(0, 0.025, &c, &mut [&mut q1, &mut q2]);
        assert_eq!(
            j,
            vec![PumpStep::TailRemainder(vec![1, 0])],
            "0.025<quantum：JBE 快环零轮直入尾段"
        );
        // t=0.25：两轮量子（0.1/0.1）+尾段 0.05；队内 due=0.02 条目首轮即弹。
        let mut q1 = MotionQueue::default();
        q1.re_arm(None, 1, 0.02);
        let j = pump_due_batches(0, 0.25, &c, &mut [&mut q1]);
        assert_eq!(j.len(), 3);
        assert_eq!(j[0], PumpStep::QuantumRound(vec![1]));
        assert_eq!(j[1], PumpStep::QuantumRound(vec![0]));
        assert_eq!(j[2], PumpStep::TailRemainder(vec![0]));
        // 余量 < 零元（JC 正向式）→零动作行。
        let c_neg = MotionCells {
            zero_cell: 0.1,
            quantum: 0.05,
            ..c
        };
        let j = pump_due_batches(0, 0.06, &c_neg, &mut []);
        assert_eq!(
            j,
            vec![PumpStep::QuantumRound(vec![]), PumpStep::TailBelowZero]
        );
    }

    #[test]
    fn apply_step_snap_path_via_zero_arm() {
        // 零臂（门 2）→OUT_B=零元 →|v|=0 →|v|−zero|=0<吸附阈 →吸附臂落点=
        // 目标点；快照/重臂/速度装位/清位全序走通。
        let c = cells(1_000.0, 1.0);
        let node = ClockNode {
            anchor: 0.0,
            anchor_frame: 0,
            rate: 0.0,
        };
        let mut comp = MotionComp::default();
        let mut prov = MotionProvider::new(0.0, 0, [0.0, 0.0], [0.0, 0.0]);
        let mut queue = MotionQueue::default();
        let args = ApplyArgs {
            opx: 0.0,
            speed: 5.0,
            target: [3.0, 4.0, 0.0],
            p4: 1.0,
            p5: 1.0,
            comp_id: 9,
        };
        let out = apply_step(&mut comp, &mut prov, &mut queue, &node, &args, &c);
        assert!(out.step.zero_arm);
        assert!(prov.writes.iter().any(|w| w.notified), "吸附臂 bf00 通知位");
        let landed = prov.pos;
        assert!(
            (landed[0] - 3.0).abs() < 1e-3 && (landed[1] - 4.0).abs() < 1e-3,
            "吸附落点=目标 {landed:?}"
        );
        assert!(
            matches!(comp.angle, AngleValue::ZeroCell),
            "零臂 v² 不过角度门"
        );
        assert_eq!(comp.state_30 & 2, 0, "尾 e4f0 清位");
        assert!(matches!(out.journal.last(), Some(ApplyStep::StateOff)));
        assert!(out
            .journal
            .iter()
            .any(|s| matches!(s, ApplyStep::TrioUnclosed { .. })));
        // 重臂以夹取 t：零臂 OUT_C=0 → t=min(0,cap,p4)=0 → t'=1e-4 下限。
        assert!((queue.entries[comp.queue_entry.unwrap()].due - 1.0e-4).abs() < 1e-9);
        // 速度装位：OUT_B=零元 → vel 装零元。
        assert_eq!(prov.vel, [c.zero_cell; 2]);
    }

    #[test]
    fn apply_step_move_path_and_clamp() {
        // 直线移动：OUT_B=(60,80)、|v|=100、夹取双层生效、角度主臂未闭。
        let c = cells(1.0, 1.0);
        let node = ClockNode {
            anchor: 0.0,
            anchor_frame: 0,
            rate: 0.0,
        };
        let mut comp = MotionComp::default();
        let mut prov = MotionProvider::new(0.0, 0, [0.0, 0.0], [0.0, 0.0]);
        let mut queue = MotionQueue {
            next_due: 3.0,
            ..Default::default()
        };
        let args = ApplyArgs {
            opx: 0.0,
            speed: 100.0,
            target: [300.0, 400.0, 0.0],
            p4: 1000.0,
            p5: 1.0,
            comp_id: 1,
        };
        let out = apply_step(&mut comp, &mut prov, &mut queue, &node, &args, &c);
        assert!(!out.step.zero_arm);
        assert!((out.clamped_t - 3.0).abs() < 1e-4, "cap=next_due−sub 夹取");
        assert!(
            (comp.v_magnitude - 100.0).abs() < 0.2,
            "|v|={}",
            comp.v_magnitude
        );
        assert!(matches!(comp.angle, AngleValue::Unclosed), "v²=10⁴ 过门");
        // 非吸附：|v|−0=100 ≥ 吸附阈 →无 bf00 写。
        assert!(!prov.writes.iter().any(|w| w.notified));
        // 速度装位=OUT_B。
        assert!(
            (prov.vel[0] - comp.out_b[0]).abs() < 1e-3
                && (prov.vel[1] - comp.out_b[1]).abs() < 1e-3
        );
        // 重臂 due=last(0)+min(5,3,1000)=3。
        let e = &queue.entries[comp.queue_entry.unwrap()];
        assert!((e.due - 3.0).abs() < 1e-4);
    }
}

// ===== E-0284 G 清单消费（clamp 装配/锚域/预步/键分发/装载 setup；2026-11-19） =====

/// G1 位级 clamp（FUN_6f773bf0 asm 直录，`evidence/summaries/e0284a-motion-g.txt`）：
/// `~((v_bits+0xfd000000 ^ v_bits)>>0x1f) & (v_bits+0xfd800000)`——SAR 符号位
/// 扩展取 NOT 成选择掩码（同号→全 1 保留 `v+0xfd800000`；异号→0）。
/// 位型域直录非数值语义（对正常数≈指数域 −3 缩放（符号保留）；正极小/
/// 次正规→0——按 asm 不猜业务名）。
pub fn clamp_bits(v: f32) -> f32 {
    let b = v.to_bits();
    let t1 = b.wrapping_add(0xfd00_0000);
    let t2 = b.wrapping_add(0xfd80_0000);
    let mask = !(((t1 ^ b) as i32) >> 31) as u32;
    f32::from_bits(mask & t2)
}

/// G1 五连装配产物（两臂公用；臂 1 中 clamp(param_4)/clamp(cfg_70) 计算
/// 未传 fba0——asm 局部死值如实承载）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClampPentad {
    /// clamp(param_9)（臂 1=cfg_70 读值经 FUN_6f0528b0 软浮点；臂 2=param_4）。
    pub v9: f32,
    /// clamp(cfg_70)（DAT_6fbb82bc+0x70 读）。
    pub cfg70: f32,
    /// clamp(cfg_6c)（DAT_6fbb82bc+0x6c 读；fba0 第三实参）。
    pub cfg6c: f32,
    /// clamp(param_4)。
    pub p4: f32,
    /// clamp(*param_5)（fba0 第二实参源）。
    pub p5: f32,
    /// clamp(*param_1)（fba0 第一实参源）。
    pub p1: f32,
}

/// G1 五连 clamp 装配（两臂的位级公式五连应用；`arm2=false`→臂 1
/// param_9==0 支）。fba0 实参映射=臂 1 (p1,p2,cfg6c)；臂 2 走 fde0
/// （p1,p5,v9=clamp(param_4) 三值+FUN_6f037350 解析产物）。
pub fn clamp_pentad(cfg70: f32, cfg6c: f32, p4: f32, p5: f32, p1: f32, arm2: bool) -> ClampPentad {
    ClampPentad {
        v9: clamp_bits(if arm2 { p4 } else { cfg70 }),
        cfg70: clamp_bits(cfg70),
        cfg6c: clamp_bits(cfg6c),
        p4: clamp_bits(p4),
        p5: clamp_bits(p5),
        p1: clamp_bits(p1),
    }
}

/// 无效锚位型（G2/G9 共用 0xFFFFFFFF=NaN 位）。
pub const ANCHOR_INVALID_BITS: u32 = 0xffff_ffff;

/// G2 步进尾段锚写（FUN_6f11fde0 尾段）：p3≠0→[comp+0x68]=[p3+0x14]、
/// [comp+0x6c]=[p3+0x18]（锚对象 {+0x14,+0x18}）；p3==0→双槽 0xFFFFFFFF
/// 无效锚。返恒 1（fde0 双支同值）。
pub fn set_anchor_current(comp: &mut MotionComp, anchor: Option<[f32; 2]>) -> u32 {
    comp.anchor_current = match anchor {
        Some([x, y]) => [x.to_bits(), y.to_bits()],
        None => [ANCHOR_INVALID_BITS; 2],
    };
    1
}

/// G4 预步 a（FUN_6f11e060）：[comp+0x1c]≠0→**队条目 |=0x10000 挂起旗
/// +comp+0x1c 摘链（置空）**；==0→无操作。返=是否摘链。
/// （+0x10000 与 re_arm 旧条目旗同值同域——挂起/重臂共用池节点旗位。）
pub fn prestep_detach(comp: &mut MotionComp, queue: &mut MotionQueue) -> bool {
    match comp.queue_entry.take() {
        Some(idx) => {
            if let Some(e) = queue.entries.get_mut(idx) {
                e.flags |= REARM_OLD_FLAG;
            }
            true
        }
        None => false,
    }
}

/// G4 预步 b 惰建请求（FUN_6f1203a0 的 FUN_6f11df40 调用形）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SchedRequest {
    /// DAT_6fbb81d4 零元 cell（df40 首参——BSS 零镜像纪律经 cells 供给）。
    pub zero_cell: f32,
    /// fourCC 键 0x706a7e65（字节 65 7e 6a 70）。
    pub key: u32,
}

/// G4 预步 b（FUN_6f1203a0）：[comp+0x20]==0→FUN_6f11df40(&zero_cell,
/// 0x706a7e65) 惰建重臂请求；≠0→无操作（返 None）。请求执行（重臂+
/// sched_link 置位）归调用方（E-0250 [`MotionQueue::re_arm`] 面）。
pub fn ensure_scheduled(comp: &MotionComp, cells: &MotionCells) -> Option<SchedRequest> {
    if comp.sched_link == 0 {
        Some(SchedRequest {
            zero_cell: cells.zero_cell,
            key: 0x706a_7e65,
        })
    } else {
        None
    }
}

/// G7 键分发站键（FUN_6f039010：`vt+8(0x40190065, p1, p2)`——0xd019c
/// 到期链下游观察者带事件键）。
pub const DISPATCH_KEY_40190065: u32 = 0x4019_0065;

/// G7 键分发调用形（FUN_6f039010 直录：宿主 vt+8 虚调三实参）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DispatchCall {
    /// 键 0x40190065。
    pub key: u32,
    /// param_1（G1 尾=param_6）。
    pub target: u32,
    /// param_2（G1 尾=vt+0x14 结果，param_7≠0 时覆写）。
    pub result: i32,
}

/// G1/G7 尾段（FUN_6f773bf0 尾）：`vt+0x14()` 虚调结果→param_7≠0 覆写
/// →FUN_6f039010(param_6, result) 键分发。
pub fn tail_dispatch(vt_result: i32, override_p7: Option<i32>, target: u32) -> DispatchCall {
    DispatchCall {
        key: DISPATCH_KEY_40190065,
        target,
        result: override_p7.unwrap_or(vt_result),
    }
}

/// G9 装载锚对（+0x2c/+0x30 位对；与 G2 +0x68/+0x6c 步进锚对同构——
/// 装载期 vs 步进期两锚对）。
pub type LoadAnchorPair = [u32; 2];

/// AGILE 域对象（FUN_6f037350 解析产物，tag 0x2b61676c 门；G9b 取
/// {+0x14,+0x18}）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AgileAnchorObj {
    /// +0x14。
    pub x: f32,
    /// +0x18。
    pub y: f32,
}

/// G9 装载 setup a（FUN_6f6b1280）：复位锚对=[0xFFFFFFFF;2]。
/// （FUN_6f6b4a60()≠0→FUN_6f6356a0(0) 前置段=域级宿主链，产品沿留。）
pub fn load_setup_reset() -> LoadAnchorPair {
    [ANCHOR_INVALID_BITS; 2]
}

/// G9 装载 setup b（FUN_6f6b8a40）：头部先 setup_a 复位→param_1≠0→
/// FUN_6f6356a0(1)+FUN_6f037350 解析→tag==0x2b61676c 门→锚对=
/// [obj+0x14,obj+0x18]；解析 null/门不过→[0xFFFFFFFF;2]。param_1==0
/// →维持复位对（体尾 return 前置段）。
pub fn load_setup_b(param_1: bool, resolved: Option<&AgileAnchorObj>) -> LoadAnchorPair {
    let base = load_setup_reset();
    if !param_1 {
        return base;
    }
    match resolved {
        Some(obj) => [obj.x.to_bits(), obj.y.to_bits()],
        None => base,
    }
}

/// G10 CUnit vt 槽值钉（read_bytes 0x6fa4a7e8/0x6fa4a81c）：
/// +0xe4=0x6f650050（=E-0264 vt+0xe0 渲染位置同体——「速度 getter」
/// 假说对位失败：槽标号差 4，速度 getter 在邻槽或任务档标号错位）。
pub const CUNIT_VT_E4: u32 = 0x6f65_0050;
/// +0x118=0x6f66b120（增补二定谳：混合双域读出器，见 [`vt118_mixed_read`]）。
pub const CUNIT_VT_118: u32 = 0x6f66_b120;

// ===== E-0284 增补二消费（G8 延迟体/G10 vt+0x118；2026-11-20） =====

/// G8 延迟体状态域（FUN_6f6b2480 宿主延迟对象；包装体=FUN_6f52d670
/// AGILE 借出→vt+0x1c→句柄解析 FUN_6f02fbf0→引用+1→本体→FUN_6f52ef50）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeferredMotionState {
    /// +0xb4 重施加计数（本体头部 `-=1`；归零→vt+0xa8 终局）。
    pub count: u32,
    /// +0xc4 速度域（`|v|>=eps` 判定源；软浮点 ABS）。
    pub speed: f32,
    /// +0x44 回调值域（`|cb|<eps` 到达脱离门二）。
    pub callback_value: f32,
    /// +0x8 旗字节 bit3（置位→再施加第三实参=目标 vt+0xb8 返回值）。
    pub flag8_bit3: bool,
}

/// G8 延迟体步进产物（FUN_6f6b2480 体序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeferredOutcome {
    /// vt+0xa8 终局（门关/计数归零/到达脱离/目标解析 miss 四支汇合）。
    Finalize,
    /// FUN_6f6b6700 再施加（=装载首施加同体）；cb_arg=[this+8]&8 时
    /// 目标 vt+0xb8 返回值，否则 0（体尾 `uVar8=0; if(bit3) uVar8=uVar2`）。
    Reapply { cb_arg: Option<u32> },
}

/// G8 延迟体步进（FUN_6f6b2480 体序直录）：门（FUN_6f6b4aa0()≠0）→
/// 计数递减→归零→终局；未归零且 `|speed|>=eps` 且 `|callback_value|<eps`
/// →终局（到达脱离双门）；目标解析（FUN_6f6b36a0 形）miss→终局；
/// 否则再施加。eps=`DAT_6fb59398`（0.001f——E-0211 增补N real 相等 ε）。
///
/// 体序注记（不建模沿留）：`|speed|>=eps` 支内另有 [this+0x40] fn 表
/// 槽 0 双参调用（配置读值,1）——发射回调形，体语义未证；目标点选取
/// this vt+0xa0 回退支（iVar4==0）与目标 vt+0xe4 三参/vt+0x118 连读
/// =目标点/速度求值段，归 [`vt118_mixed_read`] 域。
pub fn deferred_step(
    st: &mut DeferredMotionState,
    gate_open: bool,
    eps: f32,
    target_present: bool,
    target_vt_b8_ret: u32,
) -> DeferredOutcome {
    if !gate_open {
        return DeferredOutcome::Finalize;
    }
    st.count = st.count.saturating_sub(1);
    if st.count == 0 {
        return DeferredOutcome::Finalize;
    }
    if st.speed.abs() >= eps && st.callback_value.abs() < eps {
        return DeferredOutcome::Finalize;
    }
    if !target_present {
        return DeferredOutcome::Finalize;
    }
    DeferredOutcome::Reapply {
        cb_arg: st.flag8_bit3.then_some(target_vt_b8_ret),
    }
}

/// G10 vt+0x118 输入域（FUN_6f66b120 宿主 this 的四个读点）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vt118Inputs {
    /// [this+0x228] 默认域（uVar5 初值）。
    pub dom_228: f32,
    /// [this+0x22c] 域（uVar4 初值）。
    pub dom_22c: f32,
    /// FUN_6f61be20(1,0,1,1)+FUN_6f46f440(…,1,0,1,1) GetOrAdd 命中态
    /// （FUN_6f46f440=E-0253 资源量+0x6c 同原语三用）。
    pub get_or_add_hit: bool,
    /// 命中覆写值（FUN_6f667780 读→uVar4/+0x22c 源）。
    pub override_22c: f32,
    /// 命中覆写值（FUN_6f667710 读→uVar5/+0x228 源）。
    pub override_228: f32,
    /// [this+0x1fc]（==0x20 门左）。
    pub dom_1fc: u32,
    /// [this+0x280] 旗字节（&0x20 门右）。
    pub dom_280: u8,
}

/// G10 vt+0x118 混合双域读出器（FUN_6f66b120 体序直录）：初值
/// uVar4=[this+0x22c]/uVar5=[this+0x228]；GetOrAdd 命中→双双覆写
/// （FUN_6f667780/6f667710 读值）；门 `[this+0x1fc]==0x20 ∧
/// [this+0x280]&0x20` →输出 uVar4（+0x22c 源），否则 uVar5
/// （+0x228 源）。单出参（*param_1 写槽）。
pub fn vt118_mixed_read(i: &Vt118Inputs) -> f32 {
    let (mut u_var4, mut u_var5) = (i.dom_22c, i.dom_228);
    if i.get_or_add_hit {
        u_var4 = i.override_22c;
        u_var5 = i.override_228;
    }
    if i.dom_1fc == 0x20 && (i.dom_280 & 0x20) != 0 {
        u_var4
    } else {
        u_var5
    }
}
