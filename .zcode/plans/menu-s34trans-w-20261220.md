# 任务记录：MENU-S34TRANS-W（menu 台账 R519·2026-12-20）

## 目标

R518 沿留①兑现＝E-0244 勘误节 L200 后半句「§S3/S4 逐体指令表逐句落产品面」消费落码：把 e0244b-menu-ev3-static §S3（c9 体 FUN_6f09bcc0 七站）/§S4（c8 体 FUN_6f09bb60 五站）逐体指令表逐句转录落 `game_input/router_arms` 产品面（转录面域窗点名兑现）。任务面前半（emu §E2/§E3 位形对拍）已由 R518（ad5ec8b98）落库＝本窗不重复。

## 证据 ID 与资源/REA 依赖

- 权威面：`docs/evidence/e0244.md` 勘误节 L200 后半句＋消费注记·router_arms 位形刀（R518）沿留①。
- 静态锚：`evidence/summaries/e0244b-menu-ev3-static.txt`（blob 真身 sha256 `7faec8dbac5ef0cf79063d3b4708849808d744d440da2cb94e4bee81ef056706`）§S1/§S3/§S4。
- 验收向量：`evidence/summaries/e0244b-menu-ev3-emu.txt`（blob 真身 sha256 `a3f75d1944cedc596e616810a66b4eabfb292264c0cd0b1f43817bd64b2e6dba`）§E2/§E3。
- 模型来源：`evidence/parsers/probe_e0244b_menu_ev3_{static,emu}.py`（cdba4aab9 在档）。
- 交叉面（只读 join）：`game_input/input_targets.rs`（清站 0x6f09bd16 登记面）、`game_hud/frame_slot14.rs`（同体 c8 HUD 面·三全局同址异名域）。
- Game.dll sha256 `e04d1716…0c3a` 动前实跑全等。
- **零新 REA job**（查库零空洞：§S3/S4 全部断言在档；工作树摘要哈希与登记值不同＝autocrlf CRLF 检出形伪影，按 blob 口径核对全等）。

## 实现范围

- 新子模 `crates/war3/src/game_input/router_arms/instr_table.rs`（pub mod）：§S3/§S4 站级指令表 `Station{site,anchor,desc,chain,dispatch}`（站址/站转录体逐行走摘要断言行）＋体界 C8 len=99／C9 len=118（§S1·sha256 登记面＝consume1 不复制）＋链形枚举 {ThreeLevel/CaptureElseTakeover}＋派发事实 DispatchTarget 四形·DispatchArg 复用 R518 单源＋守卫公式原语 `guard_open`＋「指令级站序≠派发级序」转录注记（c9 链2 求解站在清站前、派发站 sec98 在清站后＝可观测派发序 sec94→清站→sec98 不变）＋lib 自检测试 table_integrity。
- `router_arms/mod.rs`：只加 `pub mod instr_table` 接线＋头注边界行「指令表转录层已落（R519）」；文本层 route_mouse/MouseDispatch 与位形层 bitform.rs 零触碰。
- 新套件 `crates/war3/tests/menu_misc_ev3_consume3.rs`：摘要身份钉＋§S1 体界 join＋§S3/§S4 断言行逐行机械对表＋指令表×位形层 join＋emu §E3 got 派发序机械解析 join＋交叉面 join（input_targets/frame_slot14/guard 公式）。
- 共享档：menu 台账 R519 节、tr-glue 前沿 R519 已落码行、e0244.md 消费注记·指令表转录刀、EVIDENCE.md E-0244 行（开发列早段瘦身「M-MISC-W1：勘误③消费（TargetChain 改序九组合全表）；」迁详情档承载＋两列尾加 token）。

## 未决项（不自取·沿留）

- E-0244 未决②–⑥ 原样。
- S4.reload（0x6f09bb93）运行期语义＝运行期域·他机（R518③承原样）。
- R517 沿留 cs_init 多站惯例逐站钉＝取证面。

## 验证结果（实际输出·聚焦口径）

- `cargo check -p war3 --lib` EXIT 0 零警告（36.39s·含他窗构建排队等待）。
- lib router_arms **13/13**（12 既有＋新 instr_table::tests::table_integrity；`cargo test --workspace --lib router_arms`）。
- 新套件 `menu_misc_ev3_consume3` **7/7**（`cargo test --workspace --test menu_misc_ev3_consume3`）。
- 同域九套件 **104/0**：battle_input_e0335 16·e0335b 9·e0335c 10·game_input_e0094_e0213 23·input_cmdqueue 18·input_mouse_click 2·menu_misc_ev3_consume1 11·consume2 11·mousehit_e0244 4——与 R518 基线读数同形。
- rustfmt 触及三件 CLEAN（instr_table.rs 一处折行修后幂等；mod.rs --check 递归子模通过）。
- evidence_index_format：受保护 swap 跑法（备份→swap 本窗 blob→跑→恢复→sha256 对拍 IDENTICAL），读数见提交前复核。
- **全量未跑（多窗口令）**；game_input TEMP 根直写环境红以 TMP/TEMP 指项目子目录规避（R580 同判）。
- 班中自检红三笔全检查侧（模型零改）：DispatchStep 字段名 `vtable_offset` 非 `vt_off`（两度）；全零组合主派 None 未分流；guard_open↔mask_gate_open 误写取反＝同公式恒等。

## 对账

- 开工 fetch HEAD==origin/main==d38a403b1（调度基点一致）；班中基点前移两笔 {18c974e5a＝battle R583 CTRLGROUP 三棒、de1634a86＝render R245 Q2LEASE-EV2}＝触及面与本面零交集（其 EVIDENCE 行改动只触 E-0291/E-0328；modes.rs 只动 CSelectMode 段）；共享档 blob 落位前自 de1634a86 现读重建。
- 台账末节现读 R518＝取 R519（零占用）；盘面他窗在途件（sdbhost20 两 M·render-leasetask-w ??·q2sub tail ??）零触碰零卷入。
