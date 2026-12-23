# DotA 英雄创建·酒馆售卖·购买命令卡 P2 子面收口 20261223

任务：把「英雄创建、酒馆商店、购买售卖和命令卡」从多处已落码的局部实现组织成可独立验收的 P2 子面；纯消费零新 REA job、零 War3.exe 启动/attach、零视觉判读。台账轮号 R658。

基准身份核对（开工实测）：
- `testdata/WarcraftIIIFrozenThrone/War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2` ✓
- `testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` ✓
- `testdata/DotA v6.83d.w3x` sha256 `f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c` ✓（menu_sale/hero_setup 套件内哈希门同值复验）
- 基点 HEAD `b758b7753`（=origin/main，fetch 后一致）。

## 证据引用（全部在库，零新取证）

- E-0256（消费注记十二起）：`FUN_6f407f90` 站序（保留键/族门过滤→售表扫描→买家解析→vt+0x300/0x310→产出→取价→退款三连→落地→距离门→`[player+600]+=1`→`FUN_6f3e80e0`→GetBuyer→发射 0x8030d）；增补十/十一类面五槽与透传臂。
- E-0309 增补二：`SellItem_PostSale@0x6f3e80e0`／`SellItem_AddItemToStock2@0x6f3d92f0` 全文（12 槽、售罄位、arm/cancel、`|new_max−stock|≥2.0e-7` 重臂）。
- E-0308 Q1/Q3/Q4/Q5：`CAbilityHero` 字段布局、对象数据初值（三围/成长/主属性/5 槽/`mana0`/`fused`）、`min(1,Σmax_lv)` 技能点、`0x80` 旗。
- E-0323 OPENING-A：酒馆 Sellunits 清单（`evidence/summaries/e0323-opening-camera-a.txt`）。
- E-0328：选择族（`SelectUnit 0x6f1f3d10` 加选门 `byte[+0x20]&2`）与 R529（2026-12-18 创建期可选旗供给，e0328 消费注记）。
- E-0333 Q-C：tooltip 构建契约（四把本地化键名）；E-0055/E-0095/E-0227 `FUN_6f18bde0` Profile 多值切分。
- E-0318 Q4/Q5：`AddUnitToStock 0x6f1da610→0x6f3f82f0→0x6f3d92f0`；`IsUnitInRegion 0x6f1e8a30` 结构化拒（QP1 沿留）。

## 复用的公共符号（查库先查后写，零重复实现）

- `TickExecDomain::execute_purchase`／`PurchaseRequest`／`affordability_sell_gate`（`script_runtime/tick_exec/purchase.rs`）
- `WorldEntryChain::purchase_for_entity_gated`（`world_entry/commands.rs`——资源门生产包装）；`unit_cost_from_table`（`world_entry.rs`）
- `SellStock`/`SellStockDefaults`/`TickExecCore::{add_sell_stock_unit,set_unit_stock_default,register_sell_stock,post_sale_sell_stock}`（purchase.rs，委托 `item/shop.rs::ShopStock` 单源模型）
- `HeroSetupTable`/`HeroState::from_setup`（`world_runtime/hero/setup.rs`、`hero.rs`）
- `cmd_sale::submit`（选中↔命令格↔记录一致性门）；`command_card::bind`；`cmd_tooltip::build_tip_frame`/`first_profile_element`；`cmd_prices::{install_costs,stock_defaults_from_table}`
- 测试台架 `tests/dota_purchase/harness.rs`（`run_purchase`/`assert_rejected`/`player_state` 等）与 `tests/dota_lane/mod.rs`

## 本窗改动面（仅两测试文件；零生产行为码）

1. `crates/war3/tests/dota_buy_hero_e0328.rs`——修复既有红（R529 跨窗产物）：
   - 265 行 `assert!(projected.is_empty())` 是缺口 C（可选旗无供给）时代的旧期望；
     R529 落创建期可选旗供给后，main 的 `ClearSelection`+`SelectUnitAdd` 已入本地槽
     选表（`dota_initial_selection_e0328::dota_local_slot_selection_is_own_ncop_circle`
     验收位翻面钉值）。改为钉「选集投影仍来自脚本选表（`selection_from_script`）
     且与开火前逐帧恒等」＝出售处理不自动选中；模块头缺口 C 句同步勘正。
2. `crates/war3/tests/dota_sale_entry_e0256.rs`——补两钉值测试（消费转录面，8→10 测）：
   - `repeat_purchase_has_no_dedup_or_stock_gate_in_purchase_core`：足价重复提交
     两次各走完整站序（无去重/无库存门＝`0x6f407f90` dump 站序转录面）；两次产出
     不同句柄、两次扣款精确＝2×单价（金木）、库存 1→0→−1、售罄旗保持（PostSale
     只置不清）、armed 不重臂不改余时。
   - `add_unit_to_stock_restores_sold_out_slot_for_next_sale`：售罄槽经
     `AddUnitToStock` 原生桥（产品路径）再上架＝清售罄位、cancel、`|1−1|<2e-7`
     不重臂、落槽年龄清零；恢复后再次购买照常完成并重入售罄态。补货计时器到点
     自动回填的事件循环不在断言面（计时器原语本体未转录＝U-I15 沿留）。

## P2 子面收口审计（四链逐面）

1. **英雄创建→HUD 投影**：`HeroSetupTable`（对象数据装配）→`create_unit_world`
   `from_setup`→`selected_unit_attrs` 世界态投影（`dota_hero_setup_e0308` 2/2）。
   已闭合至 L1。沿留：`max_life`/`derived_cache`/level/xp 构造初值（Setup 安装器
   体级执行序未逐指令）；称谓分配器（U-H1）未接线；不创建运行期能力实例。
2. **酒馆销售→购买→资源→库存→选中→订单**：`cmd_sale::submit`（选中一致性门）
   →`purchase_for_entity_gated`（资源门）→`execute_purchase`（站序）→
   `post_sale_sell_stock`→`emit_sell_unit(0x8030d)`→DotA 三触发器真求值。
   L1 钉值全绿（`dota_purchase_e0256_e0328` 4/4、`dota_sale_entry_e0256` 10/10、
   `dota_buy_hero_e0328` 7/1ign、`dota_cmdbar_interact_r650` 11/11）。沿留：
   库存预检门（购买核无库存站＝转录面如此，按钮使能域证据未登记不建模）；
   复活臂；`FUN_6f65b3c0()==0x10` 旗；距离门站；`GetBuyingUnit` 载荷（未决⑦）；
   开局酒馆初始库存引擎初始化体（`Sellunits`→`+0xCC` 灌槽）未登记＝产品显式
   登记/原生上架才建库存；引擎购买后自动选中未证（现状钉值）。
3. **命令卡价格/热键/tooltip/费用格/购买后刷新**：`cmd_prices`（SLK 列映射）→
   `unit_cost_from_table`→`build_tip_frame`（`TipFrame::row_set` 费用格）→
   多值 Profile 首段（`first_profile_element`）→购买后 `hud.apply_world`+`bind`
   重绑刷新（`dota_menu_sale_from_cursor` 1/1、`cmd_tooltip` 5/5、`cmd_prices` 4/4、
   `dota_cmdbar_cards_r655` 10/10、`cmdbar_sell_art_r532` 3/3）。沿留：引擎行
   1/2/3 字段绑定体与行选择子写方未转录（tooltip 帧行映射＝产品契约段登记）。
4. **同一生产路径**：窗口点击与热键（`windowed.rs:597/:1799`）同走
   `cmd_sale::submit`→`purchase_for_entity_gated`；headless 测试入口
   （menu_sale/top_hud_tests）同链；域层车道（`dota_purchase/harness.rs`）直接
   消费 `execute_purchase`（同一漏斗，显式载体供拒绝支钉值）。

## 验收项对照（任务书第 4 条）

| 项 | 状态 | 载体 |
|---|---|---|
| 成功 | L1 绿 | menu_sale（双阵营）、dota_purchase_completes |
| 金币不足 | L1 绿 | menu_sale gate 8、affordability 单测、dota_purchase_rejections |
| 木材不足 | L1 绿（纯函数级） | `lumber_short_with_gold_enough_is_code_9`（真档英雄木价缺格＝0，链级 9 支不可达，如实）；menu_sale 的 else 9 支为守卫 |
| 库存不足 | **L0 缺口（不伪造）** | 购买核 `0x6f407f90` 无库存检查站；按钮售罄禁用态/使能域证据未登记 |
| 库存恢复 | L1 绿（上架恢复面） | `add_unit_to_stock_restores_sold_out_slot_for_next_sale`；到点自动回填循环＝U-I15 沿留未建模 |
| 重复购买 | L1 绿 | `repeat_purchase_has_no_dedup_or_stock_gate_in_purchase_core` |
| 购买后选中状态 | L1 绿 | `dota_purchase_registration_and_autoselect_status_pinned`（自动选中未证＝不发请求钉值）+ menu_sale HUD 重绑后选集一致 |
| 英雄数据投影 | L1 绿 | `purchased_hero_state_and_hud_projection_carry_object_data` |
| tooltip 多值首段 | L1 绿 | `multi_value_profile_tooltip_uses_first_element` + R650 真档残段断言 |
| 双阵营/双玩家 | L1 绿 | menu_sale 槽 1（Sentinel）/槽 7（Scourge）双循环 |
| AddUnitToStock 上架 | L1 绿 | `add_unit_to_stock_native_bridges_into_sell_stock` |
| 售卖后库存扣减 | L1 绿 | `post_sale_decrements_explicit_unit_stock_and_arms_restock` 等 |

## 验证记录（本机实测；多窗口令＝全量未跑）

环境：`WAR3_REQUIRE_DOTA_CORPUS=1 CARGO_PROFILE_TEST_DEBUG=0 TEMP/TMP=.local\tmp`，PATH 前置 `D:\c-migrated\cargo\bin`。

- `cargo check -p war3 --lib --bin game_client` → Finished（12 条既有 warning，零错误）。
- 定向与同域回归（全部 0 红）：
  - `dota_sale_entry_e0256` **10/10**（本窗 +2）；`dota_buy_hero_e0328` **7/1ign**（本窗修复既有红；ign＝QP1 登记缺口验收位）
  - `dota_hero_setup_e0308` 2/2；`dota_purchase_e0256_e0328` 4/4；`dota_gold_branch` 2/2；`dota_sale_hero_hud` 1/1
  - `dota_cmdbar_interact_r650` 11/11；`dota_cmdbar_cards_r655` 10/10；`cmdbar_sell_art_r532` 3/3
  - `dota_tavern_select_e0328` 5/5；`dota_initial_selection_e0328` 4/4；`dota_tavern_world_e0323` 4/1ign
  - 相邻域：`dota_lane_spawn_e0328` 3/3；`dota_castshop_e0328` 5/1ign；`dota_firstattack_e0328` 5/1ign；`dota_killsettle_e0318` 4/4；`dota_deathflag_e0318` 4/4
  - bin 域：`cmd_tooltip` 5/5；`cmd_prices` 4/4；`world_build::dota_menu_sale_from_cursor` 1/1；`stock_defaults_from_table` 1/1
- `rustfmt --edition 2021` 触及两文件通过（`dota_sale_entry_e0256.rs` 同文件顺带
  消掉三处既有 residue，format-only）。
- headless 短跑（自产 `game_client --headless`，真图真安装根，零 War3.exe）：
  `--headless --frames 60 --local-slot {1,7} --datadir testdata/WarcraftIIIFrozenThrone --map "testdata/DotA v6.83d.w3x"`
  → 两槽 exit=0；诊断在位：`SCRIPT-CONFIG ok`／`WORLD-STARTED`／`HERO-MISC installed
  … max_hero_level=25`（DotA 覆盖档）／`SCRIPT-MAIN ok`／`GATE-CLOSED reason=no-open-gate
  (local GameReady record supply pending)`（不伪造门态）／`HERO-SETUP rows=185`。
  日志存 `.local/p2-sale-close/headless-slot{1,7}.log`。

## 已知环境问题与跨窗移交（本窗不代修）

1. `top_hud_tests::top_hud_dota_play` 红（`launch_world` exit 7＝`GATE-FAILED
   station=f3-record-stream`）：该站为**并行窗在途 world_build.rs 改写**（旧
   `net_join/net_event_state3/net_event_playing` 直调→新 `push_command_record`
   0x10/0x1c 记录流），bin 按工作树编译读到其 WIP；`station=f3-record-stream`
   诊断串仅存于 WIP（HEAD 为 `station=f3-chain`）。stash 实证：本窗两文件撤出后
   同样红＝非本刀引入。归门站改写窗收口（其登记「0x1c 本地生产者待证」同面）。
2. `world_build::dota_menu_play_submits_twelve_taverns_to_the_scene` 红
   （`command_card.rs:293` `assert_eq!(bound,0)` 实 6）：R657 审计窗已跨窗移交
   （R655 `bind` 通用化后开局酒馆可绑定）；world_build.rs 为并行窗在途档，本窗
   不做该文件编辑（file 级暂存会卷入其 WIP），移交维持。
3. melee/stopmap/audio 域多个在途 M 档（`world_build.rs`、
   `audio_silence_band_e0279_r82.rs`、`melee_parity_e2e_b8.rs`、
   `melee_stopmap_e0269.rs`、`stopmap/{lane,report,select}.rs`）＝并行窗 WIP，
   本窗零触碰、其域套件不在本窗回归面。

## 未闭合证据/验收层级（子面终态声明）

- **L0 已闭合**：四链消费的全部 E-ID 均为在库登记事实；本窗零新 REA job。
- **L1 绿**：上表 12 项验收向量全部机械过；套件内向量来源＝在库摘要/dump 真字节。
- **L2**：未跑（K2 对拍通道原版侧须他机/用户；本子面 EVENTS 序已由 journal 边
  钉值，等 K2 通道排程）。
- **L3/L4**：未申请（命令卡像素面/酒馆按钮售罄禁用态的呈现属对局 HUD 面，
  R657 审计口径下该面 L1 尚未全绿；本子面不重复开）。
- **不得把 L1 通过写成完整原版一致性通过**：本子面裁决记「L1 定向绿·L2/L3/L4
  未跑」，与 `docs/ACCEPTANCE.md` 「单位操作/运动/战斗」未通过态一致。
- 证据沿留清单见上「沿留」句；新增登记＝「库存预检门」「到点自动回填循环」
  「开局库存初始化体」「自动选中」四项如实不建模。

## 后续可独立认领的下一刀

1. **酒馆按钮使能/售罄禁用域取证**（`FUN_6f3a9d20` 使能族对售卖键的库存/售罄
   读位）——闭合「库存不足拒绝」的 L0，再落按钮域消费。
2. **补货计时器原语与到点回填**（U-I15：`arm@0x6f0437e0`/`cancel@0x6f0434f0`
   本体＋`vt+0x32c` 到点派发的单位侧接线）——闭合「库存恢复」自动面。
3. **开局酒馆库存初始化体**（`Sellunits`→`+0xCC` 灌槽引擎站）——免显式登记。
4. **QP1 登记链收口**（`IsUnitInRegion` 命中核 `0x6f0427f0` 展开）——释放
   `dota_new_hero_is_registered_on_entering_playable_area` 验收位。
5. 跨窗移交消化：`dota_menu_play_submits_twelve_taverns_to_the_scene` 期望勘正
   （R655 谱系）与 f3 门站收口（并行窗）。

## 追加：酒馆售表生产登记面全量钉值（P2-SALE-CLOSE2-W，同窗续刀 R659）

收口报告的「酒馆销售绑定」面留有一个广度缺口：`dota_menu_sale_from_cursor`
只对拍首馆首记录，其余十一馆的生产登记内容无钉值；headless 读数
`SELL-TABLE bands=18 sections_registered=38` 显示登记面覆盖超十二馆（地图
另含非酒馆 Sellunits 单位），但其内容从未逐馆核过。本续刀纯测试补面
（零生产行为码）。

- **证据**（在库）：E-0323 OPENING-A 事实 B（`evidence/summaries/
  e0323-opening-camera-a.txt` NEUTRAL 段恰 12 行 `sellunits=Sellunits=` 清单
  ＝权威面）；装载序＝安装 EffectChain 带→地图包后表覆写（DOTA-CMDBAR3-W
  声明承载，本刀只合并 Func 半边＝`Sellunits` 载体档）；解析器
  `war3::objtxt::TxtObjectTable::{sell_table,merge}`（R528 单一源）。
- **落码**：`crates/war3/tests/dota_tavern_sell_tables_e0323.rs`（新，2 测）：
  - `register_sell_tables_matches_e0323_twelve_taverns`：生产登记面
    `register_sell_tables` 在真实车道登记后，十二酒馆逐馆 `sell_ability_for_
    entity` 的售表逐项等于 E-0323 摘要清单（馆 id 清单从摘要逐行解析，不
    硬编码）；重登记幂等（覆盖形，表不变）。非酒馆 Sellunits 单位的 26 笔
    登记（headless 总读数 38）不在 E-0323 权威面内＝不猜不钉（边界登记于
    套件头）。
  - `circle_of_power_has_no_sell_table_and_purchase_is_none`：能量圈 `ncop`
    无 `Sellunits` 行＝不登记售表，`purchase_for_entity` 返回 None（零订单）。
- **验证**：套件 2/2；同域回归 `dota_sale_entry_e0256` 10/10、bin
  `dota_menu_sale_from_cursor` 1/1；rustfmt 触及文件通过；零生产行为码改动
  ＝零 cargo check 影响面（tests 编译即验）。全量未跑（多窗口令）。
- **班中基点前移注记**：R658 落库推送（`18eda89d8`＝origin/main）后，并行窗
  在本地落库 `59497c291`（worldstart 记录流改写＋stopmap 收口；文件面＝
  world_build.rs＋其域测试件＋其任务记录，零共享档交集零轮号占用）。本续刀
  提交基点＝`59497c291`；台账/tr-battle 于提交前现读现写（末节 R658/前沿
  R658 均本窗前刀所写，零撞号）。
- **本轮零卷入核**：并行窗提交未触 ledger/tr-battle/e0256/e0308/e0333；本刀
  只追加共享档尾段（守卫脚本行数/行尾断言）。
