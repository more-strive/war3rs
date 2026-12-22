# DotA 销售订单入口 20261222

目标：复核购买资格、库存、重复请求。E-0256 增补十/十一 `evidence/parsers/_dump/e0256-k/0x6f407f90.c` 显示购买核先按无符号 id 过滤保留事件（`uint id < 0xc` 或 `id == 0xd01c1`）并查 `FUN_6f66ec30` 训练族门，未过即透传基类 `FUN_6f406410`，之后才扫描 12 槽售表（`+0xCC`）。原产品顺序先扫描售表、再查族门，且族门拒报命中槽；保留 id 进入错误售表还会被记为售表命中。按 dump 站序改为先过滤保留键/族门，命中前拒零新增、零扣款、零事件、不报命中槽。

## 证据与实现

- 证据：E-0256 增补十/十一（`0x6f407f90` 体级站序、`FUN_6f66ec30` 族门、基类透传）、E-0328 SELL 事件、E-0323 OPENING-A 酒馆售表、E-0318 Q4 单位库存原语、E-0310/E-0309/E-0308 库存静态核。War3.exe/Game.dll/DotA w3x 三份 SHA-256 与 `dota-menu-sale-20261222.md` 同源；未投新 REA，不启动原版。
- 生产改动 `crates/war3/src/script_runtime/tick_exec/purchase.rs`：`execute_purchase` 在售表存在检查后、`find_slot` 前执行 `let order = request.unit_id as u32; if order < 0xc || order == 0xd01c1 || !request.family_gate_ok { rejected(FamilyGate, None) }`；`PurchaseRejection::FamilyGate` 文档更新为保留键或族门，模块头站序改为「保留键与族门过滤→售表扫描」。其余买家/门/扣款/产出/SELL 发射站不变。
- 新增 `crates/war3/tests/dota_sale_entry_e0256.rs`：复用 `tests/dota_purchase/harness.rs` 真实地图购买车道与 `assert_rejected`，用被保留 id 污染过的售表验证站序与重复请求稳定性；解析真实 `war3map.j` 审计单位库存脚本调用；检查开局酒馆无脚本库存覆盖。
- 未改 `command_card`、E-0328/E-0333/E-0335 上游输入与 HUD 实现；库存行为在证据不足处保持缺口。

## 已通过流程

1. `reserved_orders_never_reach_the_sell_table`：售表故意写入 `[0, 1, 11, 0xd01c1]`。对 `id=0,1,11,0xd01c1`（族门真）及 `id=12`（族门假）逐项请求两次，均 `Rejected(FamilyGate)`、`slot=None`、`sold=0`、`charged=None`、无 SELL 发射、世界单位数与金币不变；`id=12,0xd01c0,0xd01c2,i32::MIN`（族门真）均落到 `SellTableMiss` 且 `slot=None`，证明 12 与高位 id 正常进入售表扫描而未误计命中。同请求重复提交无累计副作用。
2. `dota_unit_stock_call_sites`：真实 DotA 6.83d 脚本函数体调用统计 `AddUnitToStock=16`、`AddUnitToAllStock=0`、`RemoveUnitFromStock=7`、`RemoveUnitFromAllStock=0`，并断言存在 `GetSoldUnit`。逐调用点日志显示使用集中在 `GK1/GM1/GN1/GY1/HB1/HC1/VU2/XI2/main`，属于模式/英雄等级轮换和开局预置，未发现开局酒馆售表库存门控脚本。
3. `opening_tavern_has_no_script_stock_override`：默认菜单起步后 `unit_attrs().all_stock` 为空；若解析到酒馆记录，其 `stock_units` 为空，说明开局酒馆库存没有脚本侧覆盖来源。

## 未通过/未覆盖（证据缺口）

- 单位售卖的实时库存门（无库存拒绝、购买后扣库存/刷新）、单位库存增删全链路未建模：E-0318 Q4 仅静态映射 `AddUnitToStock 0x6f1da610→0x6f3f82f0/0x6f46f440→0x6f3d92f0`、`RemoveUnitFromStock 0x6f1f2fc0→0x6f40ec30`，购买核 `FUN_6f407f90` 体未含库存检查；E-0309 区分物品库存（I9 模型）与单位库存（未见门）。不凭 StockMax 推断库存行为。
- 购买者范围/已有英雄限制与脚本模式限制仅有族门、`SellGate`/`TrainGate`、买家解析等既有显式门；地图脚本 `T3I` 依赖的槽状态写方仍缺（见 `dota-gold-branch-20261222.md`），开局真实金币与脚本限制链未跑通。
- 未跑 OS 窗口输入路由、GPU 呈现、打包与原版进程。

## 验证

`WAR3_REQUIRE_DOTA_CORPUS=1 CARGO_PROFILE_TEST_DEBUG=0 cargo test -p war3 --test dota_sale_entry_e0256 -- --nocapture` → 3 passed / 0 failed。`cargo check -p war3 --bin game_client` 与测试目标编译通过（存在既有 warning）。全量未跑（多窗口令）。
