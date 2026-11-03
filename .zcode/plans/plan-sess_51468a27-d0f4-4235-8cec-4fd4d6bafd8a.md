# 2.3b 真图 arena 接线：wpm → sim Arena，兵线指令落在真实世界

## Context

2.3 落了「脚本指令 → 世界」，但真图流程（w3cli coverage.rs:69、tests/dota_map.rs:389、tests/coverage.rs:43 三处）全部建在 **64×64 合成开阔场**（原点 (0,0)、2048×2048 单位）上——DotA 地图实际是 512×512 格、原点 (-8192,-8192)、跨度 16384。后果：所有指向真实坐标的 `IssuePointOrderLoc` 全部 `arena.contains` 失败 → OutOfBounds → **兵线原地站桩**。桥的模块注释早已挂账「真图 arena 是后续刀」。本刀把 wpm 可走性网格接成 sim Arena，并加桥观测计数（位移/交战）让 coverage 报告能**验证**兵线真的在走、在打。

## 改动

### 1. w3sim：`Arena::from_cells_with_origin(width, height, cells, left, bottom)`（arena.rs +~12 行）

现有 `from_cells` 硬编码 `left: 0.0, bottom: 0.0`（arena.rs:44-45）——其文档注释本就预告「未来 w3map 的 wpm 接入共用此入口」，现在补上原点参数。`from_cells(w,h,cells)` 改为委托（原点 0,0），既有测试零漂移。

### 2. w3map：`Map::walkable_grid() -> Option<WalkGrid>`（lib.rs +~30 行 + 测试）

中性的数据出口（w3map 不引 w3sim，依赖图不动）：
```rust
pub struct WalkGrid { pub width: usize, pub height: usize,
                      pub cells: Vec<u8>,  // 1 = 可走（行主序，行 0 = 南）
                      pub left: f32, pub bottom: f32 }  // w3e 原点
```
转换谓词 = `flags & (CANT_WALK | BORDER) == 0`（对齐 `Map::is_walkable` 的语义——**含边界环**；不用 `PathingMap::walkable`（漏 BORDER））。朝向/格尺寸天然 1:1（两边都是行 0=南、32 单位、行主序——无需翻转无需采样）。无 wpm → None。真图测试锁：512×512、边界环全 0、可走率 ∈ (0.30, 0.95)（对齐 dota_walkability_has_both_states）。

### 3. 桥观测计数（jassvm sim.rs trait +~8 行；bridge lib.rs +~35 行）

`SimBackend` += 两个带默认值方法（默认 0——缺席链路零破坏）：
- `fn combat_events_total(&mut self) -> u64`——WorldBackend 在 `advance()` 里累计 `world.step()` 的 Damage/Died 事件数
- `fn units_displaced_total(&mut self) -> u64`——WorldBackend 记 `spawns: HashMap<EntityId,(f32,f32)>`（spawn_unit 时填），查询时数 |pos−spawn| > 128（4 格）的单位数（计数与遍历序无关，确定性无损）

`ScriptedGame` += 两个透传方法（`vm.with_sim_backend` 模式，对齐 step 的既有写法）。

### 4. w3cli 三站点接线（coverage.rs / tests/coverage.rs / tests/dota_map.rs）

```rust
let arena = map.walkable_grid().map_or(
    w3sim::Arena::from_cells(64, 64, vec![1; 64 * 64]),  // 无 wpm 兜底（保护图缺席段）
    |g| w3sim::Arena::from_cells_with_origin(g.width, g.height, g.cells, g.left, g.bottom));
```
- coverage 报告摘要加两行：`交战事件 N ｜位移超 4 格单位 M`——真图兵线的直接验证信号
- dota e2e（`dota_mode_selection_creep_waves`）在 wave2 断言后续泵：**units_displaced_total > 0**（兵线开拔）+ **combat_events_total > 0**（两军接触）；泵长按实测补足（兵线从基地走到中线约需 15-25 游戏秒，预计 +600~900 tick，wall time 影响可忽略）

## 验证

1. `cargo test -p w3sim -p w3map -p w3bridge -p w3jassvm`（既有全绿 = 零漂移；w3map 新测试锁真图网格）
2. `cargo test -p w3cli`（coverage 断言翻转后仍绿 + dota e2e 新断言：位移/交战 > 0——**这是本刀的验收**）
3. `cargo run -p w3cli -- coverage … --ticks 4500`：报告出现非零交战/位移计数；Issue* 仍出桩册
4. clippy/fmt；提交后回写 ROADMAP（2.3 残余行注记真图 arena 已闭）+ PARALLEL 删行 + README

## 风险

- 兵线可能卡在不可走格（脚本给的路径点若贴墙）——实测观察；若卡，A* 的 Partial 兜底已存在，如实记录
- e2e 泵长增加 → 测试时间 +（预计 <1s）
- arena 不进世界哈希（配置面，同旧 64×64）——录像兼容性零影响