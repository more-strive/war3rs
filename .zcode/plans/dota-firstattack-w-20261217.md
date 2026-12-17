# 2026-12-17 DOTA-FIRSTATTACK-W 任务记录：DotA 样本首次攻击世界态链消费落码（续棒 1）

## 目标

对应 `docs/DOTA_STATUS.md` §7 建议验证顺序第 3 步「完成首次攻击」（移动命令、路径、攻击目标、命中、生命值变化和事件回调）的世界态链 headless 断言。UI/输入面不取；镜头零触碰。

## 对账

- 续棒令基点＝39c1861d（调度令写 39c1861d，实际 fetch 后现顶 7259f30a——SPELLSLOT-EV、RENDER-MTX10-EV 对账、BATTLE-UIREAL-EV 对账三笔他窗提交，与本窗文件零交集）；「首次攻击」行未被消费。
- 本窗前身（同会话第一棒 DOTA-BUY-W）已收班：02e19add＋39f4b10b 两笔已推。
- 落库前重 fetch（提交前一刻现读 HEAD）；共享档 blob 以现 HEAD 重造、显式 `--base`。
- 盘面：用户手开窗「清理未提交与已删除文件」在清理盘面——本窗只动本窗文件与 BLOBFILE 共享档增量，零触碰其他盘面件。

## 证据 ID

- E-0257 消费刀二（`attack_chain` 模块头）：攻击执行链全序＋caseD_1（FUN_6f476f80）＋掷算（FUN_6f47b230/FUN_6f678540/FUN_6f1ce740）。
- E-0240：承伤管线（`receive_damage` 单一源）＋damage native 入口。
- E-0247＋E-0264 面⑤：死亡跨越 0.1f 早警＋死亡站七步（FUN_6f656da0 全序）＋赏金门 +0x19&0x800。
- E-0263：三键发射契约（0x80214→0x80235→0x80259，真分发归 `tick_exec::emit_unit_death`）。
- E-0328 增补二 Q1：`emit_unit_interaction` 攻击族两键（0x80212→0x8023e）＋玩家级窗载荷对。
- E-0210 边界 Y-③：IssueTargetOrder 记录面、下发核深体沿留。
- E-0269：cap=DAT_6fbb81d8 运行期 1.0f；GetKillingUnit 0x6f1e2dc0 字节全臂（读侧 killer 解析体未逐＝在档结构化拒点）。
- 脚本原文（原版文件解析数据）：`UMI(t,EVENT_PLAYER_UNIT_ATTACKED)` 60 处（代表块 `LCO` L21615–21625）；`TriggerRegisterUnitEvent(…,EVENT_UNIT_DEATH)` 205 处（代表块 `U5I` L4233–4242）。

## 资源/REA 依赖

零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读。输入与语料门同前两刀（`tests/dota_lane/mod.rs`，严格模式）。

## 调查经过（临时探针两案，定稿前已删）

1. **订单面**：`IssueTargetOrder(攻击者,目标,true)` 返真、`target_orders` 落 `(目标,1,true)`——不下发（Y-③）；负坐标创建位被对账站钳 0（缺口 A 面，套件基点取首帧后读数）。
2. **执行链**：`execute_attack` 全序九站（致死）／八站（非致死）；掷算种子＝`(d×sides)>>32` 每骰一次 draw（0x2AAA_AAAB→每骰 1、0xFFFFFFFF→每骰 5/骰面 6）；死亡站八行含 EmitUnitDeath 契约；事件回调发射面（emit_unit_interaction／emit_unit_death）真求值 DotA 登记触发器，死亡窗内两在档拒点（GetKillingUnit killer 解析体、IsUnitType case1 DEAD 虚调臂）。

## 实现范围

- 新套件 `crates/war3/tests/dota_firstattack_e0328.rs`（根，6 测）＋子模块 `crates/war3/tests/dota_firstattack/{mod,pins,harness}.rs`，零产品代码改动：
  1. `dota_attack_event_registration_blocks_match_script`：LCO/U5I 两块逐行对拍＋脚本侧总量（60/205）。
  2. `dota_attack_and_death_event_registrations_at_main`：四键在册读数（0x80212=33 行/3 触发器、0x8023e=0、0x80214=202 行、0x80235=45 行＝45 触发器）。
  3. `dota_attack_order_is_record_only`：IssueTargetOrder 返真落记录、对账后位置走时 8 帧不变。
  4. `dota_first_attack_executes_and_lands`：非致死支（3.0 落血 30→27、八站序、无死亡站）＋致死支（46.0 落血 30→0、死亡站八行、三键契约 0x80214→0x80235→0x80259）。
  5. `dota_first_attack_callbacks_fire_script_triggers`：攻击族 33 行逐行真求值＋0x8023e 短路；死亡三键 202 行分发（动作 35 条）＋45 触发器分发；拒因现状钉＝恰两在档缺口（GetKillingUnit killer 解析体未逐／IsUnitType case1 DEAD 虚调臂），无其他。
  6. `dota_attack_order_drives_attacker_to_target`（`#[ignore]`）：订单下发面验收位。

## 读数（严格模式，主目录，TMP/TEMP 指项目子目录）

- `cargo test --workspace --no-fail-fast --test dota_firstattack_e0328 -- --nocapture`：**5 passed／0 failed／1 ignored**（31.3s），EXIT=0。
- 同套件 `-- --ignored`：0 passed／1 failed，EXIT=101——红于订单驱动验收位（攻击者位置未收敛）＝缺口按登记红。
- 同域回归：dota_buy_hero_e0328 6/0/2、dota_tavern_select_e0328 3/0/1、dota_tavern_world_e0323 3/0/2、evidence_index_format 6/0/0，EXIT=0。
- `cargo check -p war3`：EXIT=0。
- rustfmt：四文件桩副本单文件 --edition 2021 格式化，--check 通过；纯 LF。
- 全量未跑（多窗口令）。

## 未决项

1. 订单下发面（Y-③ 沿 E-0210）：移动命令→路径→攻击目标的玩家输入链未建模；验收位在档。
2. GetKillingUnit killer 解析体（E-0240 填充锚在档、读侧尾调体未逐）与 IsUnitType case1 DEAD（vt+0x13c 虚调臂）——归 E-0240/E-0318 域窗落码后死亡处理器链走通。
3. DotA 单位数据未装载（§2）＝武器槽/生命域显式供给；原版武器数值未取证。
4. 弹道飞行积分（attack_chain 沿留④）、距离门/追击（站未证）不取。

## 账目

- `crates/war3/tests/dota_firstattack_e0328.rs`＋`crates/war3/tests/dota_firstattack/{mod,pins,harness}.rs`（新）。
- `docs/DOTA_STATUS.md`：§5 依据行加首攻测试链接；§8 加核对记录。
- `docs/evidence/e0328.md`：尾部追加消费注记（DOTA-FIRSTATTACK-W）。
- 本记录。
- 项目记忆指针行（INDEX-battle）。
- EVIDENCE.md／TRACKS.md／tr-battle／对局台账／e0257/e0240/e0247 正文零触碰。
- 工作件与日志在 `.local/dota-buy-w/`，不入仓。
