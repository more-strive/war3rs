# 酒馆购买后接通英雄登记

## 目标与范围

接通游戏客户端酒馆命令卡和 `WorldEntryChain::purchase_for_entity` 共用的单位购买落地路径。让真实 DotA v6.83d 地图通过已有区域进入触发器登记、选择英雄并移动镜头，随后由正常世界帧刷新选择与 HUD。改动范围为单位购买、区域检测接线及两个入口的定向回归。

## 证据契约

- 样本 SHA-256：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`，Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，DotA v6.83d.w3x `f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c`。
- E-0256 §8.2 及增补十一：`evidence/parsers/_dump/e0256-k/0x6f407f90.c` 中落地 `6f65a140` 先于出售发射 `6f65f1a0`。E-0250 事实 AL 与 E-0281 放置链勘误：`6f66c930` 经 `6f634ef0 → 6f635de0 → 6f03f020` 首次写位置时通知旗为 0。
- E-0250 原始汇编 `evidence/summaries/e0250g-agile-asm.txt` 的 `6f66d911` 取当前位置，`6f66d94d` 压入 1，`6f66d950` 再次调用 `6f03f020`。初始化尾段开启通知，发生在出售发射之前。位置组件的路径对象由 `6f66c98a → 6f03ec80 → 6f11d1f0` 建立。原始汇编 `evidence/summaries/e0250h-walk-asm.txt` 的 `6f11b237` 调用 `6f11d480`，经同哈希二进制直读确认把 `[comp+0xd0/+0xd4]` 初始化为 -1。第二次写入当前位置会检查新格。
- E-0267 §4–6、E-0327 C7/B9.1：位置写入链 `6f03f020 → 6f10bf00 → CPoPosCl::vt+0x54` 进入 `6f11c150`。沿用已有 `PosCompDetect`、`ProximityMap`、`detect_cell_change`、`wire_region_detect`、`emit_region_event`，由 `GeomRegionStore` 当前区域格提供几何，用同一 `world_to_region_cell` 与地形原点。E-0263 `6f259f90` 压槽 7 后评价非空过滤器，复用 `CoreRealm` 与 `boolexpr::eval_expr`。
- DotA MPQ 内 `scripts\war3map.j` L93456–93460 把 `DN` 绑定到 `bj_mapInitialPlayableArea`，无注册过滤器。`QX1` 检查进入单位，`QP1` 执行 `K1` 登记、选中、镜头和地图公告。出售触发器 `U11 → UO1 → TFI` 处理售卖限制。选表原语见 E-0328，客户端通过 `ScriptLane::sync_selection` 消费。

## 验收与未决项

- 真实地图低层购买：新英雄产生区域进入，`QX1`、`QP1` 各执行一次且先于出售，核对 `K1`、选表、镜头和出售触发器原有结果。非英雄也进入区域，由地图条件拒绝英雄动作。拒绝购买时无区域通知、产出或扣费。
- 客户端菜单：分别作为 Sentinel 和 Scourge 启动真实地图，按光标选中酒馆并命中真实命令卡，验证受控余额下购买、选中、镜头、英雄可绘制及帧后 HUD。旧酒馆命令绑定在英雄被选中后失效。
- 本刀使用已登记的静态证据及真实地图脚本，不投新 REA job。区域格多区域重叠时的原版链序、销毁请求排空时机、其他创建和通用移动入口列为未决。DotA 正式开局仍停在 `WorldInitialized`，地图开局时钟与初始经济未接通，菜单购买回归使用受控余额。

## 实现与复用

- `script_runtime/tick_exec/purchase.rs` 在购买落地站调用 `region_wire.rs` 的初始位置通知。几何沿用 `world_runtime/player_trig_geom/geom_region.rs` 的格集合及 `world_to_region_cell`，只将当前位置所在格投影到已有 `ProximityMap`，按区域句柄顺序送入 `detect_cell_change` 与共享路由。待销毁区域跳过。
- `script_runtime/tick_exec/events.rs` 共享区域发射入口并保留显式过滤接口，购买路径用 `boolexpr::eval_expr`、`CoreRealm` 和 `CTX_FILTER_SLOT` 跑 JASS 过滤器，动作退出后恢复外层事件上下文。
- `world_entry.rs` 的普通和带资源门购买入口共用 `ScriptLane::execute_purchase`。成功后复用 `sync_selection` 即时同步选表，旧酒馆按钮随选择失效。世界帧继续更新 HUD。
- 真实地图脚本中 `QP1 → TCI → TBI` 还限制其他玩家获得同一英雄类型。已有售卖路径检查仍核对购买者的 112 个类型，另核对两个其他槽各一项限制。测试沿用 `tests/dota_lane` 的真实单位 Profile 供给，核对 `QP1` 在 `J2` 为真、`S0[玩家]` 为假时奖励 175 金。

## 验证结果

- `WAR3_REQUIRE_DOTA_CORPUS=1` 定向集成回归 44 项通过，0 失败、0 忽略。`dota_purchase_e0256_e0328` 4 项，`dota_buy_hero_e0328` 8 项，`dota_cmdbar_interact_r650` 11 项，`cmdbar_sell_art_r532` 3 项，`motion_wire_e0250` 7 项，`region_event_wire_e0267` 5 项，`region_fire_e0267` 6 项。新增过滤回归验证 `GetFilterUnit` 读取售出单位、真分支点火和假分支拒绝。
- `game_client` 的 `dota_menu_sale_from_cursor` 1 项通过，`local_ready_product_entries_three_maps` 5 项通过，`cargo check -p war3 --bin game_client` 退出码 0。
- 正式 DotA 入口真图回归以 `unsupported-loading-screen` 阻断，201 帧后仍为 `WorldInitialized`、记录态 `NONE`、`game_ms=0`。开局待 E-0342 N 的入口配对和完成回执，以及 E-0344 P5 的 custom loading 路径闭合。客户端酒馆回归在测试中预设余额后验证选人。全量未跑（多窗口令）。
