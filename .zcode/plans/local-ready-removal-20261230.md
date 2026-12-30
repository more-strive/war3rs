# 装载等待参与者移除（2026-12-30）

- 状态：已收刀，定向验证通过，原版一致性验收沿留；基点 `6638acbbdcf0e74e8f0298aa6bc77b0a2cbc532f`。
- 目标：补齐 NetClient 移除参与者后的全员装载检查。仅完成回执触发检查会使等待离开者的参与链无法推进；消费原版另一 caller `FUN_6f8620e0`。
- 证据：E-0344 事实3/4（摘链、通知门与全员检查），E-0341 事实㊴（0x17 四参通知与尾调用顺序），E-0342 D1/D2（0x1c 记录）。War3.exe SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，Game.dll SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`；本轮实算一致。
- 资源/REA 依赖：复读 E-0344 三件已登记 raw 的 normalized_result、既有摘要与解析器，E-0341 ㊴所引 ev26-b raw；无新 REA job，不运行或 attach 原版。无新增资产依赖。
- 公共项检查：已读 CONVENTIONS §1/2/4、ARCHITECTURE_OPTIMIZATION（本刀无新命中优化候选）。复用 `LocalReadyEdge` 参与链、`WorldEntryChain::consume_local_ready_edge`、`game_ready_record`；不复制 0x1c 构造/状态门。测试复用 `tests/common::sha256` 和既有 Booty Bay 装载辅助。按职责把移除编排置于 `world_entry/local_ready/removal.rs`。
- 文件归属：本任务记录、`docs/tracks/tr-battle.md` 认领/前沿短注、`docs/evidence/e0344.md` 消费记录及 `docs/EVIDENCE.md` 对应短引用、`world_entry/local_ready.rs` 模块声明、`world_entry/local_ready/removal.rs`、`tests/world_entry_e0231.rs` 模块声明及 `tests/world_entry_e0231/local_ready_removal.rs` 定向移除测试。若核对证明需要新增证据则登记阻塞，不猜测实现。

## 契约与验收

1. 输入显式供给被移除节点的 pid、`[rec+0x44]`、传给 lag 清理体的原 `param_1`、通知原 `param_2`、会话 game id 与 `[sess+0x160]` 原值。`param_1` 经清理接口原样交付，不推断业务含义；pid 仅作既有模型节点身份，不从地图槽号推算。
2. 保序移除一个已登记参与者；调用序为流/lag 清理接口 → 参与链摘除 → 玩家表/StartPlayer/HandoffReady 清理接口 → 可选 `0x17` 通知 → `FUN_6f85bf40` 接口 → 仅会话态6执行现有全员检查。辅助域的实际存储由调用方持有，不用空实现冒充完成。
3. 通知门为「移除者不是本机记录，或 `[sess+0x160]==0`」。保留四个原始通知字段及其顺序，不给未证明字段臆造业务含义。
4. 剩余玩家全完成且非空 → 恰一条原有 0x1c，状态6→7；仍未齐 → Waiting；空链不发；非6态仍执行移除与通知，但不运行全员检查。未知/重复 pid 显式无操作（工程安全边界，不外推原版无效指针语义）。
5. 回归覆盖通知门四组合、状态4/5/6/7、头/中/尾摘除、同一 pid 重复移除、移除后迟到回执、移除与回执交错、事件/清理顺序及0x1c帧消费。

## 未决与范围

- 本轮交付会话模型层编排；不接 LAN/BNET 线上离队事件，不声称完整玩家退出/释放功能或原版一致性验收完成。
- 流释放、lag 清理、玩家表/辅助链和 `FUN_6f85bf40` 通过必实现接口交还所有者；未知业务名保持地址/字段原名，不添加默认行为。
- 验证计划：新移除测试与 `world_entry_e0231`、`chain_live_e0231`、`netsession_e0231` 同域定向回归；触及 crate lib check；既有 E-0344 证据解析复核；仅改动 Rust 文件 rustfmt。全量未跑（多窗口令）。

## 验证结果

- `cargo check -p war3 --lib --target-dir target/prefs-registry-probe-20261230`：退出0，`Finished dev profile`（9.04s）；日志 `.local/local-ready-removal-20261230/check-final.log`。
- `cargo test -p war3 --target-dir target/prefs-registry-probe-20261230 --test world_entry_e0231 --test chain_live_e0231 --test netsession_e0231 --test evidence_index_format`：退出0；分别19/10/11/6项通过，合计46通过、0失败，含新增7项。覆盖移除触发后0x1c帧消费、走时门打开、刷新前后状态矩阵、通知四组合与四参/清理入参原值、头中尾摘链、空链、迟到/重复回执和本机报告身份/幂等位保持。日志 `.local/local-ready-removal-20261230/tests-final.log`。
- `python -I -X utf8 evidence/parsers/e0344_local_player_chain.py --check`：退出0，`CHECK OK same-hash`；摘要仍为 `5cc4f94a88e558b2faf64701be4f6356c043430ca9acc28c44836c3bcf7c3d43`，谓词/站点失败均0；日志 `.local/local-ready-removal-20261230/evidence-check.log`。
- 仅改动的4件 Rust 文件定向 rustfmt；证据索引行只更消费引用，状态仍为部分证据/部分。
- 测试构建附带既有 `game_client` 的12条未使用项/导入警告，本刀未触碰这些文件。**全量未跑（多窗口令）**。

