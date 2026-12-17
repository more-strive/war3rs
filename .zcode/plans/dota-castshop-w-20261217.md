# 2026-12-17 DOTA-CASTSHOP-W 任务记录：DotA 样本施法与购物世界态链消费落码（续棒 2·上限）

## 目标

对应 `docs/DOTA_STATUS.md` §7 建议验证顺序第 4 步「施法与购物」（技能消耗、效果和冷却，以及购买、背包、合成和属性变化）的世界态面：施法事件/物品事件的登记面与回调、施法状态机的事件码序列与前置门、背包充能消耗。spell/effect.rs 效果体域（SPELLSLOT-EV 已落面）不取；JASS 回调域（DOTA-TRIG-W 在跑）零触碰。

## 对账

- 续棒令基点 09463f8e（BATTLE-TAIL440-EV）；开工现读即此，与「施法与购物」行零消费。
- 前两棒（同会话）：DOTA-BUY-W（02e19add＋39f4b10b）、DOTA-FIRSTATTACK-W（07d465e6＋f806e3fb）均已落库推送。
- 盘面：DOTA-TRIG-W 在跑（其 `dota_lane_probe_tmp.rs`/`dota_trigw_probe_tmp.rs` 留盘件零触碰——本刀探针换名 `dota_castshop_probe_tmp.rs` 定稿前已删）；用户手开清理窗动作零触碰。
- 落库前重 fetch；共享档 blob 以现 HEAD 重造、显式 `--base`。

## 证据 ID

- E-0310 消费（`spell::cast`/`spell::precast`/`spell::ability` 模块头）：5 阶段×双码事件组（玩家桶 0x80310..314／单位桶 0x80321..325）、`CastMachine`（begin_channel 发 CHANNEL、cast>0 排 0xd01bb 否则直进阶段 2）、`phase_check` 门、`start_cooldown`（bit9＋0xd01be）/`on_cooldown_done`。
- E-0309 消费（`item` 模块头）：`emit_item_event`（Drop/Pickup/Use 玩家桶 0x80230..232→单位桶 0x80255..257）、`set_item_charges@0x6f1f5b50`（charges≤0 夹 0＋0x1000 哨兵）、`consume_charge` 三态（decremented/use_event_emitted/destroyed）。
- E-0211 增补（键算术）：施法/物品事件键＝KEY_BASE＋枚举；施法双桶键 0x8030f..314/0x80321..325 段（e0253 §10 段表）。
- 脚本原文（原版文件解析数据）：main L97129–97132（`FKO` 施法 EFFECT 块）、L97122–97127（`FYO` 物品 PICKUP/DROP/PAWN 块）；UMI 调用总量 SPELL 5/49/379/5/3、ITEM 6/12/2/3（上界）。

## 资源/REA 依赖

零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。输入与语料门同前三刀。

## 调查经过（临时探针三案，定稿前已删）

1. **登记面**：施法玩家桶 CAST 16 行（1 触发器）/EFFECT 154 行（10 触发器）/FINISH 16 行（1 触发器）/CHANNEL·ENDCAST 零行；施法单位桶全零；物品玩家桶 DROP 90 行（6 触发器）/PICKUP 138 行（9 触发器）/USE 32 行（2 触发器）；物品单位桶全零；PAWN 1 行（1 触发器，main L97125）。
2. **物品事件发射**：Pickup 两键——0x80231 全量 138 行分发、零结构化失败；0x80256 零注册短路。`consume_charge`：charges=2 三次消耗＝前两次 decremented+use_event_emitted、第三次双否；`set_item_charges(0)` 置 0x1000 哨兵。
3. **施法状态机**：`CastMachine::new(CastEvents::player())`→`begin_channel(cast=0)` 一口气 emitted＝[0x80310,0x80311,0x80312,0x80313,0x80314] 五枚（CHANNEL→CAST→EFFECT→FINISH→ENDCAST）。

## 实现范围

- 新套件 `crates/war3/tests/dota_castshop_e0328.rs`（根，6 测）＋子模块 `crates/war3/tests/dota_castshop/{mod,pins,harness}.rs`，零产品代码改动：
  1. `dota_castshop_registration_blocks_match_script`：FKO/FYO 两块逐行对拍＋UMI 调用总量。
  2. `dota_cast_and_item_event_registrations_at_main`：十一键在册读数。
  3. `dota_item_pickup_event_fires_script_triggers`：Pickup 发射 138 行逐行真求值＋0x80256 短路＋零结构化失败。
  4. `dota_item_charge_consumption_contract`：2 充能三调形＋哨兵位。
  5. `dota_cast_machine_emits_five_phase_events`：玩家桶五阶段事件码序＋phase_check 真值表＋start_cooldown（0xd01be）/on_cooldown_done。
  6. `dota_cast_effect_event_fires_script_triggers`（`#[ignore]`）：施法事件发射通道验收位。

## 读数（严格模式，主目录，TMP/TEMP 指项目子目录）

- `cargo test --workspace --no-fail-fast --test dota_castshop_e0328 -- --nocapture`：**5 passed／0 failed／1 ignored**（0.82s），EXIT=0。
- 同套件 `-- --ignored`：0 passed／1 failed，EXIT=101——验收位按登记红（施法事件 fire 通道未建模）。
- 同域回归：dota_firstattack_e0328、dota_buy_hero_e0328、evidence_index_format，EXIT=0。
- `cargo check -p war3`：EXIT=0。
- rustfmt：四文件桩副本单文件 --edition 2021 格式化，--check 通过；纯 LF。
- 全量未跑（多窗口令）。

## 未决项

1. **施法事件发射通道未建模**（现状钉）：`CastMachine::emitted` 只收集事件码，产品没有域层施法事件 fire 通道——0x80312 的 154 行在册触发器无从由施法链触发；验收位 `dota_cast_effect_event_fires_script_triggers`。
2. 订单下发面（Y-③，沿首攻刀）：购买/施法的玩家输入链未建模。
3. 背包六格（`inventory`）挂接、合成（E-0309 `U-I14/U-I15` 截体内部）与属性加成（bonus）在对局运行链的接线未取——本刀只断言充能消耗契约与物品事件回调。
4. spell/effect.rs 效果体域（U-S20 逐类闭合）归 SPECEFF 窗系。

## 账目

- `crates/war3/tests/dota_castshop_e0328.rs`＋`crates/war3/tests/dota_castshop/{mod,pins,harness}.rs`（新）。
- `docs/DOTA_STATUS.md`：§5 依据行加施法与购物测试链接；§8 加核对记录。
- `docs/evidence/e0328.md`：尾部追加消费注记（DOTA-CASTSHOP-W）。
- 本记录。
- 项目记忆指针行（INDEX-battle）。
- EVIDENCE.md／TRACKS.md／tr-battle／对局台账／e0310/e0309 正文零触碰；DOTA-TRIG-W 在跑件与用户清理窗动作零触碰。
- 工作件与日志在 `.local/dota-buy-w/`，不入仓。
