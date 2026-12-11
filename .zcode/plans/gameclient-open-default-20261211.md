# game_client 普通启动常开默认（预算缺省改无限制）2026-12-11

## 目标

用户令 2026-12-11「把这些参数去掉啊，这样跑就是要一直开着的啊」：`game_client`（不带 `--frames`/`--ms`）普通启动须常开至手动关闭，不再 120 帧／10 秒到顶自退（实例：`budgets frames=Some(120) ms=Some(10000)`、`SUMMARY presented=120 ... budget_hit=true` 后 `MENU-EXIT outcome=code`）。

## 证据 ID / 资源依赖

纯消费零新证：帧数／时长预算是本仓自产诊断旋钮（USAGE 自述 harness 面），非原版行为还原面，缺省改动依据＝用户令 2026-12-11，无需 REA 证据（AGENTS.md「不为构建配置类更改伪造行为证据」同旨）。仓内先例：`menu_preview` 交互入口缺省本就 `None/None` 常开（`crates/war3/src/bin/menu_preview.rs:84-85`）。安全性：预算消费点全部 `is_some_and`/`match`（`menuflow/window.rs:477-478`、`windowed.rs:329-330`、`headless.rs:124-129`、`render/shell.rs:366-367`），`None` 全程安全无 unwrap；全部仓内自动化调用方（11 处测试）均显式传 `--frames`，无依赖缺省预算终止的调用面；`package-milestone` 只构建不运行本程序。零 REA job、零新 E-ID、零 War3.exe 启动／attach、零运行期探针、零视觉判读。

## 实现范围

- `crates/war3/src/bin/game_client/cli.rs`：
  - `Args::default()` `max_frames`/`max_ms` 由 `Some(120)`/`Some(10_000)` 改 `None/None`（含用户令注记与 headless 提示）；
  - USAGE 两行改「default unlimited … Headless runs must pass --frames/--ms or an input-script close token, else they never terminate」；
  - 单测补断言：空参数缺省＝`None/None`（普通启动常开）；显式 `--frames 0`/`--ms 0` 同义无限制。
- `README.md`：milestone 段客户端运行口径同步（缺省常开至手动关闭；`--headless` 须配 `--frames`/`--ms` 或脚本 `close` 才终止）。

## 验证结果

- `cargo test -p war3 --features render --bin game_client`：8 passed / 0 failed。
- `cargo test -p war3 --features render --test game_client_entry`：8 passed / 0 failed。
- `cargo check -p war3 --features "render fontraster win32"`（package-milestone 编译组合）：Finished，零警告。
- 触及件 `rustfmt --edition 2021 --check`：零 diff。
- 全量未跑（多窗口令 2026-12-05）。

## 未决项

无。
