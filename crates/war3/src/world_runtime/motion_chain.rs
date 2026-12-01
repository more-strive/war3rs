//! 弹道／驱动体运动步进链——订单接单→到期批处理驱动的持续执行链（E-0250
//! 主班+增补一/二/三+E-0261/E-0262 消费，2026-11-18 移动窗接线刀；增补四落码
//! 契约 C1..C10 接线，2026-11-26 B2 写码窗；增补五 C11／C13／C16／C17 消费与
//! 适用范围收窄，2026-11-30 B4 写码窗；纯消费零新取证）。
//!
//! # 适用范围（E-0250 增补五事实 AD，勘正候选 15）
//!
//! 本链装配的步进核（`FUN_6f11ff20`／`fba0`／`fde0`）与 0xd019c 到期链是
//! **弹道／驱动体（ProjectilePosition 持有者）的运动步进**：施加核
//! `FUN_6f773bf0` 的全部静态来路是弹道族四个虚槽方法；CBhPoProjectile 只经
//! 驱动体 +0x78 的包装器惰建。**单位行走的静态路径不经过它**——单位移动订单
//! 走 `CMoveReq`→路径带（CLrPath 族每帧步进体：E-0250 增补六已取证，落码于
//! [`super::motion_walk_step`]／[`super::motion_walk`]）。本链把单位当输入跑
//! 通（R35／R36 的 e2e）证明的是「投射步进核在单位输入上自洽」，**不是引擎
//! 单位行走的还原口径**；不以该核为单位移动立契约。
//!
//! # 再施加归属（E-0250 增补六事实 AK／落码契约 C21，2026-12-01）
//!
//! 本链「定时条目到期→预步→延迟体再施加」的产品承载**只属弹道核**：引擎里
//! 再施加只存在于弹道行为（CMissileBounce vt+0xbc 节拍），单位行走每帧由簇
//! 更新直接装速、全程不经发射分派（两通道负结论）——与本链的逐帧再施加
//! **不相容**。单位行走的实现见 [`super::motion_walk`]（不挂再施加）；入口的
//! 0x11 点单流暂仍由本链承载（[`super::motion_wire`] 模块头边界 5）。
//!
//! # 链路
//!
//! 把既有部件接成持续执行链：接单（[`super::unit_orders`] 纯函数——订单
//! 记录／推入三型是单位侧已证面）→**装载即时首施加**（FUN_6f6b2c70：下单
//! 装载即直调 FUN_6f6b6700——asm 直读定谳，无独立首臂 t 选择）→
//! [`super::motion_exec::apply_step`]（预步/步进/夹取/吸附/重臂/速度装位）→
//! provider 双域位置（`base+vel·syn`）→到期批处理门驱动（FUN_6f02eef0 泵+
//! FUN_6f036fb0 walker，宿主=本链 `drive`）→**到期派发**（FUN_6f037140 三态
//! 门→vt+0x48 目标体 [`super::motion_dispatch::vt48_dispatch`]：定时条目到期
//! ＝预步〔锚定＋速度清零＋惰建后续请求〕，自身不重新施加；非定时条目＝摘
//! comp+0x20 槽＋监听者通知，增补五 C16）→延迟体再施加承载（CMissileBounce
//! +0xBC `FUN_6f6b2480` 族：读订单点→地图域钳制→再施加）→尾发射
//! FUN_6f039010(this,0xd019c,id)。
//!
//! 位置单一源=provider 对解：JASS 查询/实体快照/呈现接口一律经
//! [`UnitCommandRuntime::position_at`]（世界帧参数化；禁旁路改坐标）。
//!
//! # cell 与地图域
//!
//! **cell 供给（增补四 C1）**：[`MotionChainCells::default`]＝静态初值（七
//! cell 由 [`super::motion_values`] 的初始化器 thunk 位型给出）；p5（延迟对象
//! +0x8c）是对象域，保持显式。
//!
//! **地图域矩形（增补五 C11／C13，[`super::motion_mapdomain`]）**：
//! `[Agile+0x6c/0x70/0x74/0x78]`＝地形点表首／末记录角坐标的
//! `T(n)=128·(n−256)`；钳制 `FUN_6f02f150`＝每轴 `clamp(v, min, max−余量)`。
//! 入口经 [`super::motion_wire::reconcile`] 对账式供给
//! （[`UnitCommandRuntime::set_map_domain`]）；上界未供给（`None`）＝不钳
//! 上界，审计行明示。链仍以**世界单位**承载——provider 域换算原语
//! （[`super::motion_convert`]，世界÷32、原点＝矩形左下角）本刀只落向量、
//! 未接入链的实参装配。
//!
//! # 产品承载注记（取证缺口 G1..G12 清单在
//! `.zcode/plans/ev-motionchain-e0250-20261118.md`；G1/G2/G4/G7/G9/G10
//! 已消费于 `motion_exec` E-0284 节，G6/G8/G11/G12 处置见 e0284.md 增补二）
//!
//! - **驱动归属（增补四 C7）**：引擎里默认 comp 队列 mgr+0xbc 只由 GameTick
//!   门体 `FUN_6f02efc0` 驱动（不切量子），comp+0x14 bit31 置的 mgr+0x110 才由
//!   AsyncIdle 泵驱动；本链沿用单一 `drive` 承载，默认域位形＝`quantum=299.0`
//!   使快环零轮，等价于不切量子。
//! - **再施加的节拍**：引擎里定时条目到期只做预步，再施加来自 CMissileBounce
//!   更新体路由的延迟体（节拍未证）；本链以「定时条目到期→预步→延迟体再施加」
//!   的产品承载驱动——该耦合是产品近似，不是引擎接线。
//! - `'e~jp'` 后续请求条目：按 `FUN_6f1203a0`／`FUN_6f11df40` 真实入队（due=
//!   last+1e-4，参与 `[queue+0x48]` 夹取）；到期走 vt+0x48 第二支＝摘
//!   comp+0x20 槽＋以键为事件码的监听者通知（增补五 C16；journal 行
//!   [`MotionChainRow::DueSchedDetachNotify`]）。监听者 vt+0x18 的后续未转录。
//! - 6f773bf0 实参装配（五连 ÷2⁵ 缩放＋宿主原点减）已转录于
//!   [`super::motion_supply::dispatch_plan`]；本链仍以世界单位显式供给直入
//!   （E-0284 G1 既定口径）。
//! - 锚/帧写方（⑲）=仿射写尾同步（增补四 C10）；到达脱离=吸附+脱离+记录消解
//!   承载；停止触发=复位站 6f11da90 承载停走（原「行为带 6f651920」引用经 G3
//!   判读勘正退役）；队选位 [comp+0x14] bit31=单队列模型承载（G11 负观察）。

use std::collections::BTreeMap;

use super::formation_band::{
    group_member_order, GroupOrderContext, MemberOrderFields, MemberOrderOutcome, PlacementOracle,
    PlacementQuery, UnitRef,
};
use super::motion_dispatch::{vt48_dispatch, ListenerRecord, Vt48Outcome};
use super::motion_exec::{
    apply_step, dispatch_outcome, ApplyArgs, ApplyOutcome, ClockNode, DispatchOutcome, EntrySlot,
    MotionCells, MotionComp, MotionProvider, MotionQueue, PumpStep, QueueEntry,
};
use super::motion_mapdomain::{clamp_axis, MapDomainRect};
use super::motion_values::{CELL_MAP_MARGIN_BITS, CELL_P4_BITS};
use super::order_validation::{
    ring_fallback, RingFallbackArgs, RingFallbackResult, WalkabilityProbe,
};
use super::pathing::{world_to_grid, WalkabilityGrid};
use super::softfloat::{soft_add, soft_sub};
use super::unit_orders::{
    push_immediate_order, push_point_order, CUnitOrderRecord, OrderIntake, UnitOrderMasks,
    ORDER_MOVE, ORDER_NONE, ORDER_STOP,
};

// ===== VA/常量锚（E-0250 增补二/三+E-0261；增补四事实V/W/X；只锚证据面） =====

/// 延迟域装载族（下单装载即直调 6f6b6700；本链装载首施加的依据）。
pub const FN_DELAY_LOADER: u32 = 0x6f6b_2c70;
/// 到期回调（装载族/延迟体共用；speed=[this+0x54]、p5=[this+0x8c]）。
pub const FN_DUE_CALLBACK: u32 = 0x6f6b_6700;
/// 延迟体核心（E-0284 G8 定谳：[this+0xb4] 计数递减→归零/门关/到达
/// 脱离/目标 miss→vt+0xa8 终局；否则→FN_DUE_CALLBACK 再施加——
/// 与装载首施加同体）。增补四事实X：宿主类＝`CMissileBounce`（vftable
/// 0x6f9ebe4c），本体是其 **+0xBC 槽**（槽地址 0x6f9ebf08），由 +0xB4 更新体
/// `FUN_6f6afb60` 经基类 thunk 路由。
pub const FN_DEFERRED_BODY: u32 = 0x6f6b_2480;
/// 延迟体 AGILE 借出包装（E-0284 增补二 ⑰：借出+vt+0x1c+句柄解析
/// FUN_6f02fbf0→引用+1→FN_DEFERRED_BODY→FUN_6f52ef50；零 caller=
/// 间接调用所以 xrefs 空）。
pub const FN_DEFERRED_WRAPPER: u32 = 0x6f52_d670;
/// 施加分发体（this=延迟对象+0x78 子对象；`comp=FUN_6f773b90(this)`；
/// 地图域钳制+fba0/6f11fde0 双臂——实参装配见
/// [`super::motion_supply::dispatch_plan`]）。
pub const FN_MOTION_DISPATCH: u32 = 0x6f77_3bf0;
/// 地图域钳制（FUN_6f02f150：每轴 `v∈[下界, 上界−余量]`——增补五 C11；算式与
/// 锚见 [`super::motion_mapdomain`]）。
pub const FN_MAP_CLAMP: u32 = 0x6f02_f150;
/// 组件复位站（FUN_6f11da90，this=provider：再锚定+速度清零+provider +0xc4/+0xc0
/// 清零；增补五 C17）。
pub const FN_COMPONENT_RESET: u32 = 0x6f11_da90;
/// 内部事件发射体（FUN_6f773bf0 尾→FUN_6f039010(this,0xd019c,id)）。
pub const FN_EVENT_EMIT: u32 = 0x6f03_9010;
/// 事件键：运动内部键（0xd0196/0xd0198/0xd019c 三键共用发射体）。
pub const KEY_MOTION_EVENT: u32 = 0xd019c;
/// 复位站持有对象旗（[comp 持有者+0x88]|=0x100000）。
pub const RESET_OWNER_FLAG: u32 = 0x10_0000;

// ===== 运行期 cell 组（静态初值=增补四事实U；p5/地图域=显式供给） =====

/// 弹道／驱动体运动步进链 cell 组（`MotionCells` 五 cell＋地图域余量＋p4＋p5＋
/// 地图域矩形）。缺省＝引擎静态初值（C1）；p5 与地图域不属静态 cell，保持显式。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotionChainCells {
    /// 步进/泵 cell 组（零元/步进门/尾乘窗/夹取减数/泵步长）。
    pub motion: MotionCells,
    /// *p4（DAT_6fbb8240；初始化器 thunk 0x6f001cc0 `Float(60)`＝夹取第二
    /// 成员——`FUN_6f773bf0` 以 `push 0x6fbb8240` 直传 fba0）。
    pub p4: f32,
    /// p5（延迟对象 +0x8c；尾乘窗乘子源）——对象域，写方未证，显式供给。
    pub p5: f32,
    /// 地图域 x 下界＝`[Agile+0x6c]`＝`T(Xfirst)`（增补五 C11；地形点表首记录
    /// 角坐标）——宿主对象域，显式供给；构造缺省 0。
    pub map_lo_x: f32,
    /// 地图域 y 下界＝`[Agile+0x70]`＝`T(Yfirst)`。
    pub map_lo_y: f32,
    /// 地图域 x 上界＝`[Agile+0x74]`＝`T(Xlast)`（末记录角坐标）——钳制的另
    /// 一半；`None`＝未供给（只钳下界，审计行明示；引擎四字段同时写，此为产品态）。
    pub map_hi_x: Option<f32>,
    /// 地图域 y 上界＝`[Agile+0x78]`＝`T(Ylast)`。
    pub map_hi_y: Option<f32>,
    /// 地图域余量（DAT_6fbb8238；初始化器 thunk 0x6f001c20 `Float(32)`）。
    pub map_margin: f32,
}

impl Default for MotionChainCells {
    /// 静态初值（C1）：motion 五 cell、p4、map_margin 取初始化器位型；p5、地图域
    /// 下界以 0 位型承载（下界＝引擎构造缺省），上界未供给（调用方按运行期域给值）。
    fn default() -> Self {
        Self {
            motion: MotionCells::default(),
            p4: f32::from_bits(CELL_P4_BITS),
            p5: 0.0,
            map_lo_x: 0.0,
            map_lo_y: 0.0,
            map_hi_x: None,
            map_hi_y: None,
            map_margin: f32::from_bits(CELL_MAP_MARGIN_BITS),
        }
    }
}

impl MotionChainCells {
    /// 地图域矩形（上界两侧都在场才成立；否则 `None`＝未供给完整）。
    pub fn map_domain(&self) -> Option<MapDomainRect> {
        Some(MapDomainRect {
            x_min: self.map_lo_x,
            y_min: self.map_lo_y,
            x_max: self.map_hi_x?,
            y_max: self.map_hi_y?,
        })
    }
}

/// 运动域面（可走性格+格映射+环回退+编队布点=显式供给；格面缺席=None
/// ——引擎侧无格管理器位形未证，产品如实零修正）。
#[derive(Clone)]
pub struct MotionDomainFace {
    /// 可走性格面（`pathing::WalkabilityGrid`；w3e/wpm 派生=调用方装载）。
    pub grid: std::sync::Arc<WalkabilityGrid>,
    /// 格映射原点 X0/Y0（`[mgr+0xc8]/[mgr+0xc4]` 运行期读；E-0250 事实D）。
    pub origin: [f32; 2],
    /// 引擎宽/高（w−1/h−1 存储口径；E-0212）。
    pub engine_dims: (u32, u32),
    /// 查询掩码（`pathable_type_mask(kind)`；E-0250 事实E）。
    pub query_mask: u32,
    /// 目标形界两域（直查门 `target ≤ 界`；显式供给）。
    pub target_bounds_max: [f32; 2],
    /// 环扫体选择（0..3）。
    pub body_mode: u32,
    /// 速度形（阈链输入）。
    pub speed_form: f32,
    /// 阈链 `[DAT_6fb593f0, DAT_6fbb81d8, DAT_6fb59418]`（BSS N8 显式供给）。
    pub thresholds: [f32; 3],
    /// 环顶预算。
    pub budget: u32,
    /// 输出形（0=贴墙偏移对/≠0=环上格点）。
    pub output_form: u32,
    /// 贴墙偏移常量对（DAT_6fb593ec N8）。
    pub wall_offset_pair: [f32; 2],
    /// 编队旗（FUN_6f668680 值=宿主域供给）。
    pub formation_flag: u32,
    /// 组长缺省矩形/owner（this+0x44/+0x34 回退域）。
    pub leader_rect_default: u32,
    pub leader_owner: u32,
}

impl std::fmt::Debug for MotionDomainFace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MotionDomainFace")
            .field("origin", &self.origin)
            .field("engine_dims", &self.engine_dims)
            .field("query_mask", &self.query_mask)
            .finish()
    }
}

/// 格面布点 Oracle（自由点搜索核 FUN_6f10ef30 内部=Oracle 边界禁伪造——
/// 产品供给=中心格可走性判定；非引擎内部断言）。
struct GridPlacementOracle<'g> {
    grid: &'g WalkabilityGrid,
    origin: [f32; 2],
    dims: (u32, u32),
    query_mask: u32,
}

impl PlacementOracle for GridPlacementOracle<'_> {
    fn placement_exists(&mut self, q: &PlacementQuery) -> bool {
        world_to_grid(
            q.center[0],
            q.center[1],
            self.origin[0],
            self.origin[1],
            self.dims.0,
            self.dims.1,
        )
        .and_then(|(c, r)| self.grid.query_point(c, r, self.query_mask))
        .map(|o| !matches!(o, super::pathing::WalkabilityOutcome::Blocked))
        .unwrap_or(false)
    }
}

/// 地图域钳制（FUN_6f02f150；asm 权威＝`e0250g-agile-asm.txt`
/// 0x6f02f150..0x6f02f1d6——增补五 C11）。
///
/// 每轴：`hi=soft_sub(上界, 余量)`；`v=(下界>v)?下界:(v>hi?hi:v)`（COMISS
/// 正向式，NaN 原样）。余量静态初值＝32.0（增补四事实U）⇒ 钳制域
/// `[下界, 上界−32]`；上界未供给（`None`）＝只钳下界。算式＝
/// [`super::motion_mapdomain::clamp_axis`]。
pub fn map_domain_clamp(target: [f32; 2], cells: &MotionChainCells) -> [f32; 2] {
    [
        clamp_axis(target[0], cells.map_lo_x, cells.map_hi_x, cells.map_margin),
        clamp_axis(target[1], cells.map_lo_y, cells.map_hi_y, cells.map_margin),
    ]
}

// ===== journal 行 =====

/// 弹道／驱动体运动步进链 journal 行（审计带；单调追加）。
#[derive(Debug, Clone, PartialEq)]
pub enum MotionChainRow {
    /// 接单（来源=点/立即；结局+订单 id）。
    Intake {
        unit: u32,
        point_intake: bool,
        order_id: u32,
        outcome: OrderIntake,
    },
    /// 目标修正（FUN_6f11b410→FUN_6f0f6940 环回退；格面缺席=无行）。
    TargetCorrected {
        unit: u32,
        from: [f32; 2],
        to: [f32; 2],
        gave_up: bool,
    },
    /// 装载即时首施加（FUN_6f6b2c70→FUN_6f6b6700）。
    LoaderApplied {
        unit: u32,
        order_id: u32,
        snapped: bool,
    },
    /// 到期条目派发（FUN_6f037140 Fired 执行侧；world_t=点火世界帧）。
    DueFired {
        unit: u32,
        order_id: u32,
        world_t: f32,
    },
    /// vt+0x48 目标体的定时条目支：预步已跑（FUN_6f11f9d0——锚定＋速度清零；
    /// follow_up=惰建后续请求条目 serial，已挂=None）。
    DueTargetPrestep { unit: u32, follow_up: Option<u32> },
    /// vt+0x48 目标体第二支（非定时条目到期——本链即 `'e~jp'` 后续请求条目；
    /// 增补五 C16）：摘 comp+0x20 槽条目（置抑制位）＋以条目 +0x1c 为事件码
    /// 做一次监听者通知。`detached`＝摘下的条目 serial；`notify`＝发出的记录
    /// （监听者缺席=None）。监听者 vt+0x18 的后续未转录。
    DueSchedDetachNotify {
        unit: u32,
        /// 事件码（`[entry+0x1c]`）。
        code: u32,
        detached: Option<u32>,
        notify: Option<ListenerRecord>,
    },
    /// 重臂/预步旧条目抑制派发（|=0x10000；FUN_6f037140 SuppressedOld）。
    SuppressedOld { unit: u32 },
    /// 尾发射（FUN_6f039010(this,0xd019c,id)）。
    MotionEventEmitted { unit: u32, key: u32, order_id: u32 },
    /// 到达脱离（吸附+脱离双门的产品承载；vt+0xa8 体=G8 未档）。
    ArrivalDetached { unit: u32, position: [f32; 2] },
    /// 复位站（FUN_6f11da90，this=provider：再锚定+速度清零+provider +0xc0/+0xc4
    /// 清零+旗标；承载位形见 `reset_station` 档注）。
    ResetStation { unit: u32, base: [f32; 2] },
    /// 单位移除（E-0264 死亡处理器「停单」+订单队列清空面）。
    UnitRemoved { unit: u32 },
    /// 暂停门翻转（[queue+0x4c] bit0；写方链=E-0213 暂停主通路，产品=
    /// 调用方显式）。
    PauseGateSet { paused: bool },
    /// 泵步 journal（FUN_6f02eef0；透传）。
    Pump(PumpStep),
    /// 不可达放弃（CAgentCantPathEvent 发射面=沿留⑭ 负观察，不伪造事件）。
    CantPath { unit: u32, fallback: [f32; 2] },
    /// 零/负速保持（R-UM-1 沿留：零速调度与吸附关系未闭——不施加不位移，
    /// 门 1 零臂+吸附的合成面不得据零输出瞬移）。
    ZeroSpeedHeld { unit: u32, order_id: u32 },
}

// ===== 单单位状态 =====

/// 单单位运动状态（接单域+执行域；`speed`=unit+0x78 当前速度域，显式供给）。
#[derive(Debug, Clone, PartialEq)]
struct UnitMotionState {
    masks: UnitOrderMasks,
    death_flags_5c: u32,
    speed: f32,
    provider: MotionProvider,
    comp: MotionComp,
    order: CUnitOrderRecord,
    /// 复位站持有者旗（[+0x88]|=0x100000 承载位）。
    owner_flag: u32,
    /// 移除位（移除后 drive 零效；位置=最后值）。
    removed: bool,
}

// ===== 运行时 =====

/// 单位命令与运动运行时（持续执行链组装面；升级自 `unit_orders` 的
/// Pending 审计版——接单模型单一源保留 `super::unit_orders` 纯函数）。
///
/// 单位身份=调用方域（u32 键）。驱动面：`consume_*`（接单+装载首施加）→
/// 宿主每帧 `drive(dt)`（AsyncIdle 到期批处理门开时；FUN_6f02eef0）→
/// walker 弹出到期→延迟体（读订单点+地图域钳制）→再施加→尾发射。
/// 步进侧的适用范围见模块头「适用范围」（弹道／驱动体的运动步进）。
#[derive(Debug, Clone, Default)]
pub struct UnitCommandRuntime {
    units: BTreeMap<u32, UnitMotionState>,
    queue: MotionQueue,
    /// 世界帧时钟（每次 drive +=t；驱动侧单调；点火时刻按轮次折算）。
    world_t: f32,
    journal: Vec<MotionChainRow>,
    cells: MotionChainCells,
    /// 运动域面（None=格面缺席：零修正零编队——不伪造）。
    domain_face: Option<MotionDomainFace>,
}

impl UnitCommandRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    /// cell 组（缺省＝引擎静态初值 C1；显式覆盖=运行期域给值）。
    pub fn set_cells(&mut self, cells: MotionChainCells) {
        self.cells = cells;
    }

    /// cell 组只读。
    pub fn cells(&self) -> &MotionChainCells {
        &self.cells
    }

    /// 地图域矩形供给（增补五 C11／C13：`[Agile+0x6c..+0x78]`＝地形点表首／末
    /// 记录角坐标的 `T(n)`）——只写矩形四字段，其余 cell 不动。
    pub fn set_map_domain(&mut self, rect: MapDomainRect) {
        self.cells.map_lo_x = rect.x_min;
        self.cells.map_lo_y = rect.y_min;
        self.cells.map_hi_x = Some(rect.x_max);
        self.cells.map_hi_y = Some(rect.y_max);
    }

    /// 地图域矩形现值（上界两侧都在场才成立；`None`＝未供给完整）。
    pub fn map_domain(&self) -> Option<MapDomainRect> {
        self.cells.map_domain()
    }

    /// 放置位过地图域钳制（放置体 `[unit vt+0xd8]`=`FUN_6f635de0` 的第①步
    /// FUN_6f02f150——增补五事实 AB；邻位搜索②与碰撞调整③未取证，不落）。
    pub fn placement_clamp(&self, pos: [f32; 2]) -> [f32; 2] {
        map_domain_clamp(pos, &self.cells)
    }

    /// 运动域面供给（格面+格映射+环回退+编队布点 cell；None=缺席零修正）。
    pub fn set_domain_face(&mut self, face: Option<MotionDomainFace>) {
        self.domain_face = face;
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
            UnitMotionState {
                masks,
                death_flags_5c,
                speed,
                provider: MotionProvider::new(0.0, 0, [x, y], [0.0, 0.0]),
                comp: MotionComp::default(),
                order: CUnitOrderRecord::default(),
                owner_flag: 0,
                removed: false,
            },
        );
    }

    /// 改写单位速度（unit+0x78 当前速度域；显式供给）。
    pub fn set_unit_speed(&mut self, unit: u32, speed: f32) {
        if let Some(st) = self.units.get_mut(&unit) {
            st.speed = speed;
        }
    }

    /// journal 只读。
    pub fn journal(&self) -> &[MotionChainRow] {
        &self.journal
    }

    /// 内部队列只读（审计面）。
    pub fn queue(&self) -> &MotionQueue {
        &self.queue
    }

    /// 世界帧时钟只读。
    pub fn world_t(&self) -> f32 {
        self.world_t
    }

    /// 单位现行位（单一源：provider 对解；t=世界帧时刻）。
    ///
    /// JASS 查询/实体快照/呈现接口共此一面（禁旁路改坐标）。
    pub fn position_at(&self, unit: u32, t: f32) -> Option<[f32; 2]> {
        let st = self.units.get(&unit)?;
        let node = ClockNode {
            anchor: t,
            anchor_frame: 0,
            rate: 0.0,
        };
        let syn = st.provider.syn(&node, &self.cells.motion);
        Some(st.provider.resolve(syn))
    }

    /// 单位现行位（当前世界帧时钟）。
    pub fn position(&self, unit: u32) -> Option<[f32; 2]> {
        self.position_at(unit, self.world_t)
    }

    /// 单位速度向量（provider vel 域；呈现面）。
    pub fn velocity(&self, unit: u32) -> Option<[f32; 2]> {
        self.units.get(&unit).map(|s| s.provider.vel)
    }

    /// 订单记录只读（审计面）。
    pub fn order_of(&self, u: u32) -> Option<&CUnitOrderRecord> {
        self.units.get(&u).map(|s| &s.order)
    }

    /// comp+0x1c 定时条目（serial 身份；审计面）。
    pub fn timer_entry_of(&self, u: u32) -> Option<u32> {
        self.units.get(&u).and_then(|s| s.comp.timer_entry)
    }

    /// comp+0x20 后续请求条目（serial 身份；审计面）。
    pub fn sched_entry_of(&self, u: u32) -> Option<u32> {
        self.units.get(&u).and_then(|s| s.comp.sched_entry)
    }

    /// 链内单位行只读迭代（键升序；`(unit, speed, removed)`——装配期挂接的
    /// 对账与审计读面，见 [`super::motion_wire`]）。
    pub fn unit_rows(&self) -> impl Iterator<Item = (u32, f32, bool)> + '_ {
        self.units
            .iter()
            .map(|(&unit, st)| (unit, st.speed, st.removed))
    }

    /// 运动域面是否在场（装配审计读面）。
    pub fn domain_face_present(&self) -> bool {
        self.domain_face.is_some()
    }

    // ── 接单（消费带模型层：CGroup 广播语义） ────────────────────────

    /// 点单命令消费（FUN_6f2110e0 选组广播→FUN_6f216530→FUN_6f680620；
    /// 受理且为移动族→装载即时首施加 FUN_6f6b2c70→FUN_6f6b6700）。
    pub fn consume_point_command(
        &mut self,
        order_id: u32,
        x: f32,
        y: f32,
        units: &[u32],
    ) -> Vec<(u32, OrderIntake)> {
        if self.domain_face.is_some() && order_id == ORDER_MOVE && units.len() > 1 {
            // 域面多员：编队布点改写（FUN_6f8ad6e0 逐员）+环回退修正。
            return self.consume_point_command_domain(order_id, x, y, units);
        }
        // 单员：域面在场=环回退修正（FUN_6f11b410→FUN_6f0f6940）；缺席=恒等。
        let mut out = Vec::with_capacity(units.len());
        for &unit in units {
            let outcome = match self.units.get_mut(&unit) {
                Some(st) => push_point_order(&st.masks, &mut st.order, order_id, x, y),
                None => continue,
            };
            let (corrected, gave_up) = self.ring_correct([x, y]);
            out.push(self.intake_one(unit, order_id, [x, y], outcome, corrected, gave_up));
        }
        out
    }

    /// 域面多员路径：编队布点逐员改写（FUN_6f8ad6e0）→逐员环回退修正
    /// （FUN_6f0f6940）→接单+装载。席位/旗退支=该员不投单（如实）。
    fn consume_point_command_domain(
        &mut self,
        order_id: u32,
        x: f32,
        y: f32,
        units: &[u32],
    ) -> Vec<(u32, OrderIntake)> {
        let face = self.domain_face.clone().expect("域面在场");
        let leader = units[0];
        let leader_pos = self.position(leader).unwrap_or([x, y]);
        let ctx = GroupOrderContext {
            leader_rect_default: face.leader_rect_default,
            leader_owner: face.leader_owner,
            leader_position: leader_pos,
            manager_provider_position: leader_pos,
            selection_anchor: None,
            selection_focus: None,
            seat: None,
            current_order_target: None,
            point_default: self.cells.motion.zero_cell,
            formation_flag: face.formation_flag,
        };
        let mut oracle = GridPlacementOracle {
            grid: &face.grid,
            origin: face.origin,
            dims: face.engine_dims,
            query_mask: face.query_mask,
        };
        let mut out = Vec::with_capacity(units.len());
        for &unit in units {
            // 布点改写链（leader_arg==this 键=调用方约定：首员=组长）。
            let member = MemberOrderFields {
                unit: UnitRef::new(unit, self.position(unit).unwrap_or([0.0, 0.0]), 0, 0),
                flags_20: 0,
                current_order: self
                    .units
                    .get(&unit)
                    .map_or(ORDER_NONE, |s| s.order.current_id),
                gate_5c: 0,
                field_200: 0,
                field_194: 0,
                stored_point: [self.cells.motion.zero_cell; 2],
            };
            let target = match group_member_order(
                &member,
                order_id,
                Some(leader),
                Some(leader),
                x,
                y,
                &ctx,
                &mut oracle,
            ) {
                MemberOrderOutcome::Dispatched { target, .. } => Some(target),
                MemberOrderOutcome::SeatIssued { .. } => Some([x, y]),
                MemberOrderOutcome::NotIssued(_) => None,
            };
            let Some(target) = target else {
                // 旗退/当前单退支：该员不投单（引擎如实）。
                continue;
            };
            let outcome = match self.units.get_mut(&unit) {
                Some(st) => push_point_order(&st.masks, &mut st.order, order_id, x, y),
                None => continue,
            };
            let (corrected, gave_up) = self.ring_correct(target);
            let one = self.intake_one(unit, order_id, target, outcome, corrected, gave_up);
            out.push(one);
        }
        out
    }

    /// 环回退目标修正（FUN_6f11b410→FUN_6f0f6940 产品面；格面缺席=恒等）。
    fn ring_correct(&self, point: [f32; 2]) -> ([f32; 2], bool) {
        let Some(face) = &self.domain_face else {
            return (point, false);
        };
        let args = RingFallbackArgs {
            target: point,
            target_bounds_max: face.target_bounds_max,
            body_mode: face.body_mode,
            speed_form: face.speed_form,
            thresholds: face.thresholds,
            budget: face.budget,
            predicate: None,
            output_form: face.output_form,
            wall_offset_pair: face.wall_offset_pair,
        };
        let mut flag = 0u32;
        let mut probe = WalkabilityProbe::new(&face.grid, face.query_mask);
        let to_cell = |wx: f32, wy: f32| {
            world_to_grid(
                wx,
                wy,
                face.origin[0],
                face.origin[1],
                face.engine_dims.0,
                face.engine_dims.1,
            )
            .map(|(c, r)| (c as i64, r as i64))
        };
        match ring_fallback(&args, &mut flag, &mut probe, &to_cell) {
            RingFallbackResult::TargetDirect(p)
            | RingFallbackResult::RingPoint(p)
            | RingFallbackResult::WallOffset(p) => (p, false),
            // 放弃站（预算耗尽）：回调 0=装载中止（FUN_6f11b550 返 0 形）；
            // 目标不改动（不伪造回退点）。
            RingFallbackResult::GiveUp => (point, true),
            // 模式 0 未证臂：结构化不位移判定（同模块口径）。
            RingFallbackResult::UnprovenArm => (point, true),
        }
    }

    /// 点单命令消费（目标修正+装载；FUN_6f11b410 下单路径产品面）。
    ///
    /// `correct` = 环回退修正闭包（`order_validation::ring_fallback` 组装=
    /// 调用方；`(corrected, gave_up)`——gave_up=true=放弃站〔预算耗尽〕，
    /// 返回点=贴墙近似/环上格点两形）。受理且移动族→修正→装载首施加。
    pub fn consume_point_command_with_probe(
        &mut self,
        order_id: u32,
        x: f32,
        y: f32,
        units: &[u32],
        correct: &mut dyn FnMut(u32, [f32; 2]) -> ([f32; 2], bool),
    ) -> Vec<(u32, OrderIntake)> {
        let mut out = Vec::with_capacity(units.len());
        for &unit in units {
            let outcome = match self.units.get_mut(&unit) {
                Some(st) => push_point_order(&st.masks, &mut st.order, order_id, x, y),
                None => continue,
            };
            let (corrected, gave_up) = correct(unit, [x, y]);
            out.push(self.intake_one(unit, order_id, [x, y], outcome, corrected, gave_up));
        }
        out
    }

    /// 单员接单收尾（修正 journal+零速门+装载；gave_up=装载中止——
    /// FUN_6f11b550 返 0 形：回调败=下单带不装载，单位不动）。
    fn intake_one(
        &mut self,
        unit: u32,
        order_id: u32,
        original: [f32; 2],
        outcome: OrderIntake,
        corrected: [f32; 2],
        gave_up: bool,
    ) -> (u32, OrderIntake) {
        let speed_ok = self.units.get(&unit).is_some_and(|s| s.speed > 0.0);
        let not_removed = self.units.get(&unit).is_some_and(|s| !s.removed);
        if outcome == OrderIntake::Accepted && order_id == ORDER_MOVE && !speed_ok {
            // R-UM-1 沿留承载：零/负速不装载（零臂+吸附合成面未闭，不瞬移）。
            self.journal
                .push(MotionChainRow::ZeroSpeedHeld { unit, order_id });
        }
        let load = outcome == OrderIntake::Accepted
            && order_id == ORDER_MOVE
            && speed_ok
            && not_removed
            && !gave_up;
        if corrected != original {
            self.journal.push(MotionChainRow::TargetCorrected {
                unit,
                from: original,
                to: corrected,
                gave_up,
            });
        }
        if gave_up {
            self.journal.push(MotionChainRow::CantPath {
                unit,
                fallback: original,
            });
        }
        if load {
            let snapped = self.loader_apply(unit, order_id, corrected);
            self.journal.push(MotionChainRow::LoaderApplied {
                unit,
                order_id,
                snapped,
            });
        }
        self.journal.push(MotionChainRow::Intake {
            unit,
            point_intake: true,
            order_id,
            outcome: outcome.clone(),
        });
        (unit, outcome)
    }

    /// 立即单命令消费（FUN_6f2163f0→FUN_6f680540；stop 恒受理不入队→
    /// 复位站 6f11da90 停走——行为带触发链 G3 未档，机制体已转录承载）。
    pub fn consume_immediate_command(
        &mut self,
        order_id: u32,
        units: &[u32],
    ) -> Vec<(u32, OrderIntake)> {
        let mut out = Vec::with_capacity(units.len());
        for &unit in units {
            let outcome = match self.units.get_mut(&unit) {
                Some(st) => push_immediate_order(st.death_flags_5c, &mut st.order, order_id).0,
                None => continue,
            };
            if outcome == OrderIntake::Accepted
                && matches!(order_id, ORDER_STOP | super::unit_orders::ORDER_HOLD)
            {
                // stop（恒受理不入队）与 hold（立即集写记录）的停走触发同属
                // 行为带 6f651920（G3 未档）——机制体=复位站 6f11da90 同一
                // 承载（不位移）；hold 记录域保持（点残留=引擎写方未证，
                // 不代清）。
                self.reset_station(unit);
            }
            self.journal.push(MotionChainRow::Intake {
                unit,
                point_intake: false,
                order_id,
                outcome: outcome.clone(),
            });
            out.push((unit, outcome));
        }
        out
    }

    // ── 装载即时首施加（FUN_6f6b2c70→FUN_6f6b6700→FUN_6f773bf0→fba0） ──

    /// 装载首施加：订单点→地图域钳制（FUN_6f02f150）→apply_step。
    /// 返回=吸附臂触发（到达判据）。
    fn loader_apply(&mut self, unit: u32, order_id: u32, point: [f32; 2]) -> bool {
        let target = map_domain_clamp(point, &self.cells);
        let fire_t = self.world_t;
        self.apply_for_unit(unit, order_id, target, fire_t)
            .unwrap_or(false)
    }

    /// 对一单位执行一次施加（FUN_6f773bf0 执行侧+fba0 全序）。
    ///
    /// comp+0x1c／+0x20 两指针槽以条目 serial 身份持有（增补四事实W——
    /// 预步、重臂、摘链均按 serial 定位，Vec 弹出不再漂移）；provider 锚帧由
    /// 仿射写尾同步（C10）。返回=吸附臂触发。
    fn apply_for_unit(
        &mut self,
        unit: u32,
        order_id: u32,
        target: [f32; 2],
        fire_t: f32,
    ) -> Option<bool> {
        let cells = self.cells;
        let node = ClockNode {
            anchor: fire_t,
            anchor_frame: 0,
            rate: 0.0,
        };
        let UnitCommandRuntime { units, queue, .. } = self;
        let st = units.get_mut(&unit)?;
        if st.removed {
            return None;
        }
        let args = ApplyArgs {
            opx: st.comp.z_basis,
            speed: st.speed,
            target: [target[0], target[1], st.comp.z_target],
            p4: cells.p4,
            p5: cells.p5,
            comp_id: unit,
        };
        let ApplyOutcome { snapped, .. } = apply_step(
            &mut st.comp,
            &mut st.provider,
            queue,
            &node,
            &args,
            &cells.motion,
        );
        let _ = order_id;
        Some(snapped)
    }

    // ── 驱动（FUN_6f02eef0 到期批处理+FUN_6f036fb0 walker+延迟体） ──

    /// 一次驱动（AsyncIdle 到期批处理门开时调用；t=秒域帧增量）。
    ///
    /// 序：世界帧时钟 +=t→泵（FUN_6f02eef0：宿主门+快环量子切分+尾段；本
    /// 模型单队列——队选位 [comp+0x14] bit31 的 mgr+0xbc/mgr+0x110 分流=
    /// 单队列承载注记〔E-0284 G11 负观察定谳：OR×6+BTS×6 十二形全库
    /// 零命中=无独立置位站，单队列承载维持〕。增补四 C7：默认 comp 队列在
    /// 引擎里由 GameTick 门体驱动、不切量子——缺省 `quantum=299.0` 使快环
    /// 零轮，与该位形等价）→walker 弹出到期（FUN_6f036fb0）→派发门分类
    /// （FUN_6f037140）→vt+0x48 目标体→延迟体（FUN_6f6b2480：计数递减→
    /// 终局/再施加，见 `motion_exec::deferred_step`——读订单点→地图域钳制→
    /// 再施加→尾发射 FUN_6f039010(0xd019c,id)）→到达脱离判定（吸附+
    /// 脱离双门产品承载）。每轮点火时刻=该轮 walk 的 now（帧内精确）。
    pub fn drive(&mut self, host_gate_3c: u32, t: f32) {
        if host_gate_3c != 0 {
            self.journal.push(MotionChainRow::Pump(PumpStep::GateSkip));
            return;
        }
        // 暂停门（[queue+0x4c]&1）：世界帧时钟随暂停冻结——引擎位形=时钟
        // 停摆（E-0213 PAUSED→时钟泵跳过）⇒syn 外插冻结、walker 零动作。
        if self.queue.paused() {
            return;
        }
        let cells = self.cells.motion;
        let t_end = soft_add(self.world_t, t);
        self.world_t = t_end;
        let mut t_rem = t;
        // 退化守卫：quantum ≤ 零元（未供给 cell 的默认位形）不切量子——
        // 直接走尾段单步（引擎运行期值恒正；产品防默认位形死循环）。
        while cells.quantum > cells.zero_cell && t_rem > cells.quantum {
            let fired = self.queue.walk(cells.quantum, &cells);
            t_rem = soft_sub(t_rem, cells.quantum);
            self.journal
                .push(MotionChainRow::Pump(PumpStep::QuantumRound(vec![
                    fired.len()
                ])));
            let fire_t = soft_sub(t_end, t_rem);
            self.process_fired(fired, fire_t);
        }
        if !(t_rem < cells.zero_cell) {
            let fired = self.queue.walk(t_rem, &cells);
            self.journal
                .push(MotionChainRow::Pump(PumpStep::TailRemainder(vec![
                    fired.len()
                ])));
            let fire_t = t_end;
            self.process_fired(fired, fire_t);
        } else {
            self.journal
                .push(MotionChainRow::Pump(PumpStep::TailBelowZero));
        }
    }

    /// 弹出条目处理（派发门 FUN_6f037140＋vt+0x48 目标体＋延迟体
    /// FUN_6f6b2480 再施加承载＋尾发射）。
    fn process_fired(&mut self, fired: Vec<QueueEntry>, fire_t: f32) {
        let cells = self.cells;
        let node = ClockNode {
            anchor: fire_t,
            anchor_frame: 0,
            rate: 0.0,
        };
        for e in fired {
            match dispatch_outcome(&e) {
                DispatchOutcome::SuppressedOld => {
                    self.journal
                        .push(MotionChainRow::SuppressedOld { unit: e.comp });
                }
                DispatchOutcome::Fired | DispatchOutcome::FiredReinsert => {
                    let unit = e.comp;
                    // bit0 置（周期位）∧bit16 清→派发后重插臂 FUN_6f0364c0
                    // （增补四已转录）；运动定时条目 bit0 恒 0，本链不可达。
                    let reinsert = matches!(dispatch_outcome(&e), DispatchOutcome::FiredReinsert);
                    let UnitCommandRuntime {
                        units,
                        queue,
                        journal,
                        ..
                    } = self;
                    let Some(st) = units.get_mut(&unit) else {
                        continue;
                    };
                    // vt+0x48 目标体（FUN_6f120440；增补四 C6＋增补五 C16）。
                    // 本链条目只有定时条目（argc=0）与 'e~jp' 后续请求条目
                    // （argc=fourCC）：后者走第二支——摘 comp+0x20 槽＋通知。
                    let outcome = vt48_dispatch(
                        &e,
                        unit,
                        &mut st.comp,
                        Some(&mut st.provider),
                        queue,
                        &node,
                        &cells.motion,
                    );
                    match outcome {
                        Vt48Outcome::Prestep(pre) => {
                            journal.push(MotionChainRow::DueTargetPrestep {
                                unit,
                                follow_up: pre.follow_up_created,
                            });
                        }
                        Vt48Outcome::DetachNotify { detached, notify } => {
                            journal.push(MotionChainRow::DueSchedDetachNotify {
                                unit,
                                code: e.argc,
                                detached,
                                notify,
                            });
                            // 非定时条目：到此为止（不重臂、不再施加、不发射）。
                            continue;
                        }
                    }
                    if reinsert {
                        let mut again = e;
                        self.queue.reinsert_364c0(&mut again);
                        continue;
                    }
                    // —— 延迟体再施加的产品承载（CMissileBounce +0xBC，节拍
                    // 未证；见模块头注）——
                    let order = st.order.clone();
                    let removed = st.removed;
                    self.journal.push(MotionChainRow::DueFired {
                        unit,
                        order_id: order.current_id,
                        world_t: fire_t,
                    });
                    if removed {
                        continue;
                    }
                    if order.current_id == ORDER_NONE {
                        // 记录空：目标解析 miss→vt+0xa8 终局（E-0284 G8
                        // 定谳：FUN_6f6b36a0 形 miss 支）；this vt+0xa0
                        // 自带点回退仅存于目标点选取段（iVar4==0 支），
                        // 记录消解后不再施加。
                        self.detach(unit);
                        continue;
                    }
                    let Some(point) = order.point else {
                        // 无点订单（hold/驻守族）：停走承载=复位站
                        // 6f11da90（E-0261；stop 同门），不位移。（原
                        // 「行为带 6f651920」引用经 E-0284 增补二 G3 判读
                        // 勘正退役：6f651920=AUPlacement 放置批量体。）
                        self.reset_station(unit);
                        continue;
                    };
                    if !self.units.get(&unit).is_some_and(|s| s.speed > 0.0) {
                        // R-UM-1 沿留承载：零/负速不施加不位移；脱离防 1e-4
                        // 空转（速度恢复后经新订单重启）。
                        self.journal.push(MotionChainRow::ZeroSpeedHeld {
                            unit,
                            order_id: order.current_id,
                        });
                        self.detach(unit);
                        continue;
                    }
                    let target = map_domain_clamp(point, &self.cells);
                    let snapped = self.apply_for_unit(unit, order.current_id, target, fire_t);
                    // 尾发射（FUN_6f039010(this,0xd019c,id)）。
                    self.journal.push(MotionChainRow::MotionEventEmitted {
                        unit,
                        key: KEY_MOTION_EVENT,
                        order_id: order.current_id,
                    });
                    if snapped == Some(true) {
                        // 到达：吸附（位置=目标、vel=0）+脱离双门产品承载；
                        // 记录消解（行为带 G3 未档——张力如实登记）。
                        let pos = self.position_at(unit, fire_t).unwrap_or(target);
                        self.detach(unit);
                        self.journal.push(MotionChainRow::ArrivalDetached {
                            unit,
                            position: pos,
                        });
                        if let Some(st) = self.units.get_mut(&unit) {
                            st.order.current_id = ORDER_NONE;
                            st.order.point = None;
                        }
                    }
                }
            }
        }
    }

    /// 脱离（到达/消解：该单位的**定时条目**撤队＋comp+0x1c 清）。后续请求
    /// 条目（comp+0x20，键 'e~jp'）不撤——引擎里无到达即取消它的证据，留到
    /// 到期走 vt+0x48 第二支（摘 comp+0x20 槽＋监听者通知，增补五 C16；journal
    /// 行 `DueSchedDetachNotify`）；本槽 `sched_entry` 脱离时不清（仅
    /// FUN_6f11e040 摘）。
    fn detach(&mut self, unit: u32) {
        self.queue
            .entries
            .retain(|e| !(e.comp == unit && e.slot == EntrySlot::Timer));
        self.queue.next_due = self
            .queue
            .entries
            .first()
            .map(|e| e.due)
            .unwrap_or(f32::MAX);
        if let Some(st) = self.units.get_mut(&unit) {
            st.comp.timer_entry = None;
        }
    }

    // ── 复位站/移除/暂停（FUN_6f11da90/E-0264 停单/queue+0x4c bit0） ──

    /// 复位站（FUN_6f11da90；**this=provider**——增补五事实 AE.3：四调用站 this
    /// 均＝provider，勘正候选 14 成立；落码契约 C17）：`bf30(prov,{零元−vel},1)`
    /// 再锚定＋速度清零→`[prov+0xc4]`／`[prov+0xc0]`←零元→按实参的后续支。
    ///
    /// **承载位形（行为不改）**：`+0xc0/+0xc4` 是 **provider 字段**，不是 comp
    /// 快照槽（R35 的读法——asm `mov [ebx+0xc4]` 的 ebx 是 this=provider）；产品
    /// 现把这次清零落在 `comp.snap_slots`、持有者旗记在 `owner_flag`，本刀只改
    /// 注记——改承载＝行为面变更，另立。待发条目撤队=停走的产品承载（引擎触发
    /// 链=行为带 G3 未档）。
    pub fn reset_station(&mut self, unit: u32) {
        let world_t = self.world_t;
        let cells = self.cells.motion;
        let node = ClockNode {
            anchor: world_t,
            anchor_frame: 0,
            rate: 0.0,
        };
        let Some(st) = self.units.get_mut(&unit) else {
            return;
        };
        if st.removed {
            return;
        }
        let base = st.provider.affine_write([0.0, 0.0], &node, &cells, false);
        let d = [
            soft_sub(cells.zero_cell, st.provider.vel[0]),
            soft_sub(cells.zero_cell, st.provider.vel[1]),
        ];
        st.provider.vel = [
            soft_add(st.provider.vel[0], d[0]),
            soft_add(st.provider.vel[1], d[1]),
        ];
        st.provider.anchor = world_t;
        // 承载位形未改（见函数档注）：引擎写的是 provider +0xc0/+0xc4。
        st.comp.snap_slots = [cells.zero_cell; 2];
        st.owner_flag |= RESET_OWNER_FLAG;
        self.journal
            .push(MotionChainRow::ResetStation { unit, base });
        // 待发条目撤队（停走产品承载）；comp+0x1c 清（+0x20 后续请求槽沿引擎
        // 语义不清——仅 FUN_6f11e040 摘）。
        self.queue.entries.retain(|e| e.comp != unit);
        self.queue.next_due = self
            .queue
            .entries
            .first()
            .map(|e| e.due)
            .unwrap_or(f32::MAX);
        st.comp.timer_entry = None;
    }

    /// 单位移除（死亡/销毁：E-0264 死亡处理器「停单」+订单队列清空面）。
    ///
    /// 序=复位站（速度清零+再锚定）→removed 位置（后续 drive 零效、位置
    /// =最后值、接单面照常记录域但零执行）。
    pub fn remove_unit(&mut self, unit: u32) {
        self.reset_station(unit);
        if let Some(st) = self.units.get_mut(&unit) {
            st.removed = true;
            st.order = CUnitOrderRecord::default();
        }
        self.journal.push(MotionChainRow::UnitRemoved { unit });
    }

    /// 暂停门（[queue+0x4c] bit0；walker 暂停门=零动作）。写方链=E-0213
    /// 暂停主通路（PLAYING→PAUSING→turn 边界→PAUSED）——产品=调用方
    /// 显式翻转。
    pub fn set_paused(&mut self, paused: bool) {
        if paused {
            self.queue.flags_4c |= 1;
        } else {
            self.queue.flags_4c &= !1;
        }
        self.journal.push(MotionChainRow::PauseGateSet { paused });
    }
}

// ===== 消费带观察者（FUN_6f30ada0 成员→vt 槽4→FUN_6f216530 消费带） =====

/// 一条待消费的单位点单命令（泵 fire 0x11 的消费带读法投影）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BandPointCommand {
    /// cmd+0x1c 订单 id（`FUN_6f216530` 读法）。
    pub order_id: u32,
    /// cmd+0x20/+0x24 目标点（按 f32 位读）。
    pub point: [f32; 2],
    /// 发送者字节（cmd+0x15；选择域槽位=调用方解析）。
    pub sender: u8,
}

/// 单位命令消费带收集器（泵观察者成员位产品面；观察者对结构已定谳
/// 〔E-0284 增补二 G6 销案：FUN_6f30ada0 asm=+4/+0x10 内嵌 CObserver
/// 子对象各调 vt+0x10，与 E-0231 增补af vftable 0x6f95651c 互证；handler
/// 装配方=E-0229 事实L FUN_6f3119c0 CallbackObserver 注册体+0x6f30ed20
/// 键族注册站〕——产品=观察者对两成员之一订阅，收集后帧内排空广播）。
#[derive(Debug, Default)]
pub struct UnitOrderBandPending {
    /// 待消费点单（0x11；按 fire 序）。
    pub point_commands: Vec<BandPointCommand>,
    /// 0x10 UnitOrderBasic 收集计数（wire 形 [word,dword×3] 在库
    /// E-0210 刀18；发侧四域语义未逐句=e0210 未决⑥′域〔G12 销案归
    /// netcmd 域〕——不消费，仅审计）。
    pub basic_seen: u32,
}

impl crate::netcmd::NetCommandObserver for UnitOrderBandPending {
    /// handled 位恒 false（消费带不拦截泵面；FUN_6f30ada0 返回 `B||A` 的
    /// 本成员贡献=不占用）。
    fn on_net_command(&mut self, cmd: &crate::netcmd::CommandDispatch) -> bool {
        match cmd.subcode {
            0x11 => {
                // 消费带读法（E-0250 事实I）：订单 id=values[1]、目标点=
                // values[2]/values[3] 按 f32 位读。
                let dword = |i: usize| -> u32 {
                    match cmd.values.get(i) {
                        Some(crate::netcmd::WireValue::Dword(v)) => *v,
                        _ => 0,
                    }
                };
                self.point_commands.push(BandPointCommand {
                    order_id: dword(1),
                    point: [f32::from_bits(dword(2)), f32::from_bits(dword(3))],
                    sender: cmd.sender,
                });
            }
            0x10 => self.basic_seen += 1,
            _ => {}
        }
        false
    }
}

#[cfg(test)]
mod tests {
    // 适用范围（增补五事实 AD）：下列链级用例验证的是「弹道／驱动体运动步进
    // 核在单位输入上自洽」，不是引擎单位行走的还原口径。
    use super::super::unit_orders::UnitOrderMasks;
    use super::*;

    fn cells(p4: f32, quantum: f32) -> MotionChainCells {
        MotionChainCells {
            motion: MotionCells {
                zero_cell: 0.0,
                // 门 2 乘子=Δt² 候选（DAT_6fbc6a48 运行期值）：0.25 即
                // reach=speed·0.5s；本组测试目标与逐段剩余均 >reach=主臂全程。
                step_gate: 0.25,
                tail_window: 1.0,
                cap_subtrahend: 0.0,
                quantum,
            },
            p4,
            p5: 1.0,
            // 地图域：下界 −1e9、上界未供给、余量 0 ⇒ 钳制恒等。
            map_lo_x: -1.0e9,
            map_lo_y: -1.0e9,
            map_hi_x: None,
            map_hi_y: None,
            map_margin: 0.0,
        }
    }

    fn approx(a: f32, b: f32, eps: f32) -> bool {
        (a - b).abs() < eps
    }

    #[test]
    fn map_domain_clamp_two_sided() {
        // FUN_6f02f150（增补五 C11）：每轴 v∈[下界, 上界−余量]；界内原值。
        let mut c = cells(1.0, 0.05);
        c.map_lo_x = -100.0;
        c.map_lo_y = -200.0;
        c.map_hi_x = Some(1000.0);
        c.map_hi_y = Some(2000.0);
        assert_eq!(map_domain_clamp([-150.0, 0.0], &c), [-100.0, 0.0]);
        assert_eq!(map_domain_clamp([0.0, -250.0], &c), [0.0, -200.0]);
        // 余量位形：上界减余量、界内原值（R35「界内两轴各减余量」读法作废）。
        c.map_margin = 1.0;
        assert_eq!(map_domain_clamp([50.0, -250.0], &c), [50.0, -200.0]);
        assert_eq!(map_domain_clamp([1000.0, 2000.0], &c), [999.0, 1999.0]);
        // 上界未供给：该轴只钳下界。
        c.map_hi_x = None;
        assert_eq!(map_domain_clamp([1000.0, 2000.0], &c), [1000.0, 1999.0]);
    }

    #[test]
    fn straight_line_frame_positions_and_arrival() {
        // V-M1：dist=500/speed=100→OUT_C=5s；p4=1s；dt=0.05。
        //
        // 再施加节拍（增补五 C16 后＝逐帧；asm 推导——fba0 头的预步惰建
        // 'e~jp'〔due=last+1e-4〕，同一调用尾的重臂被 `[queue+0x48]−夹取减数`
        // 钳到 1e-4 ⇒ 下一帧 'e~jp'〔第二支：摘 +0x20 槽〕与定时条目〔预步〕
        // 先后到期，周而复始）。零臂 reach=speed·√step_gate=50：进入 reach 的
        // 首帧吸附到目标。（R35「p4 整秒检查、t=5.00 到达」是 +0x20 槽永不摘
        // 的旧承载——勘正候选 18。）前提仍是产品的再施加承载（引擎再施加来路
        // ＝弹道更新体，节拍未证）。
        let mut rt = UnitCommandRuntime::new();
        rt.set_cells(cells(1.0, 0.05));
        rt.attach_unit(1, UnitOrderMasks::open(1, 1), 0, 100.0, 0.0, 0.0);
        rt.consume_point_command(ORDER_MOVE, 300.0, 400.0, &[1]);
        // 装载即首施加：位置=0（vel 装位≈(60,80)，软浮点截断容差）。
        assert_eq!(rt.position(1), Some([0.0, 0.0]));
        let v0 = rt.velocity(1).unwrap();
        assert!(
            approx(v0[0], 60.0, 1e-2) && approx(v0[1], 80.0, 1e-2),
            "vel={v0:?}"
        );
        let dt = 0.05f32;
        let mut arrival_t = None;
        for i in 1..=120 {
            rt.drive(0, dt);
            let t = i as f32 * dt;
            let p = rt.position(1).unwrap();
            let landed = approx(p[0], 300.0, 1e-3) && approx(p[1], 400.0, 1e-3);
            if landed && rt.velocity(1) == Some([0.0, 0.0]) {
                arrival_t = Some(t);
                break;
            }
            // 在途：位置=起点+方向·速度·t（容差 2.0）。
            let expect = [100.0 * t * 0.6, 100.0 * t * 0.8];
            assert!(
                approx(p[0], expect[0], 2.0) && approx(p[1], expect[1], 2.0),
                "t={t} p={p:?} expect={expect:?}"
            );
        }
        // 到达帧＝剩余距离落入 reach 的首帧：t∈[5−reach/speed, 5]=[4.5, 5.0]。
        let arrival_t = arrival_t.expect("未到达");
        assert!(
            arrival_t >= 4.5 - dt / 2.0 && arrival_t <= 5.0 + dt / 2.0,
            "到达帧 t={arrival_t}"
        );
        // 吸附把逐帧再锚定的软浮点累积漂移收敛到精确目标。
        let arrived = rt.position(1).unwrap();
        assert_eq!(arrived, [300.0, 400.0], "吸附落点={arrived:?}");
        rt.drive(0, dt);
        assert_eq!(rt.velocity(1), Some([0.0, 0.0]));
        assert!(rt
            .journal()
            .iter()
            .any(|r| matches!(r, MotionChainRow::ArrivalDetached { .. })));
        // 到达后 drive 零位移。
        for _ in 0..10 {
            rt.drive(0, dt);
        }
        assert_eq!(rt.position(1), Some(arrived), "到达后位置冻结");
        // 0xd019c 事件序：装载无发射体（引擎=装载族直调 6f6b6700→773bf0
        // 尾发射——同发）；到期施加每发一发。
        let emits = rt
            .journal()
            .iter()
            .filter(|r| matches!(r, MotionChainRow::MotionEventEmitted { .. }))
            .count();
        assert!(emits >= 2, "事件数={emits}");
    }

    #[test]
    fn stop_halts_via_reset_station() {
        // V-M5：中途 0xd0005→恒受理+复位站→位置冻结。
        let mut rt = UnitCommandRuntime::new();
        rt.set_cells(cells(1.0, 0.05));
        rt.attach_unit(1, UnitOrderMasks::open(1, 1), 0, 100.0, 0.0, 0.0);
        rt.consume_point_command(ORDER_MOVE, 1000.0, 0.0, &[1]);
        for _ in 0..10 {
            rt.drive(0, 0.05);
        }
        let before = rt.position(1).unwrap();
        assert!(before[0] > 0.0);
        let out = rt.consume_immediate_command(ORDER_STOP, &[1]);
        assert_eq!(out, vec![(1, OrderIntake::Accepted)]);
        assert_eq!(rt.velocity(1), Some([0.0, 0.0]), "复位站清零");
        for _ in 0..10 {
            rt.drive(0, 0.05);
        }
        assert_eq!(rt.position(1), Some(before), "停止后冻结");
        assert!(rt
            .journal()
            .iter()
            .any(|r| matches!(r, MotionChainRow::ResetStation { .. })));
    }

    #[test]
    fn pause_gate_and_resume() {
        // V-M6：queue+0x4c bit0→零点火零位移；清位恢复。
        let mut rt = UnitCommandRuntime::new();
        rt.set_cells(cells(1.0, 0.05));
        rt.attach_unit(1, UnitOrderMasks::open(1, 1), 0, 100.0, 0.0, 0.0);
        rt.consume_point_command(ORDER_MOVE, 1000.0, 0.0, &[1]);
        rt.set_paused(true);
        let p0 = rt.position(1).unwrap();
        for _ in 0..20 {
            rt.drive(0, 0.05);
        }
        assert_eq!(rt.position(1), Some(p0), "暂停=冻结");
        rt.set_paused(false);
        for _ in 0..10 {
            rt.drive(0, 0.05);
        }
        assert!(rt.position(1).unwrap()[0] > p0[0] + 10.0, "恢复后前进");
    }

    #[test]
    fn reorder_suppresses_old_entry() {
        // V-M4：中途新点单→旧条目 |=0x10000 抑制→转向新目标。
        let mut rt = UnitCommandRuntime::new();
        rt.set_cells(cells(1.0, 0.05));
        rt.attach_unit(1, UnitOrderMasks::open(1, 1), 0, 100.0, 0.0, 0.0);
        rt.consume_point_command(ORDER_MOVE, 1000.0, 0.0, &[1]);
        for _ in 0..6 {
            rt.drive(0, 0.05);
        }
        // 重下令（反向）。
        rt.consume_point_command(ORDER_MOVE, -1000.0, 0.0, &[1]);
        let v = rt.velocity(1).unwrap();
        assert!(v[0] < 0.0, "转向：vx={v:?}");
        for _ in 0..20 {
            rt.drive(0, 0.05);
        }
        // 旧条目抑制行存在。
        assert!(rt
            .journal()
            .iter()
            .any(|r| matches!(r, MotionChainRow::SuppressedOld { .. })));
        let p = rt.position(1).unwrap();
        assert!(p[0] < 0.0, "回撤：p={p:?}");
    }

    #[test]
    fn removal_stops_and_freezes() {
        // V-M7：复位+条目移除+drive 零效。
        let mut rt = UnitCommandRuntime::new();
        rt.set_cells(cells(1.0, 0.05));
        rt.attach_unit(1, UnitOrderMasks::open(1, 1), 0, 100.0, 0.0, 0.0);
        rt.consume_point_command(ORDER_MOVE, 1000.0, 0.0, &[1]);
        for _ in 0..6 {
            rt.drive(0, 0.05);
        }
        let before = rt.position(1).unwrap();
        rt.remove_unit(1);
        for _ in 0..20 {
            rt.drive(0, 0.05);
        }
        assert_eq!(rt.position(1), Some(before), "移除后冻结");
        assert_eq!(rt.velocity(1), Some([0.0, 0.0]));
        // 移除后新单：接单面照常（记录域），执行零效。
        let out = rt.consume_point_command(ORDER_MOVE, 500.0, 0.0, &[1]);
        assert_eq!(out, vec![(1, OrderIntake::Accepted)]);
        for _ in 0..10 {
            rt.drive(0, 0.05);
        }
        assert_eq!(rt.position(1), Some(before), "移除单位不再移动");
    }

    #[test]
    fn target_correction_and_cantpath_rows() {
        // V-M2/V-M3：修正闭包显式供给（环回退产品面）。
        let mut rt = UnitCommandRuntime::new();
        rt.set_cells(cells(1.0, 0.05));
        rt.attach_unit(1, UnitOrderMasks::open(1, 1), 0, 100.0, 0.0, 0.0);
        // 障碍：目标被改写到 (50,0)。
        rt.consume_point_command_with_probe(ORDER_MOVE, 300.0, 0.0, &[1], &mut |_, p| {
            if p == [300.0, 0.0] {
                ([60.0, 0.0], false)
            } else {
                (p, false)
            }
        });
        let v = rt.velocity(1).unwrap();
        assert!(
            approx(v[0], 100.0, 1e-2) && approx(v[1], 0.0, 1e-2),
            "朝修正点 v={v:?}"
        );
        assert!(rt
            .journal()
            .iter()
            .any(|r| matches!(r, MotionChainRow::TargetCorrected { .. })));
        // 不可达：放弃站→CantPath 行+回退点施加。
        rt.attach_unit(2, UnitOrderMasks::open(1, 1), 0, 100.0, 0.0, 0.0);
        rt.consume_point_command_with_probe(ORDER_MOVE, 999.0, 0.0, &[2], &mut |_, p| (p, true));
        assert!(rt
            .journal()
            .iter()
            .any(|r| matches!(r, MotionChainRow::CantPath { .. })));
    }

    #[test]
    fn two_units_share_queue_without_cross_talk() {
        // 多单位共队：条目互不串扰（索引复原+按 comp 脱离）。逐帧再施加节拍
        // （见 V-M1 注）下各员在剩余距离落入各自 reach 的首帧到达：员 1
        // reach=100·0.5=50（t≈0.5s 到站）、员 2 reach=50·0.5=25（t≈1.3s 到站）
        // ——t=1.0s 时员 1 已到、员 2 仍在途。
        let mut rt = UnitCommandRuntime::new();
        rt.set_cells(cells(1.0, 0.05));
        rt.attach_unit(1, UnitOrderMasks::open(1, 1), 0, 100.0, 0.0, 0.0);
        rt.attach_unit(2, UnitOrderMasks::open(1, 1), 0, 50.0, 10.0, 0.0);
        rt.consume_point_command(ORDER_MOVE, 100.0, 0.0, &[1]);
        rt.consume_point_command(ORDER_MOVE, 100.0, 0.0, &[2]);
        for _ in 0..20 {
            rt.drive(0, 0.05);
        }
        let p1 = rt.position(1).unwrap();
        let p2 = rt.position(2).unwrap();
        // 单位 1 速度 100 先到 (100,0)；单位 2 速度 50 在途中（t=1.0：10+50）。
        assert!(
            approx(p1[0], 100.0, 1.0) && approx(p1[1], 0.0, 1.0),
            "p1={p1:?}"
        );
        assert!(approx(p2[0], 10.0 + 50.0 * 1.0, 2.0), "p2={p2:?}");
        // 单位 2 继续到站。
        for _ in 0..20 {
            rt.drive(0, 0.05);
        }
        let p2 = rt.position(2).unwrap();
        assert!(approx(p2[0], 100.0, 1.0), "p2 到站={p2:?}");
    }
}
