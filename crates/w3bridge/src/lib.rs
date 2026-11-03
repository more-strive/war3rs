//! w3bridge —— VM↔模拟 桥：脚本驱动的对局宿主。
//!
//! 拥有 [`Interp`] 与 [`World`] 的是本 crate（服务器/工具侧）；w3jassvm 经
//! [`SimBackend`] 回调落世界，自身不依赖 w3sim——VM 保持纯净（语料测试、
//! `w3cli jass` 工具照旧独立跑），构建图新增的边只有本 crate → 两端。
//!
//! 泵序（每 tick，顺序即规范）：
//! `advance_clock(0.05)` 先行——脚本计时器/触发器到期，CreateUnit 在
//! backend 在位时同步落世界；随后 `backend.advance()` ——世界推进一步。
//! 顺序保证：脚本本 tick 生成的单位下一 tick 起进世界流水。
//!
//! v0 桥面只有 CreateUnit（句柄↔世界 id 双向映射在 w3jassvm::interp::sim）；
//! 观测走 VM 侧（[`ScriptedGame::vm`] 的 `sim_bridged_units`）。世界的直接
//! 只读访问、死亡/移动同步、指令族（IssueOrder）、真图 arena 是后续刀——
//! 世界在 backend 内，外部访问面等 w3server 快照需求落地时一并设计。
//!
//! 地形读三件套（GetTerrainType/Variance、IsPointBlighted）真值 = w3e 数据：
//! [`ScriptedGame::with_terrain`] 挂图后经 backend 供值（不挂 = 零值，
//! 与零值桩等价——真图 `-terrain` 扫描在零值下会溢出，挂图即解）。
//!
//! 指令入口 [`ScriptedGame::chat`]：宿主把玩家指令（"-ap" 等模式选择）注入
//! VM 的 chat 触发管线——真图"模式选择 → 周期出兵"链路的起点。

use w3formats::w3e::Terrain;
use w3jassvm::{Interp, SimBackend};
use w3sim::World;

/// 引擎逻辑步长（秒）：20Hz，与 w3sim 每 tick 一步一致
pub const TICK_SECONDS: f32 = 0.05;

/// w3sim::World 的 backend 适配器（注入 VM；World 由它持有）
struct WorldBackend {
    world: World,
    /// 真图地形（w3e 解析结果）；缺席 = 无地形概念，查询族答零值
    terrain: Option<Terrain>,
}

impl SimBackend for WorldBackend {
    fn spawn_unit(&mut self, owner: u8, _typeid: i32, x: f32, y: f32, _face: f32) -> u32 {
        // v0：typeid 不分流，一律 Script 摆件（见 World::spawn_script）
        self.world.spawn_script(owner, x, y)
    }

    fn advance(&mut self) {
        self.world.step();
    }

    fn terrain_type_at(&mut self, x: f32, y: f32) -> i32 {
        self.terrain.as_ref().map_or(0, |t| t.terrain_type_at(x, y))
    }

    fn terrain_variance_at(&mut self, x: f32, y: f32) -> i32 {
        self.terrain
            .as_ref()
            .map_or(0, |t| t.terrain_variance_at(x, y))
    }

    fn point_blighted(&mut self, x: f32, y: f32) -> bool {
        self.terrain.as_ref().is_some_and(|t| t.blight_at(x, y))
    }
}

/// 脚本驱动的对局：VM 泵时钟、世界推 tick，CreateUnit 同步双向。
pub struct ScriptedGame<'a> {
    vm: Interp<'a>,
}

impl<'a> ScriptedGame<'a> {
    /// 组装：VM（已 load/init_globals，config/main 由调用方决定）+ 世界。
    /// 世界内容全部由脚本驱动——用 [`World::empty`] 造空场
    pub fn new(vm: Interp<'a>, world: World) -> Self {
        let mut vm = vm;
        vm.set_sim_backend(Box::new(WorldBackend {
            world,
            terrain: None,
        }));
        Self { vm }
    }

    /// [`new`] + 挂真图地形：GetTerrainType/GetTerrainVariance/IsPointBlighted
    /// 自此答 w3e 真值（世界仍由脚本驱动；arena 与 w3e 各管各的坐标面）
    pub fn with_terrain(vm: Interp<'a>, world: World, terrain: Terrain) -> Self {
        let mut vm = vm;
        vm.set_sim_backend(Box::new(WorldBackend {
            world,
            terrain: Some(terrain),
        }));
        Self { vm }
    }

    /// 推一个引擎 tick：脚本时钟先行、世界随后（顺序见模块注释）。
    /// 脚本回调内的执行错误原样上抛（同 advance_clock 契约）
    pub fn step(&mut self) -> Result<(), w3jassvm::ExecError> {
        self.vm.advance_clock(TICK_SECONDS)?;
        self.vm.with_sim_backend(|b| b.advance());
        Ok(())
    }

    /// 执行脚本入口（config/main）——backend 在位，期间的 CreateUnit
    /// 同步落世界。main 应在 step 泵开始前调完
    pub fn call(&mut self, name: &str) -> Result<w3jassvm::Value, w3jassvm::ExecError> {
        self.vm.call(name)
    }

    /// 玩家聊天注入（模式选择的入口）：按注册序点燃该玩家命中的 chat
    /// 触发器（chat 域第十七刀的点火面）。slot = 玩家槽位 0..=15。
    /// 真图 WO（聊天注册者）实证解析为 Player(1)，但宿主不必预判——
    /// 对全部槽位逐一点火即桩免疫（只有注册者的触发器命中）
    pub fn chat(&mut self, slot: u8, msg: &str) -> Result<(), w3jassvm::ExecError> {
        self.vm
            .fire_player_chat(w3jassvm::Handle(w3jassvm::PLAYER_BASE + slot as u32), msg)
    }

    /// VM 只读访问（统计/桥接观测：`sim_bridged_units`、`global` 等）
    pub fn vm(&self) -> &Interp<'a> {
        &self.vm
    }
}
