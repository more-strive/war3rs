# WSIM 警告清理微刀（prmaps_patrol 未用变量）2026-12-11

## 目标

`./war3rs.ps1 package-milestone` 打包编译余一警告：`prmaps_patrol.rs:257` 未用变量 `erefs`。消警且零行为改动。

## 证据 ID / 资源依赖

纯消费零新证：E-0231（FUN_6f0fa7b0 逐指令转录，WSIM-EV 系列详情档）既有已入库证据。原 0x6f0fa822 站只读 `[esi+0x38]`（实体代数）；引用数 `[esi+0x3c]` 在后置站（0x6f0fa88f 摘链支递减／0x6f0fa892 复检站）各自重取——源码本就如此分取，`erefs` 绑定在该站确属多余。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 实现范围

- `crates/war3/src/world_runtime/world_sim_sub/prmaps_patrol.rs` 行 257：`let &(egen, erefs)` → `let &(egen, _)`；站头注释补「本站只读代数，引用数 [esi+0x3c] 后置站各自重取」。一行改动零行为。

## 验证结果

- `cargo check -p war3 --lib`：Finished，零警告。
- `cargo check -p war3 --features "render fontraster win32"`（package-milestone 编译组合）：Finished，零警告。
- `cargo test -p war3 --test battle_wsimsub_e0231`：55 passed / 0 failed。
- 触及件 `rustfmt --edition 2021 --check`：零 diff。
- 全量未跑（多窗口令 2026-12-05）。

## 未决项

无。
