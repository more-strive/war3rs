# DotA 初始黄金脚本分支 20261222

契约 E-0328、E-0245、E-0211、E-0231。目标：确认真实地图开局写金币的脚本依赖链，避免在缺口上补币或假定槽状态。复用 `tests/dota_lane::read_dota_script` 读取原始 `war3map.j`，只读脚本与默认菜单车道。

## 证据事实（真实脚本解析）

- `main` 调用 `Z91`（约 8314-8445 行）：`set ZB1=TAI(OO)`、`set ZA1=TAI(AO)`；`TGI=1..5` 循环中，`if(T3I(BO[TGI]))then call SetPlayerState(BO[TGI],PLAYER_STATE_RESOURCE_GOLD,(4375/ZB1))`、`SetPlayerState(...,PLAYER_STATE_RESOURCE_LUMBER,0)`；`CO[TGI]` 对应 `4375/ZA1` 与木材 0。玩家数组 `BO[0..5]=Player(0..5)`、`CO[0..5]=Player(6..11)`。
- `T3I(T4I)` 仅当 `GetPlayerSlotState(T4I)==PLAYER_SLOT_STATE_PLAYING` 且 `GetPlayerController(T4I)==MAP_CONTROL_USER` 为真。
- `TAI(f)`：`set bj_forceCountPlayers=0; call ForForce(f,function T9I); return bj_forceCountPlayers`；`T9I` 对 `GetEnumPlayer()` 若 `GetPlayerSlotState(...)==PLAYER_SLOT_STATE_PLAYING` 且非观察者 13/14 则 `bj_forceCountPlayers += 1`。
- 脚本 `config` 为槽 1,2,3,4,5,7,8,9,10,11 调 `SetPlayerController(Player(slot), MAP_CONTROL_USER)`；产品 `players_state` 由该配置写入 USER(0)。
- 产品侧 `ForForce` 只把回调压入 `forforce_pending`（`native/collections.rs`），需 `drive_forforce`（`runtime.rs:680`）清理；`run_main_at_world_start` 期间未自动驱动。`GetPlayerSlotState` 读 `map_host.slot_states`，默认 0（EMPTY）；`GetPlayerController` 读 `players_state`（配置后为 USER）。因此默认车道 `T3I` 为假、写金分支不进入，`player_state(slot,1)` 为 `None`，不会除零。
- 诊断注记：曾尝试仅在测试中注入 `slot_states=PLAYING`，由于 `config` 已置 controller=USER，使 `T3I` 变真而 `TAI` 的延迟 `ForForce` 未执行、`bj_forceCountPlayers=0`，`4375/0` 触发地图 `main` 除零失败（`Blocked { detail: "exit code=7 (division-by-zero)" }`）。该注入属于伪造产品状态，已从共享 `tests/dota_lane/mod.rs` 移除；当前无任何测试或产品路径注入槽状态或金币。

## 实现与测试

新增 `crates/war3/tests/dota_gold_branch.rs`（不改生产行为）：

1. `gold_write_sites_depend_on_slot_state_controller_and_forforce_count`：解析真实脚本函数体，断言 `Z91` 的 `TAI(OO)/TAI(AO)`、`T3I` 分支、`4375/ZB1`、`4375/ZA1`、木材 0 调用；`T3I` 的槽状态与控制器双条件；`TAI/T9I` 的 `ForForce` 计数；`config` 为 10 个槽设置 `MAP_CONTROL_USER`。
2. `default_menu_lane_keeps_slot_state_empty_and_has_no_gold_write`：启动真实菜单默认车道（`boot_dota_lane`、开 gate、推 0..=241 帧 25ms），经 JASS bridge 调 `Player`/`GetPlayerSlotState`/`GetPlayerController`，断言槽 1 与 7 的槽状态为 0（EMPTY）、控制器为 0（USER），`core.player_state(slot,1)==None`。日志观测 `phase=WorldInitialized`、`game_ms=0`。

## 结果与未通过/缺口

- 已通过：真实脚本写金站点与条件链审计；默认真实菜单车道不写金币、不除零；槽状态/控制器/延迟 `ForForce` 因果关系固定为测试。
- 缺口：产品无 `GetPlayerSlotState` 的 PLAYING 写方（E-0245 未决④；仅 `RemovePlayer`/`SetPlayerResult` 写 2），`ForForce` 同步/延迟回调语义与 `drive_forforce` 在开局 `main` 的调用时机未证，导致真实开局金币/木材分支无法进入；不补造槽状态、不驱动伪造回调、不硬编码初始金币。脚本模式/购买者限制因此仍无法在真实开局链验证；地图其余 SELL 逻辑未改。
- 未跑全量（多窗口令）。

## 验证

`WAR3_REQUIRE_DOTA_CORPUS=1 CARGO_PROFILE_TEST_DEBUG=0 cargo test -p war3 --test dota_gold_branch -- --nocapture` → 2 passed / 0 failed；`cargo check -p war3 --bin game_client` 及测试目标编译通过（既有 warning）。
