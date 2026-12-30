# 通用区域事件的位置更新接缝

## 认领与基线

- TR-BATTLE / E-0267，2026-12-30 领取。文件域为世界帧的行走推进站、区域执行接缝和定向合成用例。基点 `2ce80a508`，哨兵 `SENTINEL: clean`，工作树清洁。购买、网络槽带、聊天派发归各自任务。
- 本机 `Get-FileHash` 核对 War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，均与 EVIDENCE 基准一致。

## 写码前证据契约与验收

- E-0267 §4 Job F/G（`evidence/raw/out-20261117120948-r3b-region-f-final-7d3y.json`、`out-20261117121248-r3b-region-g-close-onm3.json`）的 `FUN_6f11c150` 由位置变更后的格差驱动，同格零事件。旧格剩项先走 leave，新格剩项后走 enter。同区域跨多格依既有检测器去重。按既有解析器读取 `content[].text` 中的 `normalized_result`。
- E-0267 §4/§6 Job B/F 和 E-0263 §3 确定 `[entry+0x30]` 宿主→槽 8 白名单→`[host+0x54]` 绑定→区域槽 6 路由。`FUN_6f0425e0/2630` 受 `[comp+0xc]→[[+0x30]]` provider 门约束，源是 `PosCompDetect::owner_unit`。火面匹配 `[reg+0x34]` 区域，非零 `[reg+0x38]` filter 由宿主求值，源活性门沿原执行域传入。
- E-0250 增补六 C18/C20 的产品入口为 `WorldEntryChain::frame` 内的 `ChainHostBridge::motion_due_batch` → `UnitWalkRuntime::advance`。沿用 `TickExecCore::unit_position` 读穿行走 provider，实际位置发生变化时走 `region_detect_step`。E-0327 C7 / E-0231 WS16 的 `world_to_region_cell` 是区域几何的既有量化，E-0267 检测站的输入仍由宿主显式换算。同步执行结束后可以读取动作结果和脚本全局变量。
- 合成用例用普通 `hpea` 和脚本创建区域。连续行走覆盖同格位移零事件、跨入一次、区域内停留零重复、独立跨出一次、相邻区域 leave→enter，以及源失效与过滤拒绝各零动作。交叉核对实际位置读数、检测报告、分发结果和 JASS 全局变量。DotA 两套兼容回归另报，只核对其显式发射之后的地图脚本行为。

## 实现与交付接口

- 在 `crates/war3/src/world_entry/drive.rs` 的行走推进站读取 `WorldTickHost::region_position_tracking`。`tick_exec/region_wire.rs` 通过 `TickExecCore::unit_position` 读取推进前后位置，释放行走运行时借用后，按宿主顺序将有位移的组件交给 `region_detect_step`。既有 `wire_region_detect`、`emit_region_event` 继续负责记录路由、分发与脚本动作。这里在一次行走推进之后统一读取位置，再开始执行动作。多组件的原版逐边调度顺序仍归 E-0250 的未决面。
- 后续端到端用例可经 `WorldEntryChain::frame` 驱动，读取 `WorldEntryChain::unit_position` 和宿主追加的 `RegionPositionReport { unit, previous_position, position, cell }`。`cell.detect` 含格变更和检测记录，`cell.wire.deliveries` 含逐记录处理、事件分发与动作结果。脚本动作执行后可通过 `script_exec_mut().global(...)` 取读数。
- 正式宿主需为每局维护 `ProximityMap` 的格条目与标志，以及 `[entry+0x30]` 宿主到 `[host+0x54]` 区域句柄的绑定。需供给每个跟踪组件的 ID、`PosCompDetect`（`gate_a8`、现行格、源单位句柄）、provider 链门和源活性，维护其随局创建、变化与移除。还需供给检测站坐标转格和非零过滤器句柄的求值结果，接收位置与事件报告。正式客户端的这些输入尚待接入，默认宿主钩返回 `None`。
- 本次位置触点为 `UnitWalkRuntime::advance`。`SetUnitPosition`、出生和购买等独立写位站仍需各自接续。合成宿主沿用 `player_trig_geom::world_to_region_cell` 与 `RegionAddCell` 同源的地形下界，作为测试输入覆盖 E-0267 的显式坐标转换面。现成走路测试夹具和 `ProximityMap` 用于会话、地图及空间数据供给，新增用例挂入 `motion_wire_e0250`，沿用 O-3/O-8 的测试子模块做法。

## 验证结果

- 合成地图场景使用 `war3.mpq` 内的 `(2)BootyBay.w3m` 作为会话底座，通过现有 `EffectiveStore` 覆盖 `war3map.j`，沿既有 MPQ 资源层读取 `common.j`、`blizzard.j` 和单位数据。区域及触发器由用例创建。使用显式合成到达半径 4 世界单位，使停点落在各目标格内。
- `ordinary_walk_drives_region_events_and_script_actions` 通过。每次报告前后坐标与世界入口读数一致。同格位移零事件，跨入一次留下脚本计数 `1`，原地停留和同区域跨格均无重复。相邻区域转换按 leave→enter 执行后计数为 `121`，单独跨出一次后为 `1212`。动作读回源、区域和 `GetUnitX`。源失效报告 `SourceInvalid`，过滤拒绝计一次并短路，两者均零动作。过滤布尔值由合成宿主供给。
- `cargo test --offline -p war3 --no-default-features` 的定向套件 `motion_wire_e0250` 7/7、`region_event_wire_e0267` 5/5、`region_fire_e0267` 5/5、`battle_player_trig_geom_e0327` 7/7 通过。
- DotA v6.83d 地图 SHA-256 `f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c`。同次定向运行设置 `WAR3_REQUIRE_DOTA_CORPUS=1`，`dota_buy_hero_e0328` 8/8、`dota_purchase_e0256_e0328` 4/4。两套覆盖地图侧区域谓词、显式区域进入后的英雄登记和相关脚本动作。普通单位实际位移驱动区域派发由合成场景覆盖。
- `cargo check --offline -p war3 --lib --no-default-features` 通过（既有 `WtsTable::into_entries` 未使用告警）。默认特性检查在共享 `target/` 链接依赖时遇到 MSVC `LNK1104`，改用 `cargo check --offline -p war3 --lib --target-dir target/region-position-check` 通过。全量未跑（多窗口令）。
