# ADR 0004：VM↔模拟桥用注入点（SimBackend），不做 crate 依赖

日期：2026-11-03 ｜ 状态：已接受（v0 落地）

## 背景

M5 要求"6.83d 可载入并完成模式选择/出兵"：地图脚本的 CreateUnit 等
native 必须作用于真实模拟（w3sim::World），而非 VM 内部单位表。
w3jassvm 的 native 分派是闭式链条（interp.rs 的 `dispatch_call`：
timers → triggers → events → groups → forces → units → geometry →
regions → 签名注册表桩），没有外部扩展点。

两个候选：

- **A. w3sim 依赖 w3jassvm**（或反向）：一个 crate 吃进另一个。
- **B. w3jassvm 定义 `SimBackend` trait + 注入点，胶水 crate w3bridge
  实现 trait 并拥有两端**。

## 决策

选 **B**：

- w3jassvm 新增 `interp/sim.rs`（≈90 行）+ interp.rs 五处增量
  （`pub(crate) mod sim` 声明、字段、初始化、三个公开方法
  `set_sim_backend`/`with_sim_backend`/`sim_bridged_units`、
  分派链 forces 与 units 之间挂一条）；
- 分层契约：**VM 持句柄语义，backend 持模拟**——sim 域不重写
  CreateUnit，先请 backend 落世界拿 world id，再原样调
  `units::native(it, "CreateUnit", ...)` 走既有全路径（句柄分配、
  落表、region enter），记句柄↔世界 id 双向映射。语义零漂移；
- **backend 缺席 = 链路直通**：独立 VM（w3cli jass、语料测试）
  行为不变——桥是增量不是替换（w3bridge 有回归护栏测试）；
- w3bridge（新 crate）依赖 w3jassvm + w3sim，拥有 World；
  `ScriptedGame::step` 泵序：`advance_clock(0.05)` 先行（脚本计时器
  到期、CreateUnit 在 backend 在位时同步落世界）→ `backend.advance()`
  （世界推 tick）。脚本本 tick 生成的单位下一 tick 进世界流水。

## 理由

- **构建图**：w3jassvm 保持零模拟依赖（客户端工具/语料测试可独立
  跑）；新增的边只有 w3bridge → 两端，§3"客户端不链接 w3sim"的
  物理隔离不被削弱；
- **语义防漂**：CreateUnit 的三段式（分配/落表/region enter）只有
  一份实现；桥接路径复用它而不是平行实现；
- **确定性**：映射表只查不遍历（同 sched/units 域纪律）；
  `with_sim_backend` 用 take/put 防互借，且约定闭包内不再进 VM
  （借出期间 CreateUnit 会直通 units 域独立行为）。

## 后果

- v0 桥面只有 CreateUnit；死亡/移动的世界侧同步、指令族
  （IssueOrder/出兵路径）、世界只读访问面（w3server 快照需要）是
  后续刀——每刀都在 sim 域/w3bridge 内扩展，w3jassvm 接触面不增；
- 真图泵暴露 terrain 桩值边界（IsPointBlighted/GetTerrainType
  零值 → 地形扫描溢出 SL[8192]）：terrain native 接 w3map 真数据
  后，w3cli e2e 的 BadIndex 白名单自然失效（测试已按此设计）；
- 观察项：f32 时钟累加漂移（advance_clock 累加 0.05，40 泵 ≈ 1 泵
  级误差，波次 20/41/61/81）——sched 域若改整数 tick 时钟可消。
