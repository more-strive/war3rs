//! 单位行走运行时（E-0250 增补六落码契约 C18..C21 消费；2026-12-01 B6 写码
//! 窗，纯消费零新取证）。
//!
//! 引擎单位行走＝路径带（CLrPath 族）每帧步进，**全程不经发射分派、零再
//! 施加**（增补六事实 AF／AK）。本运行时把 [`super::motion_walk_step`] 的步进
//! 原语按引擎帧序接起来（单成员簇；C24 瞄点来源接口已接 [`super::motion_pathfind`]）：
//!
//! ```text
//! 时钟 walker FUN_6f036fb0(head,&dt)        → WalkClock::advance
//! 帧更新 FUN_6f1071d0 → 簇更新 FUN_6f1188a0 → advance 的逐单位更新
//!   ├ 到点帧之后一帧：清簇（FUN_6f1188a0 早退→vt+0x10 FUN_6f116110；执行台帧 104）
//!   ├ FUN_6f1189a0：记录旗 &=~0x200000 → 步进体 FUN_6f116ee0 → step_record
//!   └ FUN_6f118cc0 → FUN_6f117d10 → 装速 FUN_6f11c570   → cluster_limit_install
//! 下单 FUN_6f03d3e0（复位站→cap/accel→尾站 FUN_6f118440） → issue_move
//! 位置读 FUN_6f03d790（GetUnitX/Y 核：实时算 provider 现位） → position_world
//! ```
//!
//! # 承载与边界
//!
//! - 全部在 **provider 域**（世界÷32，原点＝地图矩形左下角 `[Agile+0x6c/0x70]`；
//!   换算＝增补五 C12 在库原语）。挂接位＝放置位过地图域钳制（C11／C22）。
//! - 单位身份＝调用方域（u32 键；入口＝落世界实体锚 `EntityId::get()`）。
//! - **瞄点来源（C24 接口）**：未装路径网格（默认 `None`）时沿用「下单目标」回退
//!   （`FUN_6f112230` 视为返 0＝未受阻，与 R40 逐位一致）；经 [`UnitWalkRuntime::set_path_grid`]
//!   装有 [`PathGrid`] 时，`issue_move` 跑 A\* 产 A/B 航点数组并在逐帧中按航点切换瞄点。
//!   **工程承载**：中间航点切换阈值 `min(radius, 0.5)` 为工程承载而非引擎常数（引擎推进体
//!   `FUN_6f112230`/`1123b0`/`1137c0`/`112890` 尚未立契约与向量，已登记未决）。多成员簇
//!   （散布／质心／群组限速）不建模——每单一个单成员簇。
//! - **半径**：保持 provider 现值（CPoPosCl 复位缺省 0.8；`FUN_6f03d3e0` 的
//!   `max(0.49, a2+32·类(P_u)+32·类(P_g))` 推导依赖 `a2` 实参族与 `[P+0x90]`
//!   通行分类，未接——调用方有据时经 [`UnitWalkRuntime::set_radius`] 给值）。
//!   **速度上限钳** `[Agile+0x80]`＝显式供给（[`UnitWalkRuntime::set_speed_cap`]），
//!   未供给＝不钳。
//! - 清簇触发体（`FUN_6f118720`／`FUN_6f118360→FUN_6f119910`）与簇后处理
//!   （`FUN_6f115dd0` 计数、`FUN_6f118c40`／`FUN_6f118ae0`）本体未转录：
//!   「到点帧之后一帧清簇、零 provider 写」按执行台向量（帧 104..109）承载。
//! - 本模块零引用弹道核的施加／再施加族（C21）。
//! - **帧泵链序精化（E-0250 增补九③；WSIM-W11 消费对齐）**：`FUN_6f1071d0`=
//!   219B 全体＝[+0x538] 帧计数 0x400 回绕→FUN_6f113a60→[+0x38c] 链
//!   FUN_6f118970→[+0x3b8] 链（节点[+0x7c]门→FUN_6f11a940）→[+0x3b8] 链
//!   `FUN_6f1188a0`（行走带批量站＝每帧全链走查形）→[+0x440] 链 FUN_6f11cd10→
//!   [+0x53c] 半帧计数 2 回绕→[+0x51c] 链 FUN_6f11ca40；**体内零批门**
//!   （[CGameUI+0x258]/[DAT+0x3c] 缺席，批门不在 FUN_6f1071d0/6f030850/6f26b620
//!   三层内）——产品 `pump_due_batches`（FUN_6f02eef0 泵形）每帧一发的等价性
//!   判定锚上移真帧泵层。
//! - **批门解锁项已闭（E-0250 增补十③〔WSIM-EV13 R256〕；R257 落注）**：
//!   FUN_6f26b620←唯一 caller FUN_6f26b550＝CGameState vt 0x6f974908 slot3
//!   事件分派器 case 0x8026a 臂（分派表 0x6f26b5f0[16]＋跳表 0x6f26b5d4[6]；
//!   键族 {0x80262/0x80263/0x80267/0x80269/0x8026a/0x80271}）；0x8026a=
//!   CGameState+0x294 内嵌 CAgentTimer 周期键（vftable 写站 0x6f262c8f；
//!   slot2=ScheduleImpl 0x6f042fc0/slot3=fire 0x6f043ad0；订阅/注销对
//!   FUN_6f26de60→FUN_6f043700(+0x294,&DAT_6fbb82c4,0x8026a,·,1,0)／
//!   FUN_6f0434f0）；周期＝DAT_6fbb82c4=0.03f（CRT thunk 0x6f001e00 ←"0.03"
//!   字面＝唯一写方；.data 静态初值≠0.03f＝装填前值两态分立）；fire 链
//!   FUN_6f035100 收割→FUN_6f0370f0（observer vt[3] 返值忽略，周期且未离队
//!   FUN_6f036450 重臂）→slot3 造事件 {+8=key,+0x10=timer}；姊妹 0x80269=
//!   CGameState+0x280 周期 0.4f（软除装填；FUN_6f26b600 gate [this+0x290]&2
//!   反门→FUN_6f26de20(1)）；启停宿主 FUN_6f1c7fe0（双启）/FUN_6f1c1f20
//!   （`[this+0x3e0]=0`＋停双键）。帧泵 case 全表臂体补全（E-0250 增补十一
//!   〔WSIM-EV14 R258〕；R259 落注）＝{0x80262→FUN_6f2676d0(2)＋FUN_6f03afb0/
//!   0x80263→FUN_6f266020/0x80267→FUN_6f26b3f0/0x80269→FUN_6f26b600/
//!   0x8026a→FUN_6f26b620/0x80271→FUN_6f26b540}＋分支体长度钉 FUN_6f27d450=
//!   278B/10 块·FUN_6f27d6e0=683B/45 块（增补十③「CMP [0x6fbe4fd0],0 门→
//!   FUN_6f27d450＋FUN_6f27d6e0」两体尺寸首钉；FUN_6f26b620 39B/5 块双区间
//!   对合）。E-0231 join＝行走链泵在 GameTick 驱动的
//!   Timer Dispatch 收割内 0.03s 游戏时节奏运行＝产品每帧一发等价性判定锚
//!   成立（批门在真帧泵层不存在＝每收割批全量推进）。跨域勘误候选三件归
//!   E-0213/E-0254 归属窗裁定（(a) DAT_6fbb82c4=0.03f 周期常量非「事件/
//!   平移槽」、(b) FUN_6f26de20=0x80269(+0x280) 非 0x8026a、(c) 0x8026a=
//!   CAgentTimer 键非「平移 tick 事件」）。

use std::collections::BTreeMap;
use std::rc::Rc;

use super::motion_convert::{provider_to_world, world_to_provider};
use super::motion_mapdomain::{clamp_axis, MapDomainRect};
use super::motion_pathfind::{PathGrid, Pathfinder, WaypointPath, DEFAULT_SEARCH_BUDGET};
use super::motion_values::{CELL_MAP_MARGIN_BITS, WALKER_TOL_BITS};
use super::motion_walk_step::{
    cluster_limit_install, step_record_with_aim, WalkPath, PATH_FLAG_RESET, REC_FLAG_ARRIVED,
    REC_FLAG_VARIANT,
};
use super::softfloat::{soft_add, soft_sub};

pub use super::motion_walk_step::{arrive_check, fold_angle, WalkProvider, WalkRecord};

// ===== 时钟（FUN_6f036fb0 walker；时钟头 mgr+0x14） =====
//
// 双 lane 注记（WSIM-W2 勘正对账，2026-12-11）：时钟头 lane=mgr+0x14/+0x68
// （族2/Relation，walker=FUN_6f036fb0——E-0250 事实W#2 表＋事实AG ABI；
// provider 锚帧同步 FUN_6f10d7e0 读此 lane 钟 +0x40/+0x44）；comp 队列
// lane=mgr+0xbc/+0x110（族3/Behavior，walker=0x6f036f10、fire=FUN_6f037140
// ——WS12 复钉/WS15）。单位行走链时钟=时钟头 lane（C18 再锚定
// FUN_6f10bf30→FUN_6f10d7e0 读时钟头）——WS15 对本域注记的 0x6f036f10 勘正
// 候选与事实W#2/AG 相抵＝登记未裁（e0250.md 消费注记九）。

/// 重同步间隔 `DAT_6fbb8268`（初始化器 thunk `Float(300)`；执行台静态 cell
/// 真值 `43960000`）。
pub const RESYNC_INTERVAL: f32 = f32::from_bits(0x4396_0000);
/// walker 冲零容差 `DAT_6fb59470`（增补四事实U 同 cell）。
const WALKER_TOL: f32 = f32::from_bits(WALKER_TOL_BITS);

/// 时钟 walker 一步的结局。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ClockStep {
    /// 未走（暂停位 `[q+0x4c]` bit0 置）。
    #[default]
    Paused,
    /// 实战恒走支：`now=sum`、帧计数 +1。
    Ticked,
    /// 重同步支：`now=间隔−sum`（`|rem|<8e-7` 取零元）、帧计数 +2。
    Resync,
}

/// 时钟头（`+0x40` carry／`+0x44` 帧计数／`+0x4c` 暂停位）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WalkClock {
    now: f32,
    frame: u32,
    paused: bool,
}

impl Default for WalkClock {
    fn default() -> Self {
        Self {
            now: 0.0,
            frame: 0,
            paused: false,
        }
    }
}

impl WalkClock {
    /// 时钟 walker `FUN_6f036fb0(head,&dt)`：暂停位置位→不动；否则
    /// `sum=软加(now,dt)`；`重同步间隔>sum`（COMISS/JBE 的补集——实战恒走此
    /// 支）⇒`now=sum`、堆弹核一次（帧计数 +1）；否则重同步支⇒
    /// `rem=软减(间隔,sum)`、`冲零容差>|rem−零元|`时取零元、`now=rem`、堆弹核
    /// 两次（帧计数 +2）。**`FUN_6f035010` 时同步效果未建模**（登记未接）。
    pub fn advance(&mut self, dt: f32) -> ClockStep {
        if self.paused {
            return ClockStep::Paused;
        }
        let sum = soft_add(self.now, dt);
        if RESYNC_INTERVAL > sum {
            self.now = sum;
            self.frame = self.frame.wrapping_add(1);
            return ClockStep::Ticked;
        }
        let rem = soft_sub(RESYNC_INTERVAL, sum);
        let rem = if WALKER_TOL > f32::from_bits(soft_sub(rem, 0.0).to_bits() & 0x7fff_ffff) {
            0.0
        } else {
            rem
        };
        self.now = rem;
        self.frame = self.frame.wrapping_add(2);
        ClockStep::Resync
    }
}

// ===== 地图域（C11：钳制域与 provider 原点） =====

#[derive(Debug, Clone, Copy, PartialEq)]
struct WalkDomain {
    /// `[Agile+0x6c/0x70]` 下界（构造缺省零元）。
    lo: [f32; 2],
    /// `[Agile+0x74/0x78]` 上界（`None`＝未供给，只钳下界）。
    hi: Option<[f32; 2]>,
    /// 余量 cell `DAT_6fbb8238`（静态初值 32）。
    margin: f32,
    /// `[Agile+0x80]` 单位速度上限钳（未供给＝不钳）。
    speed_cap: Option<f32>,
}

impl Default for WalkDomain {
    fn default() -> Self {
        Self {
            lo: [0.0; 2],
            hi: None,
            margin: f32::from_bits(CELL_MAP_MARGIN_BITS),
            speed_cap: None,
        }
    }
}

impl WalkDomain {
    /// 目标过地图域钳制（`FUN_6f773630`：`FUN_6f02f150` 每轴
    /// `clamp(v, 下界, 上界−余量)`）。
    fn clamp(&self, target: [f32; 2]) -> [f32; 2] {
        [
            clamp_axis(target[0], self.lo[0], self.hi.map(|h| h[0]), self.margin),
            clamp_axis(target[1], self.lo[1], self.hi.map(|h| h[1]), self.margin),
        ]
    }
}

// ===== 状态 =====

/// 单成员簇（CPrCluster）：记录＋路径可见面＋C24 航点数组＋簇旗。
#[derive(Debug, Clone, PartialEq)]
pub struct WalkCluster {
    /// 记录（瞄点／速度标量／朝向／旗）。
    pub rec: WalkRecord,
    /// 路径可见面。
    pub path: WalkPath,
    /// C24 路径层输出 A/B 航点数组（未装路径网格时为 `None`，沿用下单目标回退）。
    pub waypoints: Option<WaypointPath>,
    /// 簇旗 `K+0x80`（bit16 每帧装速后清）。
    pub k_flags_80: u32,
    /// 帧计数 `K+0x5c`。
    pub frame_count_5c: u32,
}

#[derive(Debug, Clone, PartialEq)]
struct WalkUnit {
    provider: WalkProvider,
    /// 单位速度（世界单位/秒；对象库 `umvs`——增补五事实 AB 对照表）。
    speed_world: f32,
    cluster: Option<WalkCluster>,
    /// 是否接过行走订单（入口读穿的「在管」判据）。
    engaged: bool,
    /// 最近一次到点的帧号（时钟帧计数）。
    arrived_frame: Option<u32>,
}

/// 累计计数（审计）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WalkTotals {
    /// 受理的行走订单数。
    pub orders: u32,
    /// 步进次数（`FUN_6f116ee0` 调用数）。
    pub steps: u32,
    /// 到点帧数（判定体返 1）。
    pub arrivals: u32,
    /// 清簇次数。
    pub cluster_clears: u32,
    /// 时钟重同步次数。
    pub resyncs: u32,
}

/// 单位行走运行时：时钟＋单位表（provider 状态与簇记录，provider 域）＋可选路径
/// 网格（C24 航点瞄点供给）＋订单面＋逐帧更新＋位置读穿。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UnitWalkRuntime {
    clock: WalkClock,
    domain: WalkDomain,
    path_grid: Option<(PathGrid, u32)>,
    pathfinder: Pathfinder,
    units: BTreeMap<u32, WalkUnit>,
    totals: WalkTotals,
}

impl UnitWalkRuntime {
    /// 空运行时（时钟 0、无地形、无速度上限钳）。
    pub fn new() -> Self {
        Self::default()
    }

    /// 时钟现值（`now`，秒）。
    pub fn now(&self) -> f32 {
        self.clock.now
    }

    /// 时钟帧计数（每次 [`Self::advance`] +1）。
    pub fn frame(&self) -> u32 {
        self.clock.frame
    }

    /// 暂停位（`[q+0x4c]` bit0；置位＝时钟停摆＝syn 外插冻结、零步进）。
    pub fn set_paused(&mut self, paused: bool) {
        self.clock.paused = paused;
    }

    /// 地图域矩形供给（对账式；C11）。
    pub fn set_map_domain(&mut self, rect: MapDomainRect) {
        self.domain.lo = [rect.x_min, rect.y_min];
        self.domain.hi = Some([rect.x_max, rect.y_max]);
    }

    /// 地图域矩形现值（上界两侧都在场才成立）。
    pub fn map_domain(&self) -> Option<MapDomainRect> {
        self.domain.hi.map(|hi| MapDomainRect {
            x_min: self.domain.lo[0],
            y_min: self.domain.lo[1],
            x_max: hi[0],
            y_max: hi[1],
        })
    }

    /// `[Agile+0x80]` 单位速度上限钳供给（`None`＝不钳）。
    pub fn set_speed_cap(&mut self, cap: Option<f32>) {
        self.domain.speed_cap = cap;
    }

    /// 装载或卸载路径层格网与通行阻挡掩码（C24/C25）：`None` 时沿用下单目标回退；
    /// `Some((grid, mask_a4))` 时 `issue_move` 经 [`Pathfinder`] 产 A/B 航点数组并在
    /// 逐帧推进中按航点切换瞄点。
    pub fn set_path_grid(&mut self, grid_and_mask: Option<(PathGrid, u32)>) {
        self.path_grid = grid_and_mask;
    }

    /// 已装载路径层格网只读。
    pub fn path_grid(&self) -> Option<&PathGrid> {
        self.path_grid.as_ref().map(|(g, _)| g)
    }

    /// 挂入一个单位：`world`＝放置位（**已过地图域钳制**，放置体第①步——
    /// 调用方给值）→世界→provider（C12）；provider 取 CPoPosCl 复位缺省，锚＝
    /// `now`。整体覆写（幂等挂接由调用方的对账保证）。
    pub fn attach(&mut self, unit: u32, world: [f32; 2]) {
        let base = world_to_provider(world, self.domain.lo);
        self.units.insert(
            unit,
            WalkUnit {
                provider: WalkProvider::new_reset(base, self.clock.now),
                speed_world: 0.0,
                cluster: None,
                engaged: false,
                arrived_frame: None,
            },
        );
    }

    /// 摘除单位（不在世界单位集：位置读回退调用方的放置事实）。
    pub fn detach(&mut self, unit: u32) {
        self.units.remove(&unit);
    }

    /// 单位是否在行走链里。
    pub fn is_attached(&self, unit: u32) -> bool {
        self.units.contains_key(&unit)
    }

    /// 单位是否接过行走订单（入口读穿的「在管」判据）。
    pub fn is_engaged(&self, unit: u32) -> bool {
        self.units.get(&unit).is_some_and(|u| u.engaged)
    }

    /// 行走链里单位数。
    pub fn attached_count(&self) -> usize {
        self.units.len()
    }

    /// 行走链里可移动单位数（速度>0）。
    pub fn movable_count(&self) -> usize {
        self.units.values().filter(|u| u.speed_world > 0.0).count()
    }

    /// 接过行走订单的单位数（位置读穿的「在管」单位数——这些单位的位置由
    /// provider 现位作答；其余回退放置事实）。
    pub fn engaged_count(&self) -> usize {
        self.units.values().filter(|u| u.engaged).count()
    }

    /// 行走链里单位键升序迭代。
    pub fn units(&self) -> impl Iterator<Item = u32> + '_ {
        self.units.keys().copied()
    }

    /// 设单位速度（SmartPosition vt+0x18 `FUN_6f03f3e0`：cap=accel=
    /// flush÷32(min(speed,[Agile+0x80]))）。未挂入＝零效果。
    pub fn set_unit_speed(&mut self, unit: u32, speed_world: f32) {
        let cap = self.domain.speed_cap;
        let now = self.clock.now;
        if let Some(u) = self.units.get_mut(&unit) {
            u.speed_world = speed_world;
            u.provider.set_speed(speed_world, cap, now);
        }
    }

    /// 供给行走 provider 的碰撞半径（E-0250 C32，已换算为 provider 域）。
    pub(crate) fn set_collision_radius(&mut self, unit: u32, radius: Option<f32>) {
        if let Some(u) = self.units.get_mut(&unit) {
            u.provider.collision_radius = radius;
        }
    }

    /// 写每帧速度增量 `[P+0xb4]`（`FUN_6f11d6b0`；执行台渐升场景的合成输入）。
    pub fn set_accel(&mut self, unit: u32, accel: f32) {
        if let Some(u) = self.units.get_mut(&unit) {
            u.provider.accel = accel;
        }
    }

    /// 写到达半径 `[P+0xb0]`（`FUN_6f11d7f0`）。
    pub fn set_radius(&mut self, unit: u32, radius: f32) {
        if let Some(u) = self.units.get_mut(&unit) {
            u.provider.radius = radius;
        }
    }

    /// 写朝向 `[P+0x8c]`（合成输入面；引擎写方＝装速体零支与复位站）。
    pub fn set_facing(&mut self, unit: u32, facing: f32) {
        if let Some(u) = self.units.get_mut(&unit) {
            u.provider.facing = facing;
        }
    }

    /// 复位站 `FUN_6f11da90(P,1,0,0,0,0,0)`：provider 面（速度清零＋再锚定＋
    /// `c0/c4` 清零＋`d8` 位）＋解当前簇（`FUN_6f11d6f0`）。
    pub fn reset_station(&mut self, unit: u32) {
        let now = self.clock.now;
        if let Some(u) = self.units.get_mut(&unit) {
            u.provider.reset_station(now);
            u.cluster = None;
        }
    }

    /// 下单（单位移动施加 `FUN_6f03d3e0`→尾站 `FUN_6f118440`→槽→簇
    /// `FUN_6f118500`→提交 `FUN_6f11a5a0`）：复位站→`cap=accel=flush÷32(min(
    /// speed,[Agile+0x80]))`→目标过地图域钳制、减下界、flush÷32（`FUN_6f773630`）
    /// →单成员簇 `{aim=目标, spd=0, hdg=P.facing, flags=0}`、路径复位
    /// （`C+0x88|=0x100000`）。半径保持 provider 现值（模块头「承载与边界」）。
    /// 未挂入＝`false`。
    pub fn issue_move(&mut self, unit: u32, target_world: [f32; 2]) -> bool {
        let WalkDomain { lo, speed_cap, .. } = self.domain;
        let Some(u) = self.units.get_mut(&unit) else {
            return false;
        };
        let now = self.clock.now;
        u.provider.reset_station(now);
        u.cluster = None;
        u.provider.set_speed(u.speed_world, speed_cap, now);
        let target = self.domain.clamp(target_world);
        let aim = world_to_provider(target, lo);
        let start_prov = u.provider.position_at(now);
        let waypoints = self.path_grid.as_mut().map(|(grid, mask_a4)| {
            let (_res, wp) = self.pathfinder.build_waypoints(
                grid,
                start_prov,
                aim,
                *mask_a4,
                DEFAULT_SEARCH_BUDGET,
            );
            wp
        });
        let hdg = u.provider.facing;
        u.cluster = Some(WalkCluster {
            rec: WalkRecord {
                aim,
                spd: 0.0,
                hdg,
                flags: 0,
            },
            path: WalkPath {
                flags_88: PATH_FLAG_RESET,
                ..WalkPath::default()
            },
            waypoints,
            k_flags_80: 0,
            frame_count_5c: 0,
        });
        u.engaged = true;
        u.arrived_frame = None;
        self.totals.orders += 1;
        true
    }

    /// 走一帧（时钟 walker→帧更新）。无簇的单位只随时钟走。
    pub fn advance(&mut self, dt: f32) {
        match self.clock.advance(dt) {
            ClockStep::Paused => return,
            ClockStep::Ticked => {}
            ClockStep::Resync => self.totals.resyncs += 1,
        }
        let now = self.clock.now;
        let frame = self.clock.frame;
        for u in self.units.values_mut() {
            let Some(mut cl) = u.cluster.take() else {
                continue;
            };
            // FUN_6f1188a0：上一帧到点 ⇒ 早退清簇（执行台帧 104：零步进、零
            // 装速、A/B 计数 0、[C+0x74]=−1；触发体未转录——观测级承载）。
            if cl.rec.flags & REC_FLAG_ARRIVED != 0 {
                self.totals.cluster_clears += 1;
                continue;
            }
            // K+0x5c++；FUN_6f1189a0 单成员直步：记录旗 &=~0x200000 → 步进体。
            cl.frame_count_5c = cl.frame_count_5c.wrapping_add(1);
            cl.rec.flags &= !REC_FLAG_VARIANT;
            let aim_override = if let Some(ref mut wp) = cl.waypoints {
                let pos = u.provider.position_at(now);
                // 工程承载（非引擎常数）：引擎航点推进体 FUN_6f112230/1123b0/1137c0/112890
                // 尚未立契约，此处用 min(radius, 0.5) 驱动中间航点切换（登记为未决项）。
                let reach = if u.provider.radius < 0.5 {
                    u.provider.radius
                } else {
                    0.5
                };
                wp.advance_for_position(pos, reach)
            } else {
                None
            };
            let out = step_record_with_aim(
                &mut u.provider,
                &mut cl.rec,
                &mut cl.path,
                aim_override,
                now,
                dt,
            );
            // FUN_6f118cc0 → FUN_6f117d10：T=min → 装速；K+0x80 &=~0x10000。
            cluster_limit_install(&mut u.provider, &cl.rec, now);
            cl.k_flags_80 &= !0x0001_0000;
            self.totals.steps += 1;
            if out.arrived {
                self.totals.arrivals += 1;
                u.arrived_frame = Some(frame);
            }
            u.cluster = Some(cl);
        }
    }

    /// 位置读穿（C18 步 6／C20＝GetUnitX/Y 核 `FUN_6f03d790`）：provider 现位
    /// `pos(now)`（实时算，无缓存副本）→×32 加下界（C12）。未挂入＝`None`。
    /// **在管判据由调用方掌握**：入口与脚本读侧只对接过行走订单的单位
    /// （[`Self::is_engaged`]）采用本读数，其余回退放置事实（挂接位
    /// `W2P(放置位)` 的往返对非格点坐标不逐位恒等——见
    /// [`WalkPositionSource`] 档注）。
    pub fn position_world(&self, unit: u32) -> Option<[f32; 2]> {
        let u = self.units.get(&unit)?;
        Some(provider_to_world(
            u.provider.position_at(self.clock.now),
            self.domain.lo,
        ))
    }

    /// provider 只读（provider 域状态审计面）。
    pub fn provider_of(&self, unit: u32) -> Option<&WalkProvider> {
        self.units.get(&unit).map(|u| &u.provider)
    }

    /// 当前簇记录只读（无簇＝`None`）。
    pub fn record_of(&self, unit: u32) -> Option<&WalkRecord> {
        self.units
            .get(&unit)
            .and_then(|u| u.cluster.as_ref())
            .map(|c| &c.rec)
    }

    /// 当前簇的 C24 A/B 航点数组只读（无簇或未装网格＝`None`）。
    pub fn waypoint_path_of(&self, unit: u32) -> Option<&WaypointPath> {
        self.units
            .get(&unit)
            .and_then(|u| u.cluster.as_ref())
            .and_then(|c| c.waypoints.as_ref())
    }

    /// 当前生效的瞄点（provider 域）：装有航点数组时返回当前航点，否则返回下单目标 `rec.aim`。
    pub fn current_aim_of(&self, unit: u32) -> Option<[f32; 2]> {
        let cl = self.units.get(&unit)?.cluster.as_ref()?;
        cl.waypoints
            .as_ref()
            .and_then(WaypointPath::current_aim)
            .or(Some(cl.rec.aim))
    }

    /// 簇是否在（「帧 104 簇清空」的读面）。
    pub fn cluster_present(&self, unit: u32) -> bool {
        self.units.get(&unit).is_some_and(|u| u.cluster.is_some())
    }

    /// 最近一次到点的时钟帧号（帧号−1＝执行台「到点帧」）。
    pub fn arrived_frame(&self, unit: u32) -> Option<u32> {
        self.units.get(&unit).and_then(|u| u.arrived_frame)
    }

    /// 累计计数。
    pub fn totals(&self) -> WalkTotals {
        self.totals
    }
}

// ===== 位置读穿源（C20：接进脚本执行域的位置读侧） =====

/// 行走链位置读穿源（与入口共享同一个 [`UnitWalkRuntime`]——`Rc<RefCell<>>`，
/// 先例＝`unit_order_band`）：`TickExecCore` 经此取单位现位，不存副本。
///
/// **只对接过行走订单的单位作答**（在管）：未接单的单位返回 `None`，调用方回退
/// 单位记录的放置事实（逐位同值——未在管单位的读数不因挂接而变）。原因：引擎
/// 的放置写入（`FUN_6f03f020`）走 provider 基点初值〔`FUN_6f10b490` 写 cell
/// `0x6fb66dec`〕上的截断式增量路径，读回位落在该量级的 ulp 格上，与本链挂接位
/// `W2P(放置位)` 的精确值不同（对非格点坐标差到 0.25 世界单位）——该量化未取证
/// 闭合（e0250.md 消费注记七未接项），本链不在未在管单位上冒读。
pub struct WalkPositionSource(pub Rc<std::cell::RefCell<UnitWalkRuntime>>);

impl std::fmt::Debug for WalkPositionSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WalkPositionSource")
            .field("units", &self.0.borrow().attached_count())
            .finish()
    }
}

impl crate::script_runtime::tick_exec::UnitPositionSource for WalkPositionSource {
    fn unit_position(&self, unit: crate::world_entities::EntityId) -> Option<[f32; 2]> {
        let walk = self.0.borrow();
        if !walk.is_engaged(unit.get()) {
            return None;
        }
        walk.position_world(unit.get())
    }
}
