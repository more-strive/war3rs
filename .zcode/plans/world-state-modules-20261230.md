# 世界状态模块拆分

## 认领与范围

- 基点 `215f1e537`，认领 O-2 的 `crates/war3/src/world_state.rs` 及架构、审计台账对应登记。单位运行期读面、存档捕获与恢复、内联测试分别迁入子模块。世界快照聚合、玩家槽、选择模型和战斗摘要留在入口，现有 `world_state::` 路径继续可用。
- 按 `docs/CONVENTIONS.md` 核查公共项与调用点。迁移后的单位投影继续读取 `TickExecCore::units`、`TickExecCore::unit_position`、`spell::ability::get_level` 与 `hero::attrs::get_hero_{str,agi,int}`；存档编排继续使用 `save::SavegameContent`、`WorldEntryChain` 访问器、`tick_consumers` Timer 类型及 `TrigObj`。这两类职责分别为读侧投影和状态写回，各有既定数据源。

## 证据与验收

- 原版身份与 E-0001 一致。War3.exe SHA-256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，Game.dll SHA-256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。
- 单位投影沿用 E-0253 U-D3 / E-0250 C20 的活记录与位置读穿，E-0310 的能力隐藏位与等级，E-0318 的单位属性和 E-0308 的英雄属性，供 E-0333 HUD 消费。存档沿用 E-0211 触发器字段、E-0231 会话与 Timer 域、E-0338 读档入口及既有模型边界。对照 `docs/evidence/e0253.md`、`evidence/summaries/e0231-timerdomain.txt`、`evidence/summaries/e0338ev4-lmload-ev.txt` 和既有存档任务记录 `plan-save-restore-20261116.md`。无新增资源或 REA 依赖。
- 逐段核对基点，保留投影缺省、活性过滤、恢复拒绝门与写回顺序。定向覆盖世界快照、单位读侧、选中单位、命令卡、存档写读续跑与菜单读档。真实窗口交互与原版运行期验证沿留。

## 实现与验证

- `world_state.rs` 从 1195 行降至 467 行。新增 `unit_views.rs`（223 行）、`savegame.rs`（431 行）和 `tests.rs`（93 行）。入口显式再导出原类型和函数。存档捕获和快照聚合共用入口的 `entity_summary`。
- 由基点 Git blob 按原区块生成对照代码，加入预期模块边界、导入、再导出及测试缩进调整后交由 `rustfmt`。四文件逐字节比对与 `rustfmt --check` 均通过。
- `cargo check --offline -p war3 --lib --bin game_client` 通过，12 条警告与基点一致。`cargo test --offline -p war3 --lib -- world_state::tests` 拆分前后均为 4 通过、0 失败、0 忽略。
- 设置 `WAR3_REQUIRE_DOTA_CORPUS=1`，以 `cargo test --offline -p war3` 逐一指定下列 `--test` 目标并启用 `--no-fail-fast -- --show-output`。改前改后通过数一致，无失败、忽略或 `SKIP_ENV`。

  | 套件 | 通过 |
  |---|---:|
  | `world_state_e0212_e0229_e0231` | 5 |
  | `world_read_units_e0253` | 5 |
  | `battle_hud_selinfo_e0333` | 13 |
  | `dota_cmdbar_cards_r655` | 10 |
  | `save_restore_p2` | 8 |
  | `menu_lmload_savedgame_e0338` | 6 |

- 日志与对照脚本位于 `.local/world-state-modules-20261230/`。全量未跑（多窗口令）；真实窗口交互和原版运行期未验证。本轮无新增待取证项。
