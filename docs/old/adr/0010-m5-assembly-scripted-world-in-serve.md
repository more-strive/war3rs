# ADR-0010：M5 组局——脚本世界进 serve 的 World 归属与装配

日期：2026-11-04 ｜ 状态：已接受（架构定案；实现按批次落刀，
首批 = 世界读面与宿主注入的最小骨架）

## 背景

M5 DoD 收官件是「10 人 + 观察位打完一整局 **6.83d**」（ROADMAP 波次③
末行）。77 刀已把**合成世界**的 10 玩家 + 2 观察位陪打全形验完
（`ten_players_plus_two_spectators_full_match`，tick ~3000-5000 三跑绿）。
但真图整局还差一道结构性装配：**两个世界宿主互斥**。

| 宿主 | 所在 | 拥有 | 没有 |
|---|---|---|---|
| `w3server::Match` | w3server（session.rs） | World（`new_3v3` 合成）、命令受理/定序、迷雾投影、录像 | VM/脚本（serve 不装载地图） |
| `w3bridge::ScriptedGame` | w3bridge（game.rs） | World（`WorldBackend` 内）、VM 泵（三/四拍）、JASS 触发器 | 网络、命令受理、多玩家视图 |

`World` 是**单实例单所有者**（w3sim 设计）：`Match` 与 `WorldBackend`
各自持有一个，从未同框。serve 模式（`w3net::sim_loop`）只跑合成
3v3；真图脚本世界只在 coverage/长泵 e2e 里跑（无网络）。

### 约束（决策的物理边界）

- **构建图**：w3jassvm 零模拟依赖（ARCHITECTURE §构建图物理隔离）；
  ADR-0004「胶水 crate 拥有两端」——`SimBackend` trait 不得引用 w3sim
  类型（trait 定义在 w3jassvm）。
- **依赖方向**：w3server 当前依赖 w3sim（Match 直接 `world.step()`）；
  w3bridge 依赖 w3jassvm + w3sim + w3objdata。**w3server → w3bridge
  是一条无环新边**（bridge 不依赖 server），且不影响客户端隔离
  （client-isolation 只禁 w3render/w3game → w3sim/w3server）。
- **确定性**：世界推进必须保持「命令按 (player, seq) 迭代序生效 →
  世界推一拍 → 逐玩家投影」的现有 Match 时序；`ScriptedGame::step`
  的泵序（脚本时钟→世界→死亡回灌→buff 回灌→相位回灌）即世界拍的
  完整语义，替换 `world.step()` 不改变「一拍」的边界。
- **投影读面**：Match 的迷雾/快照/录像全部读 `&World`
  （entities/slots/vision）；脚本世界的 World 在 `WorldBackend`
  内部（`Box<dyn SimBackend>` 之后），当前**没有读出口**。

## 候选

### A. w3server 定义 `WorldHost` trait，serve 组装时注入实现

- `trait WorldHost { fn tick(&mut self) -> Vec<SimEvent>; fn world(&self) -> &World; }`
- 合成实现 = `World::step` 直通；脚本实现在 **w3cli/w3gate 组装层**包
  `ScriptedGame`。
- 问题：`ScriptedGame` 必须能给出 `&World`，但 World 在 trait object
  之后——**读面跨 VM trait 边界的空洞**（`SimBackend` 不能返回
  `&w3sim::World`）。必须配套改造（见下 D 的共享方案），否则 A 不完整。

### B. w3server 直接依赖 w3bridge，`Match` 持 `ScriptedGame`

- `Match` 的 `world: World` 改为枚举宿主（Synthetic(World) |
  Scripted(ScriptedGame)），投影统一走 `host.world()`。
- 依赖新边 w3server → w3bridge；`ScriptedGame` 仍需世界读面
  （同 D）。Match 的 API 面（`world()`/`world_mut()`/视图）大改，
  下游 w3net/w3game/w3cli 波及面广。

### C. serve 进程内双世界

- 否。两个 World 各自推进 = 状态分叉，desync 红线；且客户端视图
  只能来自一份权威世界。

### D. 世界共享句柄（读面的通用解）

- `WorldBackend.world` 改为 `Rc<RefCell<World>>`，`ScriptedGame`
  持同一句柄 → `world()` 返回 `Ref<'_, World>`（借用句柄）。
- 优点：读面自然、不破 trait 边界（共享在 w3bridge 内部完成，
  `SimBackend` 签名零改）；单线程 borrow 纪律与现有「take/put 不重入」
  同族（ADR-0004）。
- 代价：`&World` → `Ref<World>` 的签名波及 Match 投影面；borrow
  panic 风险需以「泵外读、泵内写」的纪律 + 测试锁。

## 决策

**A + D 组合，B 作为后续可选优化**：

1. **D 先行**（独立小刀）：`ScriptedGame::world()` 读面落地——
   `WorldBackend.world` 改 `Rc<RefCell<World>>`，ScriptedGame 持同句柄；
   读面合同 = 「仅在两拍之间借用，泵内不重入」（`with_sim_backend`
   的 take/put 纪律同款，测试锁 borrow 纪律）。
2. **A 随后**（组局骨架刀）：w3server 定义 `WorldHost`（tick + 投影
   读面），`Match` 泛化到宿主；合成宿主 = 现有 `World::step` 直通
   （3v3 行为逐位不变，哈希敏感测试锁），脚本宿主 = 组装层
   （w3cli serve）包 `ScriptedGame`。**w3server 不依赖 w3bridge**
   （依赖方向保持：组装层同时依赖两端）。
3. **组装与验收刀**：`w3cli serve --map`（真图装载 + ScriptedGame
   宿主 + 10 玩家 + 2 观察位）→ DoD 四件套同局跑（延迟测量面已备 /
   泄漏巡检 / 录像回放 + desync）。VM 视点槽按 ADR-0009：每客户端
   规范执行一份视点（v1 = 槽 1 泵定，记假设档）。

B（server 直接依赖 bridge）**不采用**：A 的 trait 薄且不增 crate 边；
若后续投影面需要更多桥内状态（如 buff 观测），再评估升级。

## 后果

- w3sim/w3jassvm 零改动；w3bridge 加读面（D）；w3server 加宿主注入
  （A）；组装在 w3cli/serve。
- 合成路径（3v3 Match）行为与哈希逐位不变——宿主抽象的回归锁。
- 真图整局的「一拍」= 脚本泵一拍（VM 时钟 + 世界 + 三路回灌），
  命令仍按 (player, seq) 在拍界生效（Match 受理层不动）。
- 未决细节（实现刀探针）：`Ref<World>` 对 Match 方法的签名波及面；
  serve 的 `--map` 装载链复用 coverage 的 bake 管线；观察位延迟流
  （4.2）与脚本拍的对齐。
