# 2026-12-17 DOTA-PURCHASE-W 任务记录：DotA 酒馆购买请求与购买执行域

## 目标

让玩家选中酒馆后，经可售英雄按钮发出购买请求，由世界域完成购买并触发地图出售处理。本窗负责：购买请求三元组→世界域购买执行（`FUN_6f407f90` 站序）→出售事件 0x8030D→地图出售触发器（消费既有触发链）。上游两面（选择快照识别所选酒馆、HUD 命令按钮动作入口）另行接线；真实鼠标点击联调待其落码后另验。

## 对账

- 开工 `git fetch` 后 HEAD=origin/main=8d80e518（对局 HUD 选中态呈现与控件命中）。
- 基准哈希实跑一致：War3.exe `487622df…e0f2`、Game.dll `e04d1716…0c3a`、Storm.dll `f8f519cf…e63b`。
- 盘面他窗在途件（world_build.rs M 面）零触碰零代修。

## 证据 ID

全部在库引用，零新 REA job：

- **事件核站序**：E-0256 增补十/十一（`FUN_6f407f90` 登记）＋dump `evidence/parsers/_dump/e0256-k/0x6f407f90.c` 全反编译——CAbilityBaseSell 子类 slot3 覆写：售表扫描（12 槽 `+0xCC`，miss→返 0）→买家代理解析（空→返 0）→vt+0x300 门（0 放行）→vt+0x310 门（≠0 放行）→产出（0→`FUN_6f3589e0(0)`、返 1 不扣款）→取价→退款三连（先金后木＋第三）→落地→距离门→`[player+600]+=1`→PostSale→GetBuyer→`FUN_6f65f1a0(单位,buyer)` 发射。
- **售表来源**：E-0308 字段清单（`Sellunits` 字段）＋E-0323 OPENING-A 事实 B（n008 酒馆 12 项 Sellunits 清单＝摘要行）。产品 profile 带文本表未装载（DOTA_STATUS §2 既有缺口）＝显式输入承载。
- **出售事件读侧**：E-0269 §8（`GetSoldUnit 0x6f1e4b60` 键 0x8030d 匹配臂）；E-0263 §5/§7 事实C（fire 核带键 unit 源臂 {0x8030d..0x80318}）；E-0318 Q6（`GetSellingUnit`＝事件泵显式槽，未决⑦供给形）。
- **退款原语与存储约定**：E-0309 增补二 Y 系（先金后木）；E-0245 §6（SetPlayerState ×10 约定、`FUN_6f1cbea0`）。
- **创建漏斗**：E-0256 §8.2（产出/落地完成体）＋E-0336 面④（0x502 包装=CreateUnit 同漏斗）。
- **地图出售处理**：先例 `dota_buy_hero` pins（main L93461–93479/L97118–97121 登记块、`U11`/`UO1`/`TFI`/`ENO` 函数体、EV0=4231）。

## 实现范围

- **新文件** `crates/war3/src/script_runtime/tick_exec/purchase.rs`：`SellUnitsAbility`（12 槽售表扫描）、`PurchasePrices`、`PurchaseRequest`、`PurchaseRejection`、`PurchaseOutcome`、`PurchaseStation`（站序日志）、`PurchaseReport`、`SellKeyReport`、`SellEmissionReport`；`TickExecCore::register_sell_ability/sell_ability/player_counter_600/charge_player`；`TickExecDomain::execute_purchase`（站序与拒绝面逐站承载）＋`emit_sell_unit`（0x8030d 单键发射；注册同触发器去重沿守面注记）。
- `tick_exec.rs`：`mod purchase`、`pub use`、`sell_abilities`/`player_counters_600` 字段＋构造。
- `journal.rs`：三边 `PurchaseRequested`/`SellUnitEmitted`/`SellUnitFireCore`。
- `trigger_events.rs`：`KEY_PLAYER_UNIT_SELL = 0x8030d`（带键单键面＋发射体双键未证注记）。
- `tests/death_source_e0263.rs`：`kind()` 补 Family 三边（GAME-TICK-W 漏更＝HEAD 既有编译红，本窗加边顺带补全）＋本窗三边。
- 新套件 `tests/dota_purchase_e0256_e0328.rs`＋`tests/dota_purchase/{mod,harness}.rs`：四测。

## 验收对应

1. **购买由产品路径发起**：`execute_purchase` 从（售卖方，购买方槽，订单 id）驱动，套件不创建售出单位、不手工 `fire_trigger`；`PurchaseRequested` journal 边＋`SellUnitFireCore` 恰一条。真实鼠标点击联调归上游两窗（选择快照/HUD 按钮动作入口）落码后另验。
2. **成功购买一致性与事实**：报告 `Completed`、站序全表 9 站；售出英雄归属购买者、位置＝酒馆现行位、英雄状态成立；购买方金/木可观察量差＝显式单价；`[player+0x258]` 计数 +1；地图出售处理：三触发器各真求值一次，`EV0`（`U11`）过并执行 `UO1` 恰一条动作边，112 条科技上限登记全落购买者槽、他玩家不受影响。
3. **无效目标/不可用门/产出失败不产出不发射**：售表 miss／无售表面／族门／买家空／vt+0x300 非 0（门码透传）／vt+0x310 返 0／产出失败——零产出、零扣款、零发射、零售卖事件激发核边、零新增单位。非英雄售表项：产出非英雄、发射照发、`U11` 为假零动作。
4. **英雄登记与自动选中分别记**：
   - 购买完成：`K1[购买者]` 未登记（出售处理不登记 K1＝先例钉值）。
   - 英雄登记：对售出英雄显式发射区域进入事件，`DN` 条件 `QX1` 为真，`QP1` 在 `IsUnitInRegion` 处结构化拒（E-0318 Q5 区域命中核 `0x6f0427f0` 未展开＝沿留）；登记链/清选/加选/镜头/移位均未执行。
   - 自动选中：选表与镜头购买前后不变（引擎是否自动选中未证——E-0328 增补段 ⑤ 状态矩阵；产品不发选择请求）。

## 验证结果

- `cargo test -p war3 --test dota_purchase_e0256_e0328`：**4 passed / 0 failed / 0 ignored**，EXIT=0。
- 同域回归：`dota_buy_hero_e0328` 7/0/1、`dota_tavern_select_e0328` 3/0/1、`dota_initial_selection_e0328` 3/0/1、`dota_castshop_e0328` 5/0/1、`dota_firstattack_e0328` 5/0/1、`death_source_e0263` 6/0/0，全 EXIT=0（忽略位与在档一致）。
- `dota_tick_e0231` **1 failed**：HEAD 既有红（`252e4346` 12-17 15:23「JASS 实参转换」修好后计时器周期恢复真值，旧套件按缺陷读数钉的「窗口内回调创建单位」不再成立）——牵涉 252e4346 编译器/VM 实参转换面；本窗零改动该面，登记不代修。
- `cargo check -p war3 --lib`：EXIT=0；`cargo check -p war3 --all-targets` 余两红为 HEAD 既有（`jass_trigger_e0211`/`jass_stream_e0211` 缺 `NativeBridge` trait 方法，2026-12-11 串堆迁移漏更），非本窗引入。
- rustfmt `--edition 2021 --check` 全 CLEAN；新件纯 LF、尾行终止完整。
- 全量未跑（多窗口令）。

## 未决项

1. **上游两面**：选择快照识别所选酒馆（选择域窗）、HUD 命令按钮动作入口（HUD 窗）——本域只消费（售卖方，购买方槽，订单 id）。
2. **取价体** `FUN_6f3e54f0` 未转录＋地图单位数据未装载——单价显式输入；DotA 英雄实价两支不裁定（先例 `dota_buy_hero` 点值双支）。金木充足门未建模（单位臂未证——物品臂 SellGate/CanAfford 契约不外推）。
3. **门载体**：vt+0x300/vt+0x310 门条件、族门 `FUN_6f66ec30`、产出失败因、`FUN_6f65b3c0()==0x10` 旗（疑复活判别）、距离门站 `FUN_6f5e35e0`（单位臂选择子/实参角色未转录）、单位侧 PostSale `FUN_6f3e80e0`、发射体 `FUN_6f65f1a0` 双键面/键序、`GetBuyingUnit` 载荷（未决⑦）——显式载体或登记形。
4. **复活臂**：DotA 买已死英雄＝复活，判别体未转录，未建模。
5. `IsUnitInRegion` 区域命中核 `0x6f0427f0` 未展开（E-0318 Q5）——`QP1` 登记链断点；`SelectUnitAddForPlayer` 另受缺口 C 可选旗阻挡。
6. 多酒馆同英雄 id 路由：本域按显式售卖方句柄调用（订单路由到所选能力实例）；HUD 按钮窗须携带售卖方句柄，不按地图表反查。

## 账目

- `crates/war3/src/script_runtime/tick_exec/purchase.rs`（新）＋`crates/war3/tests/dota_purchase_e0256_e0328.rs`（新）＋`crates/war3/tests/dota_purchase/{mod,harness}.rs`（新）。
- `crates/war3/src/script_runtime/tick_exec.rs`、`tick_exec/journal.rs`、`trigger_events.rs`、`tests/death_source_e0263.rs`（改）。
- `docs/DOTA_STATUS.md`：§3「购买英雄」行＋§8 核对记录。
- `docs/evidence/e0256.md`、`docs/evidence/e0328.md`：消费注记。
- `.zcode/plans/battle-parity-ledger.md`：R451 节；`docs/tracks/tr-battle.md`：前沿行。
- 本记录。
