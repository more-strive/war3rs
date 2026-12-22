# DotA 单位售卖库存与 PostSale 20261222

目标：在既有酒馆售表、购买执行域与菜单起步链上继续补齐证据已闭合的单位库存路径：完成购买后按 `SellItem_PostSale@0x6f3e80e0` 扣减显式单位库存槽、按需起补货计时并置售罄位；地图 `AddUnitToStock` 原语按 `SellItem_AddItemToStock2@0x6f3d92f0` 同步上架到同一 12 槽库存模型；`UnitBalance.slk` 的 `StockMax/StockRegen/StockStart` 作为显式默认值供给。开局酒馆初始库存与库存预检门仍按证据缺口保留，不伪造。

## 证据与实现

- 证据：
  - `evidence/parsers/_dump/e0256-k/0x6f407f90.c`：落地非 0 支调用 `FUN_6f3e80e0(order_id)`，位于 `[player+600]+=1` 后、`FUN_6f46f440('Aneu')` 与发射前。
  - E-0309 增补二 / `evidence/summaries/e0310-e0309-e0308-e0247-closure.txt`：`SellItem_PostSale@0x6f3e80e0` 全文；12 槽 `+0xCC` id、`+0x98` 售罄位、`+0x100+0x10i` 值对象、`+0x1C4+0x1Ci` 计时器；自槽 11 向下首个同 id 槽，软减 1.0 后夹取写入；仅当未 armed 且余时 0.0 时 arm(stockRegen)；`|stock| < 0.001`（`0x3a83126f`）置售罄位；空 id/未知 id/查无槽无动作；`0x6f3e4860` 为展示刷新（产品未建模）。
  - 同摘要 `SellItem_AddItemToStock2@0x6f3d92f0` 全文：计数 0→槽 0，否则 `[0,count)` 首个同 id / 年龄最大槽；`max∈{0,-1}` 用默认上限；清售罄位、cancel、`|new_max-stock| >= 2.0e-7` 重臂；`cur==0` 置售罄位；全槽年龄 +1、落槽清 0；登记按钮 `0x6f359a80`，调 `0x6f3e4860`。
  - E-0318 Q4：`AddUnitToStock 0x6f1da610→0x6f3f82f0/0x6f46f440→0x6f3d92f0`，`0x6f3f82f0` 同用于 `SetUnitTypeSlots/RemoveUnitFromStock`；`AddUnitToAllStock 0x6f3d94b0`、`RemoveUnitFromStock 0x6f40ec30`、`RemoveUnitFromAllStock 0x6f40ec90` 只登记高层调用链，体级未转录。
  - `crates/war3/src/world_runtime/item/shop.rs` 既有 `ShopStock` 已按同一 12 槽布局/判据实现物品侧 `post_sale` 与 `add_item_to_stock`，本刀复用单源模型，不复制第二套数值逻辑。
  - `Units\UnitBalance.slk` 列映射 `stockmax/stockregen/stockstart → StockMax/StockRegen/StockStart` 已在 `cmd_prices.rs` 登记；真档读数 12 售出英雄 `stockMax=1/stockRegen=6/stockStart=15`，仅作为默认值供给，不据此自动灌开局库存（初始化语义未证）。
  - 未投新 REA job；未启动 War3.exe/Game.dll；未做截图/OCR/视觉推断。
- 生产改动：
  - `crates/war3/src/script_runtime/tick_exec/purchase.rs`：新增 `SellStockDefaults { stock_max, stock_regen, stock_start }`、`SellStock { shop: ShopStock, defaults }`（`new/register_defaults/defaults_of/add_unit_to_stock/post_sale`）与 `SellStockRegistry`；`TickExecCore` 新增 `sell_stocks`、`unit_stock_defaults` 与 `register_sell_stock/sell_stock/sell_stock_mut/add_sell_stock_unit/set_unit_stock_default/unit_stock_default/post_sale_sell_stock`；`execute_purchase` 在 `PostSaleRecorded` 站前调用 `post_sale_sell_stock(request.seller, order, true)`（完成路径已过训练族门，known=true；无库存/无同 id 槽/未登记默认值均无动作），站序枚举/顺序保持不变。模块头与站注更新，库存预检门/展示刷新/单位移除体缺口如实登记。
  - `crates/war3/src/script_runtime/tick_exec.rs`：`TickExecCore` 增 `sell_stocks: SellStockRegistry` 与 `unit_stock_defaults: BTreeMap<u32, SellStockDefaults>` 字段、初始化与 `SellStock/SellStockDefaults` 导出。
  - `crates/war3/src/script_runtime/unit_attrs_natives/q4.rs`：`AddUnitToStock` 保留既有 `appearance::add_unit_to_stock` 外观记录并兼容既有测试；在售表面登记时调用 `core.add_sell_stock_unit(u, unit_type, current, max, defaults)`，默认值查 `unit_stock_default(unit_type).unwrap_or_default()`（未安装退 0，同未装载先例）。`Appearance` 仅记录到 `UnitAttrState` 的旧路径不被删改。
  - `crates/war3/src/world_entry.rs` + `crates/war3/src/world_entry/script.rs`：`WorldEntryChain` 增 `unit_stock_defaults_supply` 与 `install_unit_stock_defaults/unit_stock_defaults`，脚本车道在场即绑定、未在场存链级、重装自动绑定（与 `unit_init_table_supply` 同形）。
  - `crates/war3/src/bin/game_client/cmd_prices.rs`：`install_costs` 合并表后抽取 `stock_defaults_from_table` 并安装到链；新增 `stock_defaults_from_table`（fourCC 大端 id，三键全缺跳过，缺键退 0）及单测。
  - `crates/war3/tests/dota_sale_entry_e0256.rs`：新增 5 个定向测试（显式槽售后扣减/arm/售罄、自槽 11 向下查槽且已 armed 不重臂不改余时、0 库存再售得 −1 不置售罄、拒绝购买库存不变、`AddUnitToStock` 原生桥同步 `SellStock` 并保留外观记录）。
- 未改：其它窗口的 `match_menu.rs`、`session_hud.rs`、`top_hud_tests.rs`、`world_build.rs` 及 `dota_lane/mod.rs`（未暂存/未提交）；未改 `command_card`/通用命令卡/HUD 实现。

## 已通过流程

1. `cargo test -p war3 --test dota_sale_entry_e0256 -- --nocapture` → 8 passed / 0 failed（原有 3 个 + 新增 5 个）。测试驱动真实 DotA 车道与 `summary_sellunits()[0]` 售表首项，不硬编码英雄列表/金币/出生位置：
   - `post_sale_decrements_explicit_unit_stock_and_arms_restock`：`add_sell_stock_unit(tavern, hero, 1, 1, defaults)` 建槽后购买完成；槽库存 1→0、售罄位置位、`restock_armed=true`、`restock_remaining=6.0`。
   - `post_sale_scans_slots_from_top_and_keeps_running_timer`：同 id 落槽 3/8 且槽 8 已 armed remaining=5；购买后槽 8 2→1、槽 3 保持 2，remaining 仍为 5。
   - `post_sale_below_zero_does_not_set_sold_out`：槽库存 0 再售得 −1.0、不置售罄位、arm 起计时（V1d 语义）。
   - `rejected_purchase_leaves_unit_stock_untouched`：`sell_gate_code=8` 拒绝后库存结构与值逐字段相等。
   - `add_unit_to_stock_native_bridges_into_sell_stock`：经 `core.try_call("AddUnitToStock", ...)` 后 `SellStock` 槽 0 id/库存/上限/年龄正确、其余槽年龄 +1、未售罄/未计时；同时 `unit_attrs` 记录 `stock_units[hero] == (1,1)`。
2. 同域回归：`dota_purchase_e0256_e0328` 4 passed；`dota_sale_hero_hud` 1 passed；`dota_cmdbar_interact_r650` 10 passed；`cmdbar_sell_art_r532` 3 passed；`dota_cmdbar_cards_r655` 10 passed。
3. `cargo test -p war3 --bin game_client stock_defaults_from_table` → 1 passed（`parse_balance_into`→`stock_defaults_from_table` 读 `Hmbr=1/6/15`、`H000=3/0/0`）；`dota_menu_sale_from_cursor` → 1 passed（Sentinel/Scourge 两酒馆切换/真实点击路径）。
4. `cargo check -p war3 --bin game_client` → Finished（仅既有 warning）。

## 未通过/未覆盖（证据缺口）

- 开局酒馆初始库存不自动灌槽：`Sellunits`/`UnitBalance.slk` 启动时写入单位 `'Aneu'` 能力 `+0xCC` 槽的引擎初始化体未登记；`opening_tavern_has_no_script_stock_override` 只证脚本无覆盖。现产品在显式 `register_sell_stock`/`AddUnitToStock` 前库存为空，购买仍可完成（购买核无库存预检门）。
- 单位库存预检门（无库存/补货中拒绝）未证且未实现：`FUN_6f407f90` 未含库存检查，保险起见不套物品 `SellGate`；因此“库存不足购买失败”验收项目前是缺口而非伪造通过。
- `RemoveUnitFromStock 0x6f40ec30`、`SetUnitTypeSlots 0x6f4178e0`、`AddUnitToAllStock 0x6f3d94b0`、`RemoveUnitFromAllStock 0x6f40ec90` 体级未转录（仅有 E-0318 高层调用链/计时与槽形旁证），未接入 `SellStock`；地图脚本的 7 个 `RemoveUnitFromStock` 调用点对应产品库存槽目前不会删除。
- `SellItem_PostSale` 末尾 `0x6f3e4860` 展示刷新与补货计时器事件循环未建模（`restock_armed/restock_remaining` 仅字段承载）；按钮售罄禁用态/库存 tooltip 文本证据未登记，未做。
- 购买后英雄登记仍止于 `IsUnitInRegion 0x6f1e8a30`/核心 `0x6f0427f0` 未展开（E-0318 Q5）；槽状态写方/默认金币、已有英雄限制与脚本模式限制、重复点击订单去重证据缺口未变。
- 未运行全量测试/构建（多窗口令），未打包、未推送、未创建 worktree，未运行 OS 窗口/GPU/原版进程。

## 验证

`WAR3_REQUIRE_DOTA_CORPUS=1 CARGO_PROFILE_TEST_DEBUG=0 cargo test -p war3 --test dota_sale_entry_e0256 -- --nocapture` → 8 passed / 0 failed；关联套件与 bin 定向测试如上全过；`cargo check -p war3 --bin game_client` 通过；全量未跑（多窗口令）。
