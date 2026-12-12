# ORDER-CONST-W 任务记录（2026-12-12）

## 目标

WSIM-W12（3793a768 R257）移交欠账「订单 id 常量双处定义单源化欠账」收尾窗：
订单 id 常量收口单源（unit_orders 注册表钉为唯一源），消费侧改引用；零行为
改动（值集 asm 直证不变〔WSIM-EV13 R256 收口面保持〕）。零新 REA job 零新
E-ID 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台。

## 开工对账

- 动前 sha256sum 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- 哨兵 clean（开工 HEAD 3793a768）；`git log 3793a768..HEAD` 空＝W12 后零提交，
  欠账未被处置，非核转窗，顺延认领。
- 查库先行：CONVENTIONS §1/§2 单源先例（bnet_main 跨表事实 const join、
  softfloat pub use 壳）＋R257 现文（unit_orders 注册表钉九钉＋spell::orders
  「停单 0xd0004 在档同形」互证）零重复取证。

## 双处定义清单（grep 全 crate 普查）

### A. 同名同值重复定义（本刀单源化对象）

| 常量 | 值 | 定义处 | 处置 |
|---|---|---|---|
| `ORDER_MOVE` | 0xd0012 | unit_orders.rs:49（单源）↔ formation_band.rs:111 | formation_band 删定义→`pub use` 单源 |
| `ORDER_ATTACK` | 0xd000f | unit_orders.rs:76（单源）↔ formation_band.rs:120 | 同上 |
| `ORDER_STOP` | 0xd0004 | unit_orders.rs:55（单源）↔ spell/orders.rs:28 | spell 删字面定义→const join（⑤第三处） |

### B. 同值异名（const join：值单源、域名保留）

| 本地常量 | 值 | 单源 | 位置 |
|---|---|---|---|
| `FINAL_BRANCH_CURRENT_A` | 0xd0003 | unit_orders::ORDER_SMART | formation_band.rs:125 |
| `FINAL_BRANCH_CURRENT_B` | 0xd0011 | unit_orders::ORDER_ATTACK_ONCE | formation_band.rs:126 |
| `ORDER_HOLD_ALIAS` | 0xd0005 | unit_orders::ORDER_BUILTIN_ACCEPT | spell/orders.rs:29 |

### C. 域特有唯一定义（非重复，不动）

- formation_band `ORDER_AI_MOVE` 0xd0014（unit_orders 无对应；unit_orders
  测试 `order_registry_names_e0250k_ev13` 引它做 0xd0014 钉——保留本地）。
- formation_band `ORDER_CURRENT_EXIT` 0xd004b（0xd004b 注册表名无证据钉，
  不升格）。
- harvest `ORDER_RETURN_DEPOSIT` 0xd0032、spell/chase 五常量、
  spell/shield `ORDER_MOVE_TARGET` 0xd0174、attack_chain/supplement_one
  `ORDER_DISPATCH_ATK_ARM` 0xd01b1、spell/orders 其余（OK_ALT/NULL_SENTINEL/
  EVENT_*）、ai/mod.rs 八常量（见未决项 1）。
- unit_anim/lifecycle.rs `DIRECT_MESSAGE_IDS` 字面量表含 0xd0004/0xd0005：
  分派链 `FUN_6f672d60` 直比较链 7 id 机械导出表（选择子表×跳转表转录形，
  表中多数 id 无 unit_orders 常量对应）＝非 ORDER_ 语义常量定义，保持字面
  转录形不单源化（登记）。

## 单源化方案

- **formation_band.rs**：`pub use super::unit_orders::{ORDER_ATTACK, ORDER_MOVE};`
  （pub use 保两符号 formation_band:: 公共路径形态与改前一致＝零 API 面变化；
  attack 支仅 tests 区消费，私有 use 会触发 unused 警告）；FINAL_BRANCH_A/B
  改 const join＝`super::unit_orders::ORDER_SMART/ORDER_ATTACK_ONCE`；
  ORDER_AI_MOVE doc「同上收口」改直引（指代锚 ORDER_MOVE 定义删除后的必要
  迁移，语义不变）；ORDER_MOVE/ORDER_ATTACK 原位证据叙事浓缩进 use 行注释。
- **spell/orders.rs**：ORDER_STOP/ORDER_HOLD_ALIAS 改 const join＝
  `super::super::unit_orders::ORDER_STOP/ORDER_BUILTIN_ACCEPT`（E-0310 域名
  保留，值单源＝E-0250 注册表钉；doc 补互证句）。
- 零行为改动：所有常量值面全等（const join/pub use 为同一 u32 值与同一
  符号的编译期别名）；asm 直证值集 {0xd0012,0xd0014}/{0xd0019,0xd0012,
  0xd0016,0xd0017}/{0xd0002,0xd0003,0xd000f} 等集合常量（unit_orders 单源）
  零触碰。

## 停走触发复核（任务③）

motion_chain/intake.rs:243 `matches!(order_id, ORDER_STOP |
super::super::unit_orders::ORDER_HOLD)`：两支均指 unit_orders 单源
（ORDER_STOP 经 motion_chain.rs:98-101 `use super::unit_orders::{…}` 导入，
ORDER_HOLD 全路径）＝R257 勘正（stop=0xd0004/hold=0xd0019）已同步，零改动。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- `cargo check -p war3 --lib` EXIT=0 零告警。
- 集成套件（触及＋同域）：
  - cargo test 直跑：battle_spell_e0310 **10/10**、battle_spell_closure_e0310
    **8/8**。
  - motion_chain_e0250 直跑首跑 3 红＝**环境类**（`临时容器写盘: code 5
    PermissionDenied`＝既有测试件 booty_path 写 `temp_dir()` 根被 360 行为
    防护拦截〔在档记忆配方〕，panic 在测试准备阶段未到任何业务断言）；按
    配方测试 exe 拷 `%TEMP%\order-const-w-20261212\` 通道（cwd=项目根）复跑
    **motion_chain_e0250 3/3**、**unit_cmdexec_e0250 6/6**、
    **order_validation_e0261 4/4**、**world_formation_melee_e0253 4/4** 全绿
    （任务书预期 order_validation 7/7 为陈旧口径；W12 R257 提交记录实数
    「order_validation 4」与本跑一致）。
  - 测试 exe 实位＝`target/debug/build/war3/*/out/`（--no-run 输出为准，
    deps/ 同名件陈旧——在档记忆口径再证）。
- lib 定向：unit_orders 过滤 **4/4**、formation_band 过滤 **8/8**、
  spell orders::tests 过滤 **6/6**。
- rustfmt 触及两件 `--check` FMT-OK 幂等。
- 行尾守恒：formation_band.rs／spell/orders.rs 均 i/lf w/lf 保持
  （blob LF，改动不触行尾）。

## 账目

- crates/war3/src/world_runtime/formation_band.rs（+14/−16：pub use 区＋
  两定义删除＋FINAL_BRANCH join＋ORDER_AI_MOVE doc 直引迁移）。
- crates/war3/src/world_runtime/spell/orders.rs（+8/−2：两 const join＋doc）。
- .zcode/plans/order-const-w-20261212.md（本记录新件）。
- EVIDENCE.md/TRACKS.md/evidence 档零触碰（零新 E-ID；索引 token 归收班窗）。

## 未决项/沿留移交

1. **ai/mod.rs 八常量同值异名未单源化**：ORDER_CAPTAIN_HOME 0xd0012/
   ORDER_HOLD 0xd0014/ORDER_ZEP_BOARD 0xd004b 与注册表钉同值但 AI 域证据
   命名不同（0xd0014 AI 域名 ORDER_HOLD vs 注册表定谳 AImove＝跨域命名
   张力）；合并需 AI 域证据面裁定（域命名承载 AI 行为语义），本刀零触碰，
   归 AI 域窗（跨域勘误候选模式，同 W12 三件移交口径）。
2. **attack_chain.rs:137 注释级张力**：「stop（0xd0005 引擎特殊值——攻击域
   取消语义未证）」与注册表定谳（stop=0xd0004/0xd0005=内置恒受理支）命名
   张力＝注释级；其「攻击域取消语义未证」未决登记原样，归攻击域窗。
3. motion_chain_e0250 直跑环境类红（TEMP 根写盘拦截）＝既有测试件环境面，
   未修（不在本刀触碰面）；TEMP 通道复跑配方已验证可用，供后续窗沿用。
