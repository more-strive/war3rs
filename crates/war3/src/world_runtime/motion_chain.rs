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
//! 0x11 点单流在正式本地开跑后交给行走链（[`super::motion_wire`] 模块头边界 5）。
//!
//! # 链路
//!
//! 把既有部件接成持续执行链：接单（[`super::unit_orders`] 纯函数——订单
//! 记录／推入三型是单位侧已证面）→**装载即时首施加**（FUN_6f6b2c70：下单
//! 装载即直调 FUN_6f6b6700——asm 直读定谳，无独立首臂 t 选择）→
//! [`super::motion_exec::apply_step`]（预步/步进/夹取/吸附/重臂/速度装位）→
//! provider 双域位置（`base+vel·syn`）→到期批处理门驱动（FUN_6f02eef0 泵+
//! FUN_6f036f10 walker〔comp 队列=族3——WS12 复钉/WS15 勘正，旧读法
//! 6f036fb0=族2 walker〕，宿主=本链 `drive`）→**到期派发**（FUN_6f037140 三态
//! 门→vt+0x48 目标体 [`super::motion_dispatch::vt48_dispatch`]：定时条目到期
//! ＝预步〔锚定＋速度清零＋惰建后续请求〕，自身不重新施加；非定时条目＝摘
//! comp+0x20 槽＋监听者通知，增补五 C16）→延迟体再施加承载（CMissileBounce
//! +0xBC `FUN_6f6b2480` 族：读订单点→地图域钳制→再施加）→尾发射
//! FUN_6f039010(this,0xd019c,id)。
//!
//! 弹道／驱动体的参数化位置由 [`UnitCommandRuntime::position_at`] 读取。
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

// ── 子模块注记：journal 行，以及接单、施加/驱动两段方法族各自成文件 ──
mod drive;
mod intake;
mod journal;

pub use journal::MotionChainRow;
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
    attack_targets: BTreeMap<u32, AttackPursuit>,
    queue: MotionQueue,
    /// 世界帧时钟（每次 drive +=t；驱动侧单调；点火时刻按轮次折算）。
    world_t: f32,
    journal: Vec<MotionChainRow>,
    cells: MotionChainCells,
    /// 运动域面（None=格面缺席：零修正零编队——不伪造）。
    domain_face: Option<MotionDomainFace>,
}

#[derive(Debug, Clone, Copy)]
struct AttackPursuit {
    widget: i32,
    range: f32,
    aim: Option<[f32; 2]>,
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

    /// The current movement intake can load a move for this attached unit.
    pub fn can_move(&self, unit: u32) -> bool {
        self.units.get(&unit).is_some_and(|s| s.speed > 0.0 && !s.removed)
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

/// Commands consumed by the movement runtime, in dispatch order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BandUnitCommand {
    Point(BandPointCommand),
    StopOrHold(u32),
}

/// 单位命令消费带收集器（泵观察者成员位产品面；观察者对结构已定谳
/// 〔E-0284 增补二 G6 销案：FUN_6f30ada0 asm=+4/+0x10 内嵌 CObserver
/// 子对象各调 vt+0x10，与 E-0231 增补af vftable 0x6f95651c 互证；handler
/// 装配方=E-0229 事实L FUN_6f3119c0 CallbackObserver 注册体+0x6f30ed20
/// 键族注册站〕——产品=观察者对两成员之一订阅，收集后帧内排空广播）。
#[derive(Debug, Default)]
pub struct UnitOrderBandPending {
    /// 待消费点单和停止/保持原位命令（0x11/0x10；按 fire 序）。
    pub commands: Vec<BandUnitCommand>,
    /// 0x10 UnitOrderBasic 收集计数（含不消费的订单）。
    pub basic_seen: u32,
}

impl crate::netcmd::NetCommandObserver for UnitOrderBandPending {
    /// handled 位恒 false（消费带不拦截泵面；FUN_6f30ada0 返回 `B||A` 的
    /// 本成员贡献=不占用）。
    fn on_net_command(&mut self, cmd: &crate::netcmd::CommandDispatch) -> bool {
        let dword = |i: usize| -> u32 {
            match cmd.values.get(i) {
                Some(crate::netcmd::WireValue::Dword(v)) => *v,
                _ => 0,
            }
        };
        match cmd.subcode {
            0x11 => {
                // 消费带读法（E-0250 事实I）：订单 id=values[1]、目标点=
                // values[2]/values[3] 按 f32 位读。
                self.commands.push(BandUnitCommand::Point(BandPointCommand {
                    order_id: dword(1),
                    point: [f32::from_bits(dword(2)), f32::from_bits(dword(3))],
                    sender: cmd.sender,
                }));
            }
            0x10 => {
                self.basic_seen += 1;
                let order_id = dword(1);
                if matches!(order_id, ORDER_STOP | super::unit_orders::ORDER_HOLD) {
                    self.commands.push(BandUnitCommand::StopOrHold(order_id));
                }
            }
            _ => {}
        }
        false
    }
}

#[cfg(test)]
mod tests;
