//! 弹道／驱动体运动步进核（E-0250 主班+增补一/二/三消费，2026-11-17；增补四
//! 落码契约 C1..C10 消费，2026-11-26 B2 写码窗——证据=B1 取证班 R34；适用
//! 范围收窄 2026-11-30 B4 写码窗——E-0250 增补五事实 AD／勘正候选 15）。
//!
//! # 适用范围
//!
//! 本模块的步进合成／施加体（`FUN_6f11ff20`／`fba0`／`fde0`）与 0xd019c 到期
//! 链是**弹道／驱动体（ProjectilePosition 持有者）的运动步进**：施加核
//! `FUN_6f773bf0` 的全部静态来路是 `FUN_6f6b6700`←弹道族四个虚槽方法
//! （CMissileBounce +0xbc 等），四体函数指针字为零；路径带 997 处直接站零指向
//! 施加核；CBhPoProjectile 只经驱动体 +0x78 的包装器惰建。**单位行走的静态
//! 路径不经过它**——单位移动订单走 `CMoveReq`→路径带（CLrPath 族每帧步进
//! 体：E-0250 增补六已取证，落码于 [`super::motion_walk_step`]／
//! [`super::motion_walk`]）。把它接到单位输入上跑通（产品链）证明的是自洽，
//! **不是引擎单位行走的还原口径**，不以它为单位移动立契约。
//!
//! # 再施加归属（E-0250 增补六事实 AK／落码契约 C21，2026-12-01）
//!
//! 再施加只存在于弹道行为（`FUN_6f6b6700` 四直调站里仅 CMissileBounce
//! vt+0xbc `FUN_6f6b2480` 是再施加，其余三站是发射）：**本模块与
//! [`super::motion_chain`] 的「到期→预步→延迟体再施加」承载只属弹道核**；
//! 引擎单位行走每帧由簇更新直接装速、全程不经发射分派（两通道负结论）——
//! 产品以本核承载单位输入并逐帧再施加，与引擎单位行走**不相容**；单位行走
//! 的实现（[`super::motion_walk`]）不挂再施加。
//!
//! # 可执行转录链
//!
//! asm 权威，`_dump/e0250-c3/c4/d1` 与
//! `evidence/summaries/e0250e-bodies-asm.txt`：步进合成 [`step_compose`]
//! （FUN_6f11ff20 全式）×施加体主序 [`apply_step`]（FUN_6f11fba0 自
//! e4f0(1,0,0) 起）×位置双域 [`MotionProvider`]（现行位=锚/帧外插读
//! FUN_6f1095f0+对解 FUN_6f03ebf0+仿射写 FUN_6f10cb20）×重臂
//! [`MotionQueue::re_arm`]（FUN_6f11dfc0）×到期推进 [`MotionQueue::walk`]
//! （FUN_6f036f10 walker——comp 队列=族3〔事实W#1〕，WS12 复钉/WS15 勘正；
//! [`MotionQueue`] 实现转录基=增补三 6f036fb0 lane 模板，机制 52 条同构）。
//! 软浮点全族=[`super::softfloat`]。
//!
//! **cell 供给（增补四 C1）**：七个 BSS 运行期 cell 各恰一处写站＝静态初始化
//! 器 thunk（[`super::motion_values`]），[`MotionCells::default`]＝
//! DLL_PROCESS_ATTACH 后的静态初值——产品缺省即引擎初值，不再依赖显式
//! 供给；运行期若被改写（本档未证）仍可经 `set_cells` 覆盖。
//!
//! **增补四闭合面**：角度主臂（[`super::motion_angle::angle_of`]：门比 |v|、
//! acos 核两表转录）；FLT_MAX 三连（[`super::motion_provider::MotionProvider::
//! install_velocity`]：确定性写 provider +0x88/+0xc4/+0xc8）；ce30 全式
//! （[`super::motion_provider::MotionProvider::accel_increment`]）；预步
//! callee 与 vt+0x48 目标体（[`super::motion_dispatch`]）；重插臂与堆序
//! （FUN_6f0364c0 转录，派发三态门不变）；provider 锚帧同步
//! （[`MotionProvider::affine_write`] 尾＝FUN_6f10d7e0）。
//!
//! **增补五闭合面（2026-11-30）**：ce30 超限缩放支 `FUN_6f10c3c0`＋
//! `FUN_6f054380`（[`super::motion_scale`]）；vt+0x48 第二支
//! （[`super::motion_dispatch::vt48_dispatch`]：摘 comp+0x20 槽＋以
//! `[entry+0x1c]` 为事件码的监听者通知——不把该字当对象指针）；世界域↔
//! provider 域换算位级（[`super::motion_convert`]，世界÷32、原点＝地图矩形
//! 左下角；本链仍以世界单位承载）；地图域矩形与钳制
//! （[`super::motion_mapdomain`]）。
//!
//! 未闭边界（结构化登记，不猜不吞）：
//! - 类型 #1 时同步 0x6f034fd0／堆弹核 0x6f0320d0 与类型 #2 对应体归一化
//!   零差异（增补五事实 AE.4；弹环与时同步现行转录自类型 #2 的
//!   0x6f0351a0／0x6f035010）；
//! - 派发对 FUN_6f10cc20/cce0（变更节点通知）与 vt 槽21 通知 → journal 行；
//! - 时钟头 mgr+0x14／+0x68 在产品以绝对时间单钟承载（E-0284 G11 单队列
//!   注记同源）；comp+0x14 bit31 置位的 AsyncIdle 域不建模；
//! - 单位行走＝路径带 CLrPath 族每帧步进体：E-0250 增补六已取证并落码于
//!   [`super::motion_walk`]（本核不承载）；寻路层（C23）阻塞。

use super::motion_values::{FLUSH_EPS_BITS, SNAP_EPS_BITS, WALKER_TOL_BITS};
use super::softfloat::{int_to_f32, soft_add, soft_div, soft_mul, soft_rcp, soft_sqrt, soft_sub};

// ── 子模块注记：步进合成、到期队列/泵与 E-0284 G 清单消费各自成文件 ──
mod g_list;
mod queue;
mod step;

pub use g_list::*;
pub use queue::*;
pub use step::*;
// ===== 常量锚（E-0250 增补三【九】read_bytes 钉值；增补四 C2 位型勘正） =====

/// 外插 flush 阈 DAT_6fb59394（位型 0x38D1B717≈1e-4）；重臂下限同 cell。
pub const FLUSH_EPS: f32 = f32::from_bits(FLUSH_EPS_BITS);
/// 吸附阈 DAT_6fb59398（位型 0x3A83126F＝0.00100000005；增补四 C2）。
const SNAP_EPS: f32 = f32::from_bits(SNAP_EPS_BITS);
/// walker 冲零容差 DAT_6fb59470（位型 0x3556BF95＝8.00000009e-07；增补四 C2）。
const WALKER_TOL: f32 = f32::from_bits(WALKER_TOL_BITS);
/// 重入队旗（dfc0 旧条目 |=0x10000）。
const REARM_OLD_FLAG: u32 = 0x1_0000;
/// 到期条目旗（池化节点 entry+0x10=0x20000）。
const ENTRY_FLAG: u32 = 0x2_0000;

// ===== BSS 零镜像 cell 组（静态初值=增补四事实U 写站 thunk；运行期可显式覆盖） =====

/// BSS 运行期 cell 组（E-0250 增补四事实U：写站＝.text 静态初始化器 thunk，
/// 由 `MSVCR120!_initterm` 在 DLL_PROCESS_ATTACH 时调用——磁盘零≠运行期
/// 值）。[`Default`]＝静态初值位型；调用方按运行期域经 `set_cells` 覆盖。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionCells {
    /// DAT_6fbb81d4 零元 cell（步进门 1/零臂输出/冲零/walker 五处同用）；
    /// thunk 0x6f001a30 `Float(0)`。
    pub zero_cell: f32,
    /// DAT_6fbc6a48 步进门 2 乘子；thunk 0x6f004650 `软除(1,100)`＝
    /// 0x3C23D70B（比 IEEE 0.01f 高 1 ulp）。
    pub step_gate: f32,
    /// DAT_6fbc6a4c 尾乘窗（OUT_A 两输出式的 t=D6a4c·p5）；thunk 0x6f004690
    /// `Float(−4)`。
    pub tail_window: f32,
    /// DAT_6fbb81d8 夹取减数（cap=[queue+0x48]−D81d8；兼线扫步长）；thunk
    /// 0x6f001b30 `Float(1)`。
    pub cap_subtrahend: f32,
    /// DAT_6fbb82d4 泵步长（到期批处理快环量子）；thunk 0x6f001e20
    /// `Float(299)`。
    pub quantum: f32,
}

impl Default for MotionCells {
    /// 七 cell 静态初值（C1）：位型出自各自初始化器 thunk 的写入值。
    fn default() -> Self {
        Self {
            zero_cell: f32::from_bits(super::motion_values::CELL_ZERO_CELL_BITS),
            step_gate: f32::from_bits(super::motion_values::CELL_STEP_GATE_BITS),
            tail_window: f32::from_bits(super::motion_values::CELL_TAIL_WINDOW_BITS),
            cap_subtrahend: f32::from_bits(super::motion_values::CELL_CAP_SUBTRAHEND_BITS),
            quantum: f32::from_bits(super::motion_values::CELL_QUANTUM_BITS),
        }
    }
}

// ===== 位置双域（事实R：现行位=锚/帧外插读，非直存） =====

/// 时钟头快照（FUN_6f1095f0 域：head+0x40/+0x44/+0x48={last,帧计数,速率}）。
///
/// 增补四事实Y.7：仿射写尾 FUN_6f10d7e0 把 `{head.last, head.frame}` 拷入
/// provider 锚/帧（[`MotionProvider::affine_write`]）——本类型即该拷贝的源
/// 快照。head 由 `[prov+0x14]` bit31 选 mgr+0x68／mgr+0x14；产品单钟承载：
/// last＝绝对时刻、帧计数恒 0、速率（head+0x48）未建模。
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
    /// `[prov+0x88]` 速度上限（FUN_6f10c690 写；ce30 超限缩放与节点 bit29
    /// 的依据）。引擎构造初值＝FLT_MAX（增补五事实 AE.7：`CPoPos` 构造器
    /// `FUN_6f0fc040` 读 `[0x6fb59478]`）；产品构造以 0 位型承载（建模流内
    /// 首个 ce30 之前必经三连写入——承载位形未改）。
    pub cap_88: f32,
    /// `[prov+0xc4]` 上限域（FUN_6f11f460 写，this=provider；增补四 C5）。
    pub lim_c4: f32,
    /// `[prov+0xc8]` 上限域（FUN_6f11f480 写，this=provider；增补四 C5）。
    pub lim_c8: f32,
    /// `[[prov+0x98]+0x40]` 节点旗（ce30 按 cap 置/清 bit29）。
    pub node_flags_40: u32,
    /// `[prov+0x30]` 监听者对象在否（FUN_6f1204b0 的通知门）。
    pub listener_present: bool,
    /// `prov->vt[0x50]()` 通知计数（ce30 flag≠0 支）。
    pub vt50_notify_count: u32,
    /// `[[prov+0x30]->vt[0x20]](&记录)` 监听者通知计数（FUN_6f1204b0）。
    pub listener_notify_count: u32,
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
            cap_88: 0.0,
            lim_c4: 0.0,
            lim_c8: 0.0,
            node_flags_40: 0,
            listener_present: false,
            vt50_notify_count: 0,
            listener_notify_count: 0,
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
    /// 软加×2）→**锚帧同步**（C10：0x6f10cbbd `FUN_6f10d7e0(prov)`＝
    /// `prov+0x70:=head.last、prov+0x74:=head.frame`，head＝时钟头快照
    /// `node`）→派发对（FUN_6f10cc20/cce0 经 d7e0；体未档→journal 承载零
    /// 状态效果）。`notified`=bf00 的 vt 槽21 通知位。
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
        // FUN_6f10d7e0→FUN_6f108e40：*a=[head+0x40]（last）、*f=[head+0x44]（帧）。
        self.anchor = node.anchor;
        self.frame = node.anchor_frame;
        self.pos
    }
}

// ===== 施加体主序（FUN_6f11fba0 自 e4f0(1,0,0) 起） =====

/// 运动组件 `NIpse::CBhPoProjectile` 槽位（增补四事实V 字段表：+0x30 旗/
/// +0x38 OUT_A/+0x40 镜像/+0x48·4c z 域/+0x50 OUT_B/+0x58 |v|/+0x5c 角度/
/// +0x60·64 快照/+0x74·78 镜像/+0x1c·0x20 两指针槽）。
#[derive(Debug, Clone, PartialEq)]
pub struct MotionComp {
    /// +0x30 旗（bit0=有效、bit1=e4f0 位、bit18=复位标）。
    pub state_30: u32,
    /// +0x38/+0x3c OUT_A 两输出式。
    pub out_a: [f32; 2],
    /// +0x40/+0x44 现位镜像（施加体每轮自对解重写）。
    pub cur_mirror: [f32; 2],
    /// +0x48（*p1 写槽；z 域——p1 业务名沿留⑯）。
    pub z_basis: f32,
    /// +0x4c（p3[2] 写槽）。
    pub z_target: f32,
    /// +0x50/+0x54 OUT_B 速度向量。
    pub out_b: [f32; 2],
    /// +0x58 |v|。
    pub v_magnitude: f32,
    /// +0x5c 角度（增补四 C3：[`super::motion_angle::angle_of`] 数值槽，
    /// ∈[0,2π)，门不过=零元）。
    pub angle: f32,
    /// +0x60/+0x64 快照槽（queue.last/queue.+0x44）。
    pub snap_slots: [f32; 2],
    /// +0x74 speed 镜像。
    pub speed_mirror: f32,
    /// +0x78 *p4 镜像。
    pub p4_mirror: f32,
    /// +0x1c 定时条目指针槽（FUN_6f11dfc0 存；产品=条目 serial 身份，None=0）。
    pub timer_entry: Option<u32>,
    /// +0x68/+0x6c 当前锚对（E-0284 G2：fde0 步进尾段 p3 锚写——
    /// Some{+0x14,+0x18}→位对直写；p3==0→双槽 0xFFFFFFFF（NaN 位型
    /// 无效锚）。位对承载（消费侧 from_bits）。
    pub anchor_current: [u32; 2],
    /// +0x20 后续请求条目指针槽（FUN_6f11df40 存；FUN_6f1203a0 门
    /// `==0` 惰建——键 'e~jp'；到期走 vt+0x48 第二支＝本槽被
    /// FUN_6f11e040 摘，增补五 C16）。产品=条目 serial 身份。
    pub sched_entry: Option<u32>,
    /// +0xc 基类字（CPrBehavior 构造清零；FUN_6f1204b0 监听者记录读；写方未取）。
    pub word_c: u32,
    /// +0x10 基类字（同上）。
    pub word_10: u32,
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
            angle: 0.0,
            snap_slots: [0.0; 2],
            speed_mirror: 0.0,
            p4_mirror: 0.0,
            timer_entry: None,
            anchor_current: [0; 2],
            sched_entry: None,
            word_c: 0,
            word_10: 0,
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
    /// *p4（BSS DAT_6fbb8240 运行期值；夹取第二成员——静态初值 60.0）。
    pub p4: f32,
    /// *p5（下单域 param_5；尾乘窗乘子源）。
    pub p5: f32,
    /// comp 身份（队条目 entry+0x18）。
    pub comp_id: u32,
}

/// 施加序 journal 步（审计带；未闭体=显式行）。
#[derive(Debug, Clone, PartialEq)]
pub enum ApplyStep {
    /// 预步（fba0 头 `CALL 6f11f9d0`；门=[comp+0x1c] 队条目非空）：摘链＋
    /// （复位标时 `e4f0(1,0,0)`）＋再锚定（base+=vel·syn）＋速度清零
    /// （`bf30({−vx,−vy},1)`）＋惰建后续请求（`FUN_6f1203a0`）。首施加
    /// （装载时 comp+0x1c 空）跳过。
    PreStep {
        /// 再锚定基点（provider 在场时）。
        base: Option<[f32; 2]>,
        /// 新建的后续请求条目 serial。
        follow_up: Option<u32>,
    },
    /// e4f0 置位（+0x30|=2）。
    StateOn,
    /// e4f0 清位（+0x30&=~2；on==0 支）。
    StateOff,
    /// 步进合成零臂触发。
    StepZeroArm,
    /// 吸附臂写（bf00：对解重读+目标 delta+通知）。
    SnapWrite { target: [f32; 2], landed: [f32; 2] },
    /// 快照（comp+0x60/+0x64）。
    Snapshot([f32; 2]),
    /// 重臂（due/serial）。
    ReArmed { due: f32, serial: u32 },
    /// 速度装位三连（增补四 C5 确定性写：`[prov+0x88]`／`[prov+0xc4]`／
    /// `[prov+0xc8]`←实参；三槽同为 FLT_MAX 位型 0x7F7FFFFF）。
    LimitsInstalled { cap: u32, c4: u32, c8: u32 },
    /// 6c690 的 `|v|>cap` 支（零增量 `bf30({零元,零元},0)`：速度不变，ce30
    /// 随后入缩放未闭支；cap=FLT_MAX 时对有限速度不触发）。
    CapExceeded,
    /// 速度装位尾段完成（vel 新值）。
    VelocityInstalled([f32; 2]),
    /// ce30 flag≠0 支的 `prov->vt[0x50]()` 通知。
    VelocityNotify,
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
/// 全序：**预步**（门=[comp+0x1c] 非空：[`super::motion_dispatch::prestep_f9d0`]
/// →摘链＋再锚定＋速度清零＋惰建后续请求）→e4f0(1,0,0)→speed/p4 镜像→
/// syn 读+对解→镜像/槽写→三槽软减→[`step_compose`]→[`clamp_step`]→
/// |v|/角度（[`super::motion_angle::angle_of`]）→吸附臂（`SNAP_EPS>|v|−zero|`
/// JBE 正向式）→快照→重臂 [`super::motion_dispatch::MotionQueue::re_arm_timer`]
/// （夹取 t）→速度装位（[`super::motion_provider::MotionProvider::install_velocity`]：
/// 三连＋bf30）→e4f0(0,1,1)。
pub fn apply_step(
    comp: &mut MotionComp,
    prov: &mut MotionProvider,
    queue: &mut MotionQueue,
    node: &ClockNode,
    args: &ApplyArgs,
    cells: &MotionCells,
) -> ApplyOutcome {
    use super::motion_angle::angle_of;
    use super::motion_dispatch::{prestep_f9d0, state_4f0};

    let mut journal = Vec::new();
    // 预步（fba0 头无条件 CALL；门在体内=[comp+0x1c]≠0）。
    let pre = prestep_f9d0(args.comp_id, comp, Some(prov), queue, node, cells);
    if pre.ran {
        journal.push(ApplyStep::PreStep {
            base: pre.accel.map(|(_, base)| base),
            follow_up: pre.follow_up_created,
        });
    }
    state_4f0(comp, true, false, false, queue); // FUN_6f11e4f0(comp,1,0,0)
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
    // fba0 0x6f11fcc6..0x6f11fd16：门比 |v|（非 v²）；out 写 comp+0x5c。
    comp.angle = angle_of(
        comp.out_b[0],
        comp.out_b[1],
        comp.v_magnitude,
        cells.zero_cell,
    );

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

    // 重臂 FUN_6f11dfc0(comp,&t,0)：预步已清 +0x1c 时无旧标记。
    let old = comp.timer_entry.take();
    let serial = queue.re_arm_timer(old, args.comp_id, clamped_t);
    comp.timer_entry = Some(serial);
    journal.push(ApplyStep::ReArmed {
        due: queue.entry_by_serial(serial).map_or(0.0, |e| e.due),
        serial,
    });

    // 速度装位（FUN_6f120320）：三连确定性写＋bf30(&delta,1)。
    let inst = prov.install_velocity(comp.out_b, node, cells);
    journal.push(ApplyStep::LimitsInstalled {
        cap: inst.written[0],
        c4: inst.written[1],
        c8: inst.written[2],
    });
    if inst.cap_exceeded {
        journal.push(ApplyStep::CapExceeded);
    }
    journal.push(ApplyStep::VelocityInstalled(prov.vel));
    journal.push(ApplyStep::VelocityNotify);
    state_4f0(comp, false, true, true, queue); // FUN_6f11e4f0(comp,0,1,1)
    journal.push(ApplyStep::StateOff);
    ApplyOutcome {
        journal,
        step,
        clamped_t,
        snapped,
    }
}
// ===== E-0284 增补二消费（G8 延迟体/G10 vt+0x118；2026-11-20） =====

/// G8 延迟体状态域（`FUN_6f6b2480` 宿主延迟对象；包装体=FUN_6f52d670
/// AGILE 借出→vt+0x1c→句柄解析 FUN_6f02fbf0→引用+1→本体→FUN_6f52ef50）。
/// 增补四事实X：宿主类＝**`CMissileBounce`**（vftable 0x6f9ebe4c 的 +0xBC
/// 槽，由其 +0xB4 更新体 `FUN_6f6afb60` 路由）——与队节点 entry+0x18 的 comp
/// （`NIpse::CBhPoProjectile`）**不是同一对象**；连接边＝施加分发体
/// `FUN_6f773bf0` 经 `FUN_6f773b90` 取 comp（见
/// [`super::motion_supply`]）。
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
/// 否则再施加。eps=`DAT_6fb59398`（位型 0x3A83126F＝0.00100000005——增补四
/// C2 勘正；旧记 9.7656e-4）。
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

#[cfg(test)]
mod tests;
