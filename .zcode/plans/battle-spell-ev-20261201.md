# S1 窗任务记录：对局线非攻击技能与施法链（Spell/Ability）＋订单下发（Issue*Order）桥接取证（E-0310）

- **开工日期**：2026-12-01
- **窗口角色**：S1 纯取证窗（零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach）
- **开工基线**：`HEAD == origin/main == 92644a794a9f142e0c633234732f8d2780b54f9b`（开工时）；收班对账基 `3b7ffcd20580395e42059ff189cbeb26404746f9`（H2-W 英雄消费刀 `3b7ffcd2` 已先落，台账顺延至 **R47**；R46 归 H2-W）。
- **目标二进制**：`testdata/WarcraftIIIFrozenThrone/Game.dll`（sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，开工实测一致）
- **新登证据 ID**：`E-0310`（全库 grep 零占用；与并行窗 Q1 错开，本窗领 E-0310）
- **文件面**：
  - 新建：`evidence/parsers/probe_e0310_spell_static.py`、`evidence/parsers/probe_e0310_spell_emu.py`、`evidence/summaries/e0310-spell-static.txt`、`evidence/summaries/e0310-spell-emu.txt`、`docs/evidence/e0310.md`、`.zcode/plans/battle-spell-ev-20261201.md`
  - 增量更新（提交前 `git fetch` 并基于最新 HEAD `3b7ffcd2` 构造增量）：`docs/EVIDENCE.md`（索引行＋计数 308→309）、`docs/TRACKS.md`（台账行、TR-BATTLE 范围行、前沿行）、`docs/matrix.md`（§3.3 技能/能力与订单下发两行）、`.zcode/plans/battle-parity-ledger.md`（文末追加 R47）
  - 不碰：`crates/` 任何源码（与已落库的 H2-W 窗零交集）

## 目标与覆盖问题（Q1–Q5）

1. **Q1**：技能挂载、等级、永久位与玩家禁用门（`UnitAddAbility` / `UnitRemoveAbility` / `Get/Set/Inc/DecUnitAbilityLevel` / `UnitMakeAbilityPermanent` / `SetPlayerAbilityAvailable` / `AbilityId` / `AbilityId2String`、`CAbility` 基类布局、`FindAbility 0x6f46f440`、`Units\AbilityData.slk` & `AbilityMetaData.slk` 覆盖序核心列）。
2. **Q2**：通用施法状态机（`CAbilitySpell` 虚表与订单接收入口、前置门→前摇 `castpt`→扣蓝与冷却计时器→`UnitResetCooldown 0x6f1fb270`→效果 `EFFECT`→通道/后摇 `castbsw`→结束/打断 `ENDCAST`/`FINISH`）。
3. **Q3**：5 阶段施法事件（`SPELL_CHANNEL`/`SPELL_CAST`/`SPELL_EFFECT`/`SPELL_FINISH`/`SPELL_ENDCAST` 双事件码）与 `GetSpell*` 现场取值及 null 门。
4. **Q4**：`IssueImmediate/Point/TargetOrder*` 订单下发桥接链（名→id 表、`OrderId`/`OrderId2String`、`GetIssuedOrderId`、构造订单记录→`CUnit` 订单槽→`CAbility` 激活体闭环边界）。
5. **Q5**：边界划定（通用 `CAbilitySpell` 框架 vs 数百种具体派生技能效果体）。

## 查库复用与依赖

- E-0002（RTTI 全类列表）、E-0130（四档 MPQ 覆盖序）、E-0210（网络订单码与命令管道）、E-0211（native 表与事件 `+0x80200` 键算术）、E-0250（移动订单链 `0x6f1e94b0`、订单名串区 `0x6f9acac0`）、E-0253 §3（`UnitAddAbility`/`UnitMakeAbilityPermanent`/`IssueTargetOrder` 入口概览）、E-0257（`FindAbility 0x6f46f440`）、E-0308（`SelectHeroSkill`）、E-0309（`CItem_Activate`、`CItem_ConsumeCharge@0x6f63df90`、`vt+0x2d4`）。

## 实现范围

- 纯取证：无行为代码。交付=证据详情档 `docs/evidence/e0310.md`（Q1–Q5 逐项标注 `uc_emu32` 真字节实证 vs 静态 asm 转录；首批可落码契约 **S1–S6**；未决 **U-S1..U-S4**）＋两支探针与摘要。

## 关键结论（详档为准）

- **Q1**：`CAbility` 布局全钉定（`+0x50` 0-based 等级、`+0x38` 永久引用计数、`+0x3c/+0x40/+0x44` 三重禁用计数门、`+0x54` `CAbilityDefData`）；`stride 0x68` 逐级字段与 `AbilityData.slk`（`War3Patch.mpq`，799 行×95 列）精确映射；**`IncUnitAbilityLevel@0x6f1e7340` 原版 `max+1` 特性真字节实锤**（0-based 等级直接对比 1-based `GetMaxLevel`）；`SetPlayerAbilityAvailable` 写 `[player+0x2d0]` 条目 `+0x18 bit0`，未登记默认可用。
- **Q2**：`CAbilitySpell` (`'AAsp'`) `OnEvent@0x6f408360` 9 路跳表；`AAsp_vt3dc_PreCheck@0x6f3ded20` 7 级前置门（`0xdd/0xd1/0xd2/0xb9/0xb8/0x54/0x00`）真字节 11/11；5 阶段 `CHANNEL(Cast)→CAST(castpt)→EFFECT(扣蓝→vt+0x394→冷却)→FINISH→ENDCAST(物品充能)`，计时器事件 `0xd01bb/bc/bd/be`；打断 `0xd0144` 清 `0x1000` 跳过 `FINISH` 直发 `ENDCAST`；`UnitResetCooldown` 剩余 `>0.01f` 时重排 `0.01f` 而非直接清位。
- **Q3**：10 枚事件码（玩家 `0x80310..314` / 单位 `0x80321..325`）与 5 发射站 caller 对位；事件对象 `[ev+0x2c/+0x30]` 存施法技能、`[ev+0x20/+0x24]` 存单位；`GetSpellTarget*` 经 `CAbilitySimpleSpell` (`'AAsm'`) `vt+0x3c8/3cc/3d0`（`+0xe4/+0xe8` widget、`+0xf8` X、`+0x100` Y）。
- **Q4**：`0x6f46a570` 348 条静态订单名↔ID 表；三组 `Issue*Order*` 门控（允许 `0`/`0xdc`）→ `Unit_SubmitOrder@0x6f662bf0`（瞬发 `vt+0x22c`＋500 队列上限）→ `OrderStart@0x6f65d4b0` → `OrderDispatch@0x6f65c590`（`0x6f6680b0` 按 `vt+0x248` 最小优先级）→ `abil->vt[0x0c]` 闭环；`GetIssuedOrderId` 覆盖 `0x80226..228`/`0x8024b..24d`，空订单返 `0xd0142`。
- **Q5**：通用框架（S1–S6）可落码；300+ 派生技能的 `vt+0x394` 效果体明确划出，后续按族分窗。

## 未决项（登记 e0310.md U-S1..U-S4）

- `U-S1`：超距追击子订单 `0x6f3ecdc0`/`0x6f3ed060` 与 `0xd015f/0xd0160` 回投接缝（对接 E-0250 运动链）。
- `U-S2`：引导/持续施法类（`ANcl`/`AHbz` 波次）通道计时器覆写。
- `U-S3`：`GetOrderFlags@0x6f399290` 标志初始化表与 `IssueBuild/Neutral/Instant/Group*Order` 变体。
- `U-S4`：具体派生技能族 `vt+0x394` 效果体与 `Unit_AddAbility_core@0x6f454eb0` 全量 fourCC 工厂绑定表。

## 验证结果（聚焦口径，零行为码不跑全量）

- `python -I evidence/parsers/uc_emu32.py <Game.dll> --selftest`：**10/10 PASS**。
- `python -I evidence/parsers/probe_e0310_spell_static.py`：**140/140 PASS**，双跑 sha256 `a8f6fc8de2e473e3cbf7d1e9492f5da8f438bcd51a7c34b0a0bd42ebcc36336d`（`--write` 后复跑同哈希）。
- `python -I evidence/parsers/probe_e0310_spell_emu.py`：**101/101 PASS**，双跑 sha256 `c53dd8a8a6d686fb604640ba3839c72dbd8368a4a969de6461be8c589e97189d`（`--write` 后复跑同哈希）。
- `cargo test --workspace --test evidence_index_format`：**EXIT=0，5 passed / 0 failed / 0 ignored**（0.22s，日志 `.local/s1-spell-ev/evidence_index_format.log`）。
- 全量 `./war3rs.ps1 test`/`build`：未跑（零 `crates/` 行为码，按取证窗口径）。

## 提交

- 待回填。
