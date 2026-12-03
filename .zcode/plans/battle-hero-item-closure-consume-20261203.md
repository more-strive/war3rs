# battle 英雄/物品收口纯消费写码窗：E-0308 H7–H12 ＋ E-0309 I7–I17（HERO-ITEM-W）

- 类型：**纯消费写码窗**（零 REA job、零新 E-ID、零 War3.exe 启动/attach）
- 日期：2026-12-03
- 轨道：TR-BATTLE（台账轮号 **R77**——R76 已被同期 P2-W 窗占用并提交，本窗让号顺延）
- 开工基线：`HEAD = c21d28a2`（任务书要求 ≥ c21d28a2，实测吻合；`git status` 干净）
- 提交时 HEAD：`1d757dbb`（同期另有 `e2aa6294` P2-W R76、`7eaab4ab` 等三笔他人提交落地——共享文档以提交时 HEAD 为基重放本窗增量，不动他人轮次）
- 证据面：`docs/evidence/e0308.md` 增补一（H7）＋增补二（H8–H12）；`docs/evidence/e0309.md` 增补二（I7–I9）＋增补三（I10–I12）＋增补四（I13–I17）
- 摘要锚：`evidence/summaries/e0310-e0309-e0308-e0247-closure.txt`（`e4e6ebd4a6824976`）、`e0311-e0309-closure-static.txt`（`2d7a362b7ce894eb`）、`e0311-e0309-closure-emu.txt`（`a27aaba5bc1d7a97`）、`e0308-e0309-tail-static.txt`（`7a88b86e40e026aa`）、`e0308-e0309-tail-emu.txt`（`7a225b2812628b7e`）

## 目标

1. 英雄域（E-0308 H7–H12）：
   - H7 `GetHeroProperName`（六门 → 串返回体 → 读取体 → 分配器）——英雄族 21/21 有臂；
   - H8 经验收人（`MaxLevelHeroesDrainExp` / `GlobalExperience` / 拒 `0x40000100` / 全局 vs 两轮范围）；
   - H9 等级衰减 `xpFactorCount`/`xpFactor`（`cmovb` 夹取、空层 0.0）；
   - H10 祭坛复活执行与槽分配（首个空槽 / 满槽驱逐最低优先级）；
   - H11 回复核单调不减钳位（`cur' = max(cur, min(max, base + rate*dt))`）；
   - H12 按 typeId 缓存的 Profile（`UnitMetaData.slk` field 名寻址 → `UnitData.slk` 列值；`Propernames` 为字符串列表列）。
2. 物品域（E-0309 I7–I17）：
   - I7 阈值生成体 `RandThreshold_Gen@0x6f8806a0` ＋ `PlaceRandomItem` 严格 `>` / 兜底条目 0 / 空池不抽；
   - I8 `ChooseRandomItem/Ex` 过滤核五谓词（`-1` 等级门、`itemType` 7/8 特例、表序、候选下标）；
   - I9 商店 `'Asid'` 12 槽上架/初始化/补货计时/售卖门七步/验价/购买核/槽位与全店操作；
   - I10 `CItem_InitFromType` 7 项位掩码＋`uses==0→0x1000`；`cooldownID` 冷却组键；
   - I11 `AInv` 三谓词（`is_full` / `can_powerup` / `unit_can_use_inv`）；
   - I12 `CreateItemPool`/`DestroyItemPool` 入桥 ＋ `GetManipulatedItem` 双路径 `(-1,-1)` 哨兵；
   - I13–I17 距离门 `SaleRange_Gate@0x6f5e35e0`、顾客选择 `pick_buyer`/`service_mask`/报错码、`GetBuyer`（`+0xc0` 槽表与回退臂）、`'Aamk'` stride 0x68 三列装载与 `permanent=false` 绿字注入、商店初始化写域。

## 独占源码文件面

- 仅修改/新增：`crates/war3/src/world_runtime/hero.rs`、`hero/{proper_name,exp,regen,profile}.rs`（新）、`hero/{xp,revive,attrs}.rs`（增量）、`crates/war3/src/world_runtime/item.rs`、`item/{shop}.rs`（新）、`item/{slk,pool,inventory,bonus}.rs`（增量）、`crates/war3/src/script_runtime/{hero_natives,item_natives}.rs`
- 测试：`crates/war3/tests/battle_hero_e0308.rs`、`crates/war3/tests/battle_item_e0309.rs`、`crates/war3/tests/battle_item_e0309/integration.rs`
- **零触碰**：`tick_exec.rs`（只消费既有 `hero_constants` / `player_hero_caches` / `items` / `item_pools` 容器，新增状态一律挂进这些既有结构体内部）、`world_runtime.rs`、`script_runtime.rs`、`native_coverage_audit_e0211.rs`、`world_runtime/{spell,unit_attrs,quest_board,production*,harvest,attack_*,receive_damage}*`、`entity_store.rs`、`glue/`、`menuflow/`、`render/`、`window/`、`audio.rs`

## 承载决定（窗口约束下的既有容器复用，已注记）

- Profile 节点缓存（引擎 `0x6fbe6114` 按 typeId 节点；单位与物品同链）→ `MiscGameHeroConstants.tables.profiles`
- `CItemDB` 快照（表序敏感）→ `MiscGameHeroConstants.tables.item_db`
- 商店 12 槽实例状态（键＝`. Asid` 宿主单位句柄）→ `MiscGameHeroConstants.tables.shops`
- 无通道 RNG 字（`RandThreshold_Gen` / `RNG_RangeIndex`）→ `MiscGameHeroConstants.tables.rand_words`（宿主显式注入；执行域 `rng` 字段私有且 tick_exec 零触碰）
- H7 分配器随机起点：经 `GetRandomInt(0, n-1)` 取用——`(rand*n)>>32` 与原体同式、同单例、恰一次抽取

## 未决项（沿留，不猜）

- `U-H2` 列表后平分与 `GrantHeroXPFormula` 消费体（本窗只落收人与 xpFactor 取值口）
- `U-H4` 入槽上游站与 `[this+0xa0/+0xa4]` 写入方
- `U-H5` `+0x84` 上限写入方、`0x6f10e2c0/0x6f10d790` 内部
- `U-H7` 名数取用体 `0x6f6743e0`、`+0xf0` 段最后写、`0x6f31f1f0` CRT 依赖
- `U-I15` 计时器四原语与 `0x6f65f2d0`/`0x6f4063c0`/`0x6f3d3590` 内部
- `U-I16` 其余 14 列节点偏移（只证列名）、`U-I17` 权重指针 VM 来源、`U-I18` 两处 RNG 关系
- `U-I19` 槽标志位 1 置位写方

## 验证

聚焦口径（任务书指定）：`battle_hero_e0308` ＋ `battle_item_e0309` ＋ `native_coverage_audit_e0211`（零退化）＋ `evidence_index_format` ＋ `cargo check --workspace --all-targets` ＋ 单文件 `rustfmt --edition 2021 --check`；全量未跑。

## 落码清单（文件 → 契约）

| 文件 | 契约 | 关键面 |
|---|---|---|
| `hero/profile.rs`（新） | H12 | `ProfileCache`（按 typeId 节点缓存）/`UnitProfile`/`ProfileField`/`proper_names()`/`xp_factor_count()`/`xp_factor()`（`cmovb` 夹取、空层 0.0）/`profile_from_row`（field 名寻址） |
| `hero/proper_name.rs`（新） | H7 | `storm_str_copy`(#501)/`storm_str_cat`(#503)/`read_proper_name`（取模回绕、`Default string`）/`ordinal_text`（罗马 2..99、十进制 100..）/`format_proper_name`/`ProperNameGates`（六门）/`allocate_name`＋`allocate_for_type`（最少使用优先＋随机起点＋顺延，返 `count<<16\|r`） |
| `hero/exp.rs`（新） | H8 | `exp_collect` 门序（满级门→`0x40000100`→归属→全局优先→两轮半径）/`exp_collect_thunk`/`hero_ordinal_delta` |
| `hero/regen.rs`（新） | H11 | `RegenStat::target/step`（软加·软乘＋单调不减钳位）/`0x6f4007b0` 派发壳勘正锚 |
| `hero/tables.rs`（新） | 承载 | `DomainTables{profiles,item_db,shops,rand_words}`（挂 `MiscGameHeroConstants.tables`） |
| `hero/xp.rs`（增量） | 承载 | `MiscGameHeroConstants.tables` 字段＋`Default` |
| `hero/revive.rs`（增量） | H10 | `altar_revive`（`0x6f3e4a20`）/`ReviveSlotTable`＋`allocate_revive_slot`（`0x6f23d960`，满槽驱逐） |
| `item/slk.rs`（增量） | I16/I8 | `off` 字段偏移表/`ItemStats`（含 `+0x70 cooldownID`）/`ItemDb`（表序敏感）/`ItemStats::from_row` |
| `item/shop.rs`（新） | I9/I13/I14/I15/I17/I19 | `ShopStock` 12 槽＋`add_item_to_stock`/`init_from_data`/`restock_arrival`/`post_sale`/`on_event`/`sell_gate`/`can_afford_item`/`purchase_plan`/`set_item_type_slots`/`remove_item_from_stock`/`sale_range_gate`/`service_mask`/`error_code`/`pick_buyer`/`get_buyer`/`AllStockOp` |
| `item/random.rs`（新） | I7/I8 | `rand_threshold`（`0x6f8806a0`）/`place_random_item`/`choose_candidates`/`item_matches`/`range_index`/`choose_random_item` |
| `item/init.rs`（新） | I10 | `InitPack::flags_20` 七项位掩码（`uses==0→0x1000`）/`init_from_type`/`item_cooldown_id`/`column_flags` |
| `item/inventory.rs`（增量） | I11 | `AbilityInventory::is_full`/`occupied_count`、`ainv_can_powerup`、`unit_can_use_inv` |
| `script_runtime/hero_natives.rs`（增量） | H7 | `GetHeroProperName` 臂（六门→`0x400` 缓冲→串返回，命中字面量表否则结构化拒）＋`hero_proper_name_alloc`（分配器产品入口） |
| `script_runtime/item_natives.rs`（增量） | I7–I13 | 9 名新臂（`PlaceRandomItem`/`ChooseRandomItem`/`ChooseRandomItemEx`/`AddItemToStock`/`SetItemTypeSlots`/`AddItemToAllStock`/`RemoveItemFromAllStock`/`CreateItemPool`/`DestroyItemPool`）＋对应 `TickExecCore` 方法 |

## 进度

- [x] 读项目记忆（公共纪律＋INDEX-battle）、AGENTS、证据两档增补段、源码面
- [x] 建任务记录、核对 HEAD
- [x] 英雄域 H7–H12 落码
- [x] 物品域 I7–I17 落码
- [x] 桥臂（`GetHeroProperName` + 9 名物品/商店 native）
- [x] 测试更新（`battle_hero_e0308` 改正向断言＋H7–H11 六组；`battle_item_e0309/shopchain.rs` 新增 I7–I15/I17 十一组＋桥 e2e）
- [x] 聚焦验证（隔离树：`git archive c21d28a2` 基线＋本窗 23 文件覆盖＋独立 target）
  - lib 单测 **793/793**（含本窗 `hero`/`item` 域全部 `mod tests`）
  - `battle_hero_e0308` **14/14**、`battle_item_e0309` **31/31**
  - `native_coverage_audit_e0211` **11/11**（只运行不改，零退化）
  - `evidence_index_format` **5/5**
  - 23 个 Rust 文件 `rustfmt --edition 2021 --check` 全过
  - `cargo check --workspace --all-targets`：主树被并行窗 `render/frame3d.rs`（E0596）在途改写阻塞；本窗文件面于隔离树 `cargo check` 零错
- [x] 消费注记回填（e0308/e0309）＋共享同步（EVIDENCE/TRACKS/台账 **R77**）
- [ ] commit + push、记忆回写

## 收尾补正（隔离树实测暴露，已修）

| 处 | 症状 | 处置 |
|---|---|---|
| `item_natives::create_item` | `TickExecCore::default()` 下 `next_item_handle==0`，`PlaceRandomItem` 建物返 0（native 「失败」值） | 建物前把游标抬到 `ITEM_HANDLE_BASE`（与 `item_pool_create` 同式防御；`tick_exec.rs` 零触碰） |
| `item/slk.rs` 单测 | 数值列写成 `K"2"`，`atoi` 语义读 0 → 等级键全零 | 改用 SLK 裸数字 `K2`（真档写法），并注记该语义 |
| `item/shop.rs::oldest_slot` | 扫描全 12 槽，计数域外（未用槽）年龄更大 → 新 id 落到 `[0,计数)` 之外 | 收紧到 `[0, min(+0x47c,12))`——上架**不写计数**，落槽越域将永不被枚举 |
| `item/shop.rs::base_init` | 自赋值 `self.count_47c = self.count_47c` | 删除，改为注记 |
| 单测期望 | `range_index(0x7fffffff,2)`、`read_proper_name(0xffff)`、`RegenStat` 累积、过滤位甲/乙期望、`post_sale` 阈值、`restock_arrival` 重臂 | 按 asm/证据口径改正期望并在测试内注明依据 |
