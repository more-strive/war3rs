# 2026-12-22 菜单开战与换选后销售订单

契约：E-0231 跳表、E-0338 G2/G3、E-0335 Q4、E-0323 OPENING-A、E-0256。三份 SHA-256 复核同 `dota-menu-sale-20261222.md`（War3.exe `4876…e0f2`、Game.dll `e04d…0c3a`、DotA v6.83d.w3x `f7bb…140c`）。正式菜单本地 `0x1c` 生产与缓冲补给仍缺，不制造记录或时钟；并行 game-ready 窗负责记录消费。本窗消费已有图档和选择接口，复用真实安装档 `testdata/WarcraftIIIFrozenThrone` 与地图。未投 REA、未启动原版。

## 问题与实现

- 原窗口提交直接把 `(record, entity)` 交给 `purchase_for_entity_gated`，在选中变化而命令卡尚未重绑时，旧酒馆格仍可消费新选实体。
- 新增独立销售域 `crates/war3/src/bin/game_client/cmd_sale.rs`：`submit(chain, plan, cell, record, seller)` 从当前 `command_plan` 找 `cell`，要求该格为 `CardCell::Sell { unit_id, .. }` 且 `unit_id == record`，并核对 `chain.selection().ids().first() == Some(&seller)`；任一失配返回 `None`（无订单、无扣款、无事件）。全部匹配才调用原 `purchase_for_entity_gated`。
- `windowed.rs` 的购买日志路径改调 `super::cmd_sale::submit(...)`，日志把 `None` 记为 `unbound-or-no-lane`。`main.rs` 仅增加 `mod cmd_sale;`，未改通用 `command_card` 实现或销售接口。
- 扩展 `crates/war3/src/bin/game_client/menu_sale.rs`：两阵营各取 E-0323 同名阵营前两座酒馆（Sentinel: `n008`/`n0GJ`，Scourge: `n01D`/`n0LH`），从 `boot_dota_lane` 的真实 PlayHandoff/WorldAssemblyStepper 起步，经真实相机投影与 `pick_script_unit_at` 拾取换选，`command_card::bind` 生成计划，读取 `selection_view` 绑定、`cmd_tooltip::build_tip_frame` 名称/费用与 `unit_cost_from_table` 实际价，校验计划格为对应 `CardCell::Sell`。

## 已通过流程

1. **两阵营真实菜单选择与格绑定**：槽 1（Sentinel）与槽 7（Scourge）均跑通 `boot_dota_lane`、开 tick gate、201 帧菜单输入、投影拾取酒馆、`select_entity`、`hud.apply_world`、`command_card::bind`；格中心命中得到 `Sell` 绑定且计划条目与 fourCC 一致。工具提示价格等于地图表价、名称非空；日志观测 `id=Hmbr/N00B...` 对应两馆首格（实际运行日志 `Hmbr`/`Uktl`，StockMax=1，Hmbr 热键 None）。
2. **余额边界与拒绝**：先以未改余额提交（槽 1/7 开局金缺失、木 0，均 gate 8）；再受控 `SetPlayerState` 构造 `gold-1`（gate 8）、足价（成功）。不足时 `sold=0`、无扣款、无发射、单位数不变；足价成功扣金至 0，SELL 三触发器分发、一个动作成功返回，世界新增单位 `owner=slot`、`obj_id=record`，场景 `update_script_units` 后 `draw_instances` 含该实体，`hud.apply_world` + 重绑后选择投影与主选一致。耗尽后原格重提仍 gate 8 且无新增/发射。
3. **失配零副作用**：在足价余额下，换选到同阵营第二座酒馆但尚未重绑 HUD 时，以旧 `seller/record/plan` 提交返回 `None`；再验证空计划、错误 `record`、错误 `cell` 均返回 `None`，且世界单位数与金值不变。此类失配覆盖主选、格种类/记录与格号三类条件。
4. **同阵营第二酒馆换馆购买**：投影拾取并选中 `n0GJ`（槽 1）/`n0LH`（槽 7），`hud.apply_world`、重新 `command_card::bind` 后绑定数与格计划非空，`record2 != record`；工具提示费用/名称与地图表一致；用该馆实际价受控置金后 `submit` 返回 `Completed`、扣价精确、单位数 +1、新英雄归属槽位与 `obj_id=record2`、余金为 0，场景实例包含新英雄。日志：槽 1 `tavern=n008->n0GJ hero=EntityId(2147483902) xy=(-7168,6464)`；槽 7 `tavern=n01D->n0LH hero=EntityId(2147483902) xy=(-6656,6464)`。
5. **回归**：`dota_cmdbar_interact_r650` 9/9、`dota_purchase_e0256_e0328` 4/4、`dota_sale_hero_hud` 1/1、`dota_cmdbar_cards_r655` 10/10 均通过。

## 未通过/未覆盖与边界

- 未驱动真实 OS 窗口事件（鼠标/热键消息到 UI）、GPU 呈现与打包；鼠标与热键提交共用本一致性函数，但热键按格 routing 由通用卡窗负责，未由本窗新增测试。
- 真实开局金币/木材写方缺失，测试中足价余额由受控 `SetPlayerState` 提供（仅作为购买车道输入，不声称原版开局值）。不伪造 `GameReady`/Live/时钟。
- 买前真实悬停（名称/条件/说明/价格/热键/禁用态/库存态）、库存不足拒绝与库存刷新、购买者范围、已有英雄数量限制、脚本模式限制仍为缺口（依据见 `dota-sale-entry-20261222.md`、`dota-gold-branch-20261222.md`）。当前只验证命令卡计划与选中/fourCC 绑定一致性；不推断原版帧间行为或堆叠优先级。
- 未改 `command_card`、渲染器、HUD 皮肤与肖像；未跑全量（多窗口令）。

## 验证

`WAR3_REQUIRE_DOTA_CORPUS=1 CARGO_PROFILE_TEST_DEBUG=0 cargo test -p war3 --bin game_client dota_menu_sale_from_cursor -- --nocapture` → 1 passed；`cargo check -p war3 --bin game_client` 及测试目标编译通过（既有 warning）。全量未跑（多窗口令）。
