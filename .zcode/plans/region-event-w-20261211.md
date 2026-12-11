# REGION-EVENT-W 对局线纯消费写码窗任务记录（2026-12-11，对局台账 R235）

## 目标

消费已登记的区域检测证据（E-0267 §4/§5/§6＋E-0327 C7＋E-0231 增补 WS16/WS18），把现有 region 检测结果（`world_runtime::region_detect` 的 `DetectReport` 双道记录）接入 enter/leave 事件与 trigger 执行域（`tick_exec::emit_region_event`），补上「检测站→白名单转发→标签路由→派发体→region 绑定门/filter 门→分发站→动作环」的唯一缺口。纯消费：零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 对账结论（开工查库）

- HEAD 实读 `28c58cf4`（=任务书）；工作树基线：他窗在途件若干（见「文件域」末尾），本窗零触碰零卷入。
- 目标哈希 `sha256sum` 实跑对合：War3.exe `487622df…e5e0f2`／Game.dll `e04d1716…d0c3a`；哨兵 `SENTINEL: clean`。
- 台账末节实读＝R234（WSIM-EV6 取证）→本窗实取 **R235**；TR-BATTLE 前沿行「❷ 下一消费入口：region 域产品接线（写码窗）」即本刀。
- 查库命中即引（零重证）：
  1. 检测链（`region_detect.rs`，E-0267 §4/§5 消费刀已落）——门/格比较/八层记录栈/新旧格条目/双代标去重/三旗门/leave+enter 双道，记录形 `{orp^,ucp`,tag,comp}`；
  2. 转发链（同件）——`tag_filter_relay`（`FUN_6f03a3b0` 15 tag 白名单）、`region_route`（`FUN_6f042c20` 两臂）、`region_dispatch`（`FUN_6f0425e0/2630` provider 链门＋静态单例键 `0x401900c8/c9`）；
  3. 火面（`tick_exec/events.rs::emit_region_event`，E-0267 消费刀已落）——region 绑定门 `[reg+0x34]`＋filter 门 `[reg+0x38]`→`fire_trigger`→动作环＋journal。
- 缺口实读：三件各自成文但**互不连线**——报告记录不带派发接收方与 region 目标；`region_dispatch` 需调用方另行供给 region；`emit_region_event` 无生产调用方（仅测试）。火面另缺两窗：`ctx_event_key`（槽 6）与 `event_ctx.triggering_region/event_reg_present`（槽 4 `[evtReg+0x34]`＝`GetTriggeringRegion` 读回源，E-0327 B9.1）。

## 消费取舍清单

| 面 | 落点 | 内容 | 行为变化 |
|---|---|---|---|
| 记录接收方 | `world_runtime/region_detect.rs` | `DetectRecord.host`（调用点接收方＝`[entry+0x30]`；**非 record 字段**，record 本体仍四 dword）；双道产出带 host | 检测语义零变化（仅记录增量字段） |
| region 目标绑定 | 同件 | `ProximityMap::{bind_region,unbind_region,host_region}`（对象域 `[host+0x54]` 面；未决⑥ 显式输入；`region=0`＝空句柄面） | 零（新显式输入面） |
| 接线器（新件） | `script_runtime/tick_exec/region_wire.rs` | `wire_region_detect`（四门＋火面，道序 leave→enter）＋`region_detect_step`（检测站＋接线单入口）＋`RegionWireReport/RegionWireDelivery/RegionWireSkip/RegionWireGates/RegionCellReport` | 新增执行域入口（无既有调用方被改道） |
| 火面补窗 | `script_runtime/tick_exec/events.rs` | `emit_region_event` 增槽 6 压窗（`ctx_event_key`，与死亡/物品/交互族同形）＋槽 4 压窗（`triggering_region`/`event_reg_present`＝`[evtReg+0x34]`）；两窗收口还原 | 区域事件窗内 `GetTriggerEventId`/`GetTriggeringRegion` 由恒 0 变可读回；窗外读数不变 |
| 模块接线 | `script_runtime/tick_exec.rs` | `mod region_wire;`＋五类型 `pub use` | 零 |
| 验收 | `crates/war3/tests/region_event_wire_e0267.rs`（新件） | 5 测：全链道序＋动作读回；四门跳过；多 region 逐记录；首格/去重；中止零事件 | 新套件 |

## 证据契约

- 权威面＝`docs/evidence/e0267.md` §4（检测站双道记录与逐记录虚调形 `[entry+0x30]->vt+0x20(槽8)(&record)`）／§6（注册面 `[reg+0x34]=region`、region=0 缺席即返）／消费注记四（本窗）；下游＝E-0263 §3；`GetTriggeringRegion` 读回门＝`docs/evidence/e0327.md` ③B9.1；格域换算与 `'lga+'` 闭环＝`docs/evidence/e0231.md` 增补 WS16/WS18（命中即引，不重证）。
- 模型来源＝`crates/war3/src/world_runtime/region_detect.rs`（检测站转录，消费刀已在库）与本次新件；**未引入任何新取证事实**，期望值全部来自引擎地址/键（`0x80205/0x80206`、`0x63702665/0x6370266c`、`0x401900c8/c9`、`0x63702661`）与道序（§4 两道遍历序），非取自实现输出。
- 声明：消费窗零 REA job；未取得证据面一律显式边界（见下）。

## 未决项与边界（结构化，不猜不吞）

1. provider 链门 `[comp+0xc]→[[+0x30]]≠0` 体未逐句（§4 门形在档）→`RegionWireGates::provider_chain_bound` 显式输入；source 取 `PosCompDetect::owner_unit`（链解析结果的模型承载）。
2. `[host+0x54]` 目标持有形态＝E-0267 未决⑥→`ProximityMap::bind_region` 显式绑定；未绑定零转发（`TargetUnbound`）。
3. filter 门评价体（`[reg+0x38]` boolexpr VM 求值＝E-0211 增补P② 结构化停域）→`filter_eval` 显式供给。
4. 新格坐标量化体未档（E-0269 未决④邻域）→`region_detect_step` 的 `new_cell` 仍为调用方显式输入；**本刀不自行由世界坐标量化**。
5. 运动层分派逐边序（E-0250 沿留⑦域）不改——检测时机（位置更新尾）接线归运动域窗。
6. 白名单 15 tag 中 13 个无路由臂（路由体两臂 asm 直证）→`Routeless` 显式跳过，不作丢弃口径猜测。

## 实现范围（文件域）

- `crates/war3/src/script_runtime/tick_exec/region_wire.rs`（新件）
- `crates/war3/src/script_runtime/tick_exec.rs`（mod＋pub use）
- `crates/war3/src/script_runtime/tick_exec/events.rs`（火面两窗）
- `crates/war3/src/world_runtime/region_detect.rs`（记录接收方＋绑定面＋单测）
- `crates/war3/tests/region_event_wire_e0267.rs`（新套件）
- 证据档：`docs/evidence/e0267.md`（消费注记四）、`docs/EVIDENCE.md`（E-0267 开发列）
- 台账：`.zcode/plans/battle-parity-ledger.md`（R235）
- 零触碰零卷入＝他窗在途件（`save/content.rs`、`menuflow.rs`、`huffman/distributions.rs`、`render/lightning_strip.rs`、`fx_env/lightning.rs`、`glue/*`、`game_session/loadchain.rs`、`bin/game_client/main.rs`、`tests/*` 大批 M、`README.md`、`war3rs.ps1/sh`、`.zcode/plans/pack-gameclient-20261211.md`）。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- `region_event_wire_e0267` **5 passed / 0 failed**（隔离跑测通道 `.local/run_test_temp.sh`）：
  - `wire_leave_then_enter_fires_actions_and_reads_region`（道序 leave→enter、`trace=21`、`GetTriggerUnit`=进/出单位、`GetTriggeringRegion=0x77`、journal 四边序、窗收口）；
  - `wire_gates_skip_explicitly`（四门各一条：Routeless/TargetUnbound/NotWhitelisted/ProviderChainDown；provider 在场仅第四条走火面，`attach_key=0x401900c8`）；
  - `wire_multiregion_leave_keeps_per_record_region`（旧格两 host 分属 0x77/0x88，逐记录 region 不串、各 1 放行 1 拒）；
  - `wire_first_cell_enter_only_and_multicell_dedup`（首格 enter-only；同 host 跨两格两清零事件）；
  - `wire_aborted_detection_emits_nothing`（`record_pushed=false` 报告零交付零 `RegionEmitted` 边）。
- `cargo test -p war3 --lib region_detect` **7 passed / 0 failed**（含新增 `records_carry_call_site_host_and_region_binding`）。
- 同域回归：`region_fire_e0267` **5/5**、`battle_wsimsub_e0231` **50/50**、`battle_player_trig_geom_e0327` **7/7**；`cargo check -p war3 --lib` 零错（1 条既有 dead_code/unused 告警在他窗件 `prmaps_patrol.rs`）。
- **既有红（非本窗引入，如实记档）**：`death_source_e0263` 编译失败——其 journal-op 名称 `match` 未覆盖 `FamilyDispatch`/`Family4Patrol`/`Family4PatrolRejected` 三变体（R228 GAME-TICK-W 新增变体时未同步该套件；`journal.rs` 与 `death_source_e0263.rs` 本窗零改动，`git diff HEAD` 皆空）。
- 跑测期间他窗在途件 `save/content.rs`（LMLOAD-SAVEDGAME-W）引用 `ChunkStream` 未导入，导致 `--features render,fontraster` 组合下 lib 短暂不可编；该件非本窗文件域，未改动，如实记录（本窗套件在其实例化前的窗口内跑通，读数为准）。
