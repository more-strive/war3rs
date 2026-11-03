//! 模拟后端桥域：backend 在场时 CreateUnit 同步落模拟世界。
//!
//! 分层契约（对齐 ARCHITECTURE §3 "handle 表 id 语义可插拔"）：VM 持句柄
//! 语义——句柄分配/单位表/事件分发/region 穿越全在既有域，本域**不重写**；
//! backend 持模拟（世界实体/tick/战斗），由桥接 crate 实现（w3bridge，
//! 拥有 w3sim::World）经 [`crate::Interp::set_sim_backend`] 注入，w3jassvm
//! 自身不依赖 w3sim（构建图保持 VM 纯净，语料测试可独立跑）。
//!
//! 创建路径：units 域分配并落表 → 本域 on_unit_created 落世界、初始化对象
//! 状态、建立双向映射 → region enter。回调读到的已经是完整出生状态。
//! backend 缺席时创建钩子空转——保留 units 域独立行为。
//! CreateUnitAtLoc 同径并入（真图出兵走 Blizzard.j 的 CreateNUnitsAtLoc
//! 包装 → 循环 CreateUnitAtLoc，不并它则出兵全空转）。
//!
//! 地形读三件套（GetTerrainType/Variance、IsPointBlighted）也走 backend：
//! 真值是 w3e 地图数据（w3bridge 持有），不是 VM 容器——零值桩溢出真图
//! `-terrain` 扫描的边界就是本分派接上的动机。写侧（SetTerrainType/
//! SetBlight/SetTerrainPathable）后续刀。

use std::collections::HashMap;

use crate::value::{Handle, Value, PLAYER_BASE};
use crate::ExecError;

/// 无主单位的槽位兜底（与 units 域 NEUTRAL_PASSIVE 同值：bj_ 实证 15）
const NEUTRAL_SLOT: u8 = 15;

/// 对象定义给出的出生状态；在 region enter 回调前写入，避免脚本读到零值初态。
#[derive(Debug, Clone, Copy)]
pub struct UnitInitialState {
    pub max_life: f32,
    pub max_mana: f32,
    pub initial_mana: f32,
    /// 分类位（IsUnitType 谓词面，分发在 classify 域）
    pub class: super::classify::UnitClassification,
}

/// 模拟后端：CreateUnit 等世界效应的落点，桥接 crate 实现。
/// owner = 玩家槽位 0..=15（player 句柄减 PLAYER_BASE）。
pub trait SimBackend {
    /// CreateUnit 的世界侧效应；返回世界实体 id（进双向映射表）
    fn spawn_unit(&mut self, owner: u8, typeid: i32, x: f32, y: f32, face: f32) -> u32;
    /// 世界推进一步（宿主每泵时钟前后调用；无世界时间概念的后端空转）
    fn advance(&mut self);
    /// 未接对象目录/未知 rawcode 返回 None，沿用独立 VM 的零值状态。
    fn unit_initial_state(&mut self, _typeid: i32) -> Option<UnitInitialState> {
        None
    }
    /// 地形查询族（GetTerrainType/Variance、IsPointBlighted 的世界侧真值）。
    /// 默认零值 = 与零值桩行为一致——无地形概念的后端不破坏缺席链路
    fn terrain_type_at(&mut self, _x: f32, _y: f32) -> i32 {
        0
    }
    fn terrain_variance_at(&mut self, _x: f32, _y: f32) -> i32 {
        0
    }
    fn point_blighted(&mut self, _x: f32, _y: f32) -> bool {
        false
    }
}

/// 桥接状态（Interp 字段）。两张映射只查不遍历——确定性纪律同 sched/units。
/// 键用裸 u32（句柄 id / 世界 id），不给 Handle 造 Hash 依赖
pub(crate) struct SimBridge {
    pub(crate) backend: Option<Box<dyn SimBackend>>,
    /// VM 句柄 id → 世界实体 id
    pub(crate) world_of: HashMap<u32, u32>,
    /// 世界实体 id → VM 句柄 id
    pub(crate) handle_of: HashMap<u32, u32>,
}

impl SimBridge {
    pub(crate) fn new() -> Self {
        Self {
            backend: None,
            world_of: HashMap::new(),
            handle_of: HashMap::new(),
        }
    }
}

impl Default for SimBridge {
    fn default() -> Self {
        Self::new()
    }
}

/// 域分派。None = 不受理（backend 缺席或本域未接的名字——直通后续域）
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    it.sim.backend.as_ref()?; // backend 缺席 = 本域不受理（借用即弃，只做判空）
                              // 地形读三件套（写侧 SetTerrainType/SetBlight 是后续刀，仍是零值桩）：
                              // 真值在 backend（w3bridge 持 w3e 数据）；签名 x,y 两实参
    if matches!(
        name,
        "GetTerrainType" | "GetTerrainVariance" | "IsPointBlighted"
    ) {
        let (x, y) = (
            args.first().map_or(0.0, Value::as_num),
            args.get(1).map_or(0.0, Value::as_num),
        );
        let mut backend = it.sim.backend.take().expect("checked above");
        let v = match name {
            "GetTerrainType" => Value::Int(backend.terrain_type_at(x, y)),
            "GetTerrainVariance" => Value::Int(backend.terrain_variance_at(x, y)),
            _ => Value::Bool(backend.point_blighted(x, y)),
        };
        it.sim.backend = Some(backend);
        return Some(Ok(v));
    }
    None
}

/// 单位表落表后、region enter 前调用；创建、默认状态与双向映射在回调前就绪。
pub(crate) fn on_unit_created(it: &mut super::Interp<'_>, handle: Handle) {
    let Some(mut backend) = it.sim.backend.take() else {
        return;
    };
    let unit = it.units.get(handle).expect("创建后调用");
    let owner_slot = match unit.owner.0.checked_sub(PLAYER_BASE) {
        Some(slot) => slot.min(15) as u8,
        _ => NEUTRAL_SLOT,
    };
    let world_id = backend.spawn_unit(owner_slot, unit.typeid, unit.x, unit.y, unit.face);
    let initial = backend.unit_initial_state(unit.typeid);
    it.sim.backend = Some(backend);
    it.sim.world_of.insert(handle.0, world_id);
    it.sim.handle_of.insert(world_id, handle.0);
    if let Some(initial) = initial {
        let unit = it.units.get_mut(handle).expect("创建后调用");
        unit.life = initial.max_life;
        unit.max_life = initial.max_life;
        unit.max_mana = initial.max_mana;
        unit.mana = initial.initial_mana.min(initial.max_mana);
        unit.class = initial.class;
    }
}
