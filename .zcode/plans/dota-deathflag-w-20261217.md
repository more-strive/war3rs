# DOTA-DEATHFLAG-W 任务记录（2026-12-17·battle 台账 R464·写码窗）

## 目标

E-0318 R449 沿留②「死亡旗标写方接线」消费落码（DOTA-DEATHFLAG-W）：承伤/死亡链路把死亡旗写面（bit8 0x100 为 DEAD 读侧判定位，另两位按证据位选择性）同步到世界态 `UnitRecord.flags_5c` 的产品化接线。此前产品死亡处理器⑤⑥步只作用于执行链显式输入域 `AttackTargetFace.damage.flags_0x5c`，世界态同步未建模（套件 DEAD 旗用 `set_unit_flags_5c` 直注＝测试/宿主面）。

## 证据 ID 与查库

- **在档引用（零新取证·零 REA job）**：
  - E-0318 增补（BATTLE-DEADARM-EV R444）：IsUnitType case1 DEAD 读侧＝叶体 `0x6f671fc0`＝`flags_5c>>8&1`（bit0x100）；null→0；R445（DEADVT-EV）无派生类覆写分叉对全部单位有效。
  - E-0247：死亡处理器⑤腐化就位 `+0x5c|=0x200`＋⑥旗标步 `+0x5c|=0x100|0x20`（同 dword 单源 OR 写）；死亡跨越判定（0.4f+0.005f 容差带＋零阻死→Died，`entity_store::death_gate_e0247` 单源）；三键发射契约 0x80214→0x80235→0x80259。
  - R449（DOTA-KILLSETTLE-W d6b324b3）套件钉值：死亡处理器写面值 `0x100|0x20|0x200`→1；位选择性（仅 0x200→0·仅 0x20→0·仅 0x100→1）。
  - R447（DEADTAILS-EV）：GetKillingUnit 链尾全闭＋「harness 不复刻句柄池」收口。
  - 产品面现状：`death.rs` death_process（⑤⑥写 AttackTargetFace 面）／`execute.rs`（PipelineApplied.death 三态→death_process）／`records.rs` UnitRecord.flags_5c／`state.rs` set_unit_flags_5c（测试/宿主注入面）／`events.rs` emit_unit_death（发射面）。
- **资源/REA 依赖**：零（纯消费）。语料＝testdata DotA v6.83d（严格语料门 skip_or_fail）。

## 实现范围（产品两件＋测试新件）

1. `crates/war3/src/world_runtime/attack_chain/death.rs`：新增 `pub const DEATH_WRITE_FACE_5C: u32`＝`rd::gates::FLAG_DEAD | chain_gates::DEATH_FLAG_0X20 | decay_mod::FLAG_READY_0x200`＝0x100|0x20|0x200（写面并集单源，证据注记在档）。
2. `crates/war3/src/script_runtime/tick_exec/events.rs`：新增 `TickExecDomain::apply_death_chain_flags_5c(report: &DeathProcessReport) -> Option<u32>`＝按 `|=` 把写面并集同步到 `core.units[emission.dying].flags_5c`（保留既有位；垂死句柄取 `report.emission.dying`——u32 承 i32 位型，`as i32` 位型回转〔产品句柄域=i32·先例 harness `target as u32`〕；无记录→None）；函数置 `emit_unit_death` 之前＝引擎序⑤⑥写面先于⑦发射。
3. `crates/war3/tests/dota_deathflag_e0318.rs` 新套件 4 测试（严格语料门；台架复用 `dota_lane/mod.rs`＋`dota_firstattack/harness.rs`＋`dota_killsettle/mod.rs` failure_reasons）：
   - ①非致死承伤（先例钉值 dice=2/sides=6/0x2AAA_AAAB×2→3.0 落血 30→27）→死亡链零产物＋世界态零死亡写面＋DEAD=0。
   - ②致死承伤（先例钉值 dice=9/sides=6/0xFFFF_FFFF×9→46.0≥30）→死亡链报告→产品同步→读侧 DEAD=1（脚本桥）＋攻击者 DEAD=0；写面常量对合 0x320＋journal ⑤DecayReadyBitSet/⑥DeathFlagsSet 逐行。
   - ③OR 语义：既有位 0x10 保留＝0x330（非覆写形）。
   - ④同步后发射窗：三键序＋0x80214/0x80235 全量分发 202/45 钉值＋原两拒点（GetKillingUnit/IsUnitType）维持清空。

## 未决项

- 零证据空洞登记：接线点证据（死亡跨越判定站/死亡处理器写面/读侧/发射窗）全部在档闭合，本刀未发现新空洞。
- 沿留（非本刀面）：R449 沿留①③（结算脚本值面/killer=None deeper 分支＝结算域窗）；R461 沿留①–④（tween 域深链＝取证窗按需）；R444 沿留③（运行期真值谱＝他机）；腐化触发体 FUN_6f67e8c0 独立后续站与 KillUnit 轻路径不在本刀域（BATTLE_MODEL 声明面）。

## 验证结果（实际输出）

- `cargo check -p war3`：EXIT=0 零错误（两次：常量/函数落码后与位型回转修后各一）。
- `cargo test --workspace --test dota_deathflag_e0318`：**test result: ok. 4 passed; 0 failed; 0 ignored**（EXIT=0）。
- 同域回归（workspace 定向）：
  - `dota_killsettle_e0318`：ok. 4 passed; 0 failed（EXIT=0）。
  - `dota_firstattack_e0328`：ok. 5 passed; 0 failed; 1 ignored（忽略位=订单 Y-③ 既有验收位；EXIT=0）。
  - `dota_lane_spawn_e0328`：ok. 3 passed; 0 failed（EXIT=0）。
- `rustfmt --edition 2021 --check`（death.rs/events.rs/dota_deathflag_e0318.rs）：CLEAN。
- 自检红一轮：`apply_death_chain_flags_5c` 首版用 `i32::try_from(dying)` 对负句柄位型（u32 承 i32）必败返 None＝套件 ②③④ 红——改为 `as i32` 位型回转（非值转换）后 4/4 绿；机器读数为准。
- **全量未跑（多窗口令）**。

## 对账与取号

- 初 fetch 后 HEAD=origin/main=18414ab4（battle 台账 HEAD blob 末节现读 R461）＝初取 R462；班中重 fetch 两笔姊妹窗续棒先落库＝R462（cc7a1ee7 BATTLE-TWNCH-EV＝R461 沿留① tween 通道两体）＋R463（073c347e BATTLE-POOLINS-EV＝R462 沿留① 池分配器两体）＝**撞号让号改取 R464**（全量改号回放·两笔均 tween/池深链取证面与本刀零交集）。台账末节现读 R463，本窗取 R464。
- 姊妹窗 BATTLE-SETTLEVAL-EV（sess_5717b3ad）续棒各轮 idle 无在途冲突；本窗死亡旗标面与 R462/R463 两笔零交集。
- 盘面 M 件（audio/menu 台账、e0213/e0224/e0294/e0331、tr-audio/tr-battle/tr-glue）＝他窗在途/BLOBFILE 伪影＝零触碰；本窗共享档增量全走 HEAD blob 真身构造（BLOBFILE·显式 --base 073c347e·提交前重 fetch）。

## 班中对账三阶（撞号让号＋二阶卷入事故与订正笔）

- **一阶（本窗落库）**＝初提交 25c93309（R464 节＋前沿行＋产品两件＋套件＋任务记录＋e0318 消费注记七件落库）。
- **二阶（他窗卷入事故）**＝MENU-R461-EV ae2f6f11 卷入删除本窗七件（temp-index 提交时他窗工作树在途删除态被卷入）；他窗恢复笔 e65428c6 以工作树现态回填本窗五件（events.rs +27/death.rs +9/套件 +272/任务记录 +48/e0318.md +6＝本窗产出零丢失）——**但共享档 battle 台账/tr-battle 以陈旧盘面（BLOBFILE 检出形不回写）入库＝回滚姊妹窗 R459（BATTLE-TWEEN-EV 8749ca9e）/R460（BATTLE-FLAGBIT-EV e1691d14）/R461（BATTLE-NOTIF-EV 8535cbb4）/R462（BATTLE-TWNCH-EV cc7a1ee7）/R463（BATTLE-POOLINS-EV 073c347e）五节五条前沿行**（e65428c6 stat：台账 -40/tr-battle -5；且已推远端）＝二阶事故。
- **订正笔终态（如实）**＝本窗为当事窗曾准备执行恢复（五节五行原文自 073c347e 历史 blob 权威面取回·diff 纯净核＝台账 vs HEAD 仅 +40 行五节/tr-battle 仅 +5 行五前沿行·零删除零修改）；**但 CAS 两次被拒（基点连续前移 79fb6e1c BATTLE-WRITABLE-KNIFE/949ff4f2）后核 949ff4f2 树发现姊妹窗续棒链（BATTLE-SETTLEVAL-EV）订正笔已代恢复**＝台账 +54 行（R459..R463 五节＋本窗 R464 节自 25c93309 blob 原文重放）＋tr-battle +6 行（六条前沿行）＝**本窗取消订正笔提交＝零重复登记**（79fb6e1c 基构造的两 blob 弃用留 .local）。核 HEAD（949ff4f2）树终态：台账末节=R464✓、六条前沿行全在✓、可写刀行（79fb6e1c）保留✓、本窗五件产出全在✓、本地=远端=949ff4f2✓。**登记瑕疵（如实登记）**＝tr-battle 前沿行现文件序曾=R459→R464（与「最新置顶」惯例相反）＝**已由姊妹窗 bc165e94 前沿行序订正笔自行修复（R464→R459 最新在前）**＝本窗零代修。
