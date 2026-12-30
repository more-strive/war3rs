# 对局走时与聊天事件测试的公共摘要校验

## 认领与验收

- 认领 O-6 的两个调用方 `battle_wsimsub_e0231`、`battle_player_trig_geom_e0327` 及共享测试模块 `crates/war3/tests/common/mod.rs`。目标是合并文本摘要的行尾归一和摘要格式化逻辑。
- 复用 `tests/common::sha256`。两个现有包装均逐字节剔除 `\r`，再输出 64 个小写十六进制字符。以现有摘要文件、固定校验值及原断言为验收输入，保留原有处理口径。E-0231 和 E-0327 是回归来源。本项目基线 War3.exe 与 Game.dll 的 SHA-256 已与 `docs/EVIDENCE.md` 对合，本次工程维护无需取证或新增游戏资源。
- 入口与整局状态按 `local_ready_product_entries_three_maps` 和开局台账核对。正式入口走时、选人后的自动事件、窗口聊天命令和完整对局各自保留原验收边界。

## 实现与对局状态

- `tests/common/mod.rs` 集中提供 `sha256_lf_hex`，两个调用方复用同一实现。摘要文件和固定校验值沿用原断言。
- 以 `WAR3_REQUIRE_DOTA_CORPUS=1` 复测 SHA-256 为 `f7bbaad8…` 的 DotA v6.83d 地图。`config` 和 `main` 均完成。正式菜单 Play 和 `--map` 在自定义加载屏上命中 `unsupported-loading-screen`，停在 `WorldInitialized`，游戏时钟为零。Booty Bay 两路进入 `PLAYING`，Lost Temple 两路命中 `unsupported-slot-layout`。依据为 E-0342 N 和三图入口回归。
- E-0318/E-0328 的购买、显式区域事件与英雄登记已有局部回归。E-0327 的聊天事件匹配有独立回归。正式窗口内的选人、聊天输入到地图脚本、基地摧毁到胜负结算仍待端到端验证。

## 定向验证

- `battle_wsimsub_e0231` 100/100、`battle_player_trig_geom_e0327` 7/7、`game_client_dota_entry_e0211` 3/3、`dota_cmdbar_interact_r650` 11/11、`dota_cmdbar_cards_r655` 10/10、`game_client local_ready_product_entries_three_maps` 5/5。
- `dota_buy_hero_e0328` 8/8、`dota_purchase_e0256_e0328` 4/4。定向测试合计 148 项通过。`cargo check -p war3 --lib --bin game_client` 通过，客户端有 12 条既有警告。
- 共享 `target/debug` 中 `document-features` 的 DLL 被其他进程占用，首次链接报 LNK1104。定向套件在 `target/o6-local-match` 重跑，未修改共享缓存。全量未跑（多窗口令）。
