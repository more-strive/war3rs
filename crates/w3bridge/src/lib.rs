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

use w3jassvm::{Interp, SimBackend};
use w3sim::World;

/// 引擎逻辑步长（秒）：20Hz，与 w3sim 每 tick 一步一致
pub const TICK_SECONDS: f32 = 0.05;

/// w3sim::World 的 backend 适配器（注入 VM；World 由它持有）
struct WorldBackend {
    world: World,
}

impl SimBackend for WorldBackend {
    fn spawn_unit(&mut self, owner: u8, _typeid: i32, x: f32, y: f32, _face: f32) -> u32 {
        // v0：typeid 不分流，一律 Script 摆件（见 World::spawn_script）
        self.world.spawn_script(owner, x, y)
    }

    fn advance(&mut self) {
        self.world.step();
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
        vm.set_sim_backend(Box::new(WorldBackend { world }));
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

    /// VM 只读访问（统计/桥接观测：`sim_bridged_units`、`global` 等）
    pub fn vm(&self) -> &Interp<'a> {
        &self.vm
    }
}
