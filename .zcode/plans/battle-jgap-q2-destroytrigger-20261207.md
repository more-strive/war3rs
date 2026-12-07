# JGAP-Q2-W DestroyTrigger 延迟关系解除请求登记消费刀任务记录（2026-12-07，对局线）

## 目标

消费 E-0245 增补（JGAP-EV）Q2＋E-0292 定谳：`DestroyTrigger` 由「体未取」结构化拒改落
已证行为——脚本入口（`TriggerHost::call` 正常 native 分发）＋一次性延迟关系解除请求登记。
纯消费写码窗：零新 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID。开工基
`01be5493`。

## 开工核

- `python -I scripts/window_stage.py sentinel --fix`＝SENTINEL: clean。
- 语料双哈希核对（testdata/WarcraftIIIFrozenThrone）：`War3.exe`
  `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`Game.dll`
  `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` 与任务书/基准表一致。
- 轮号：R134=Q8VER-W、R135=JGAP-Q1（10a20a7c）、R136=FXENV-EV4W（b15b927c）先后
  保号落库（本窗作业期间三窗入库，未触本窗五文件）；本窗认领 **R137**（先认领先
  提交保号；任务记录初稿误认领 R136，与 FXENV-EV4W 交接注记冲突，按先提交保号
  惯例让至 R137）。
- 文件圈定：`trigger_host.rs`＋`tests/jass_trigger_e0211.rs`＋
  `tests/battle_boolexpr_e0211/{domain,nested}.rs`＋collections.rs 一行注释订正（本刀
  行为变化所致陈旧）＋本记录。**不触碰** timers.rs/state.rs/审计/共享台账他窗段。

## 证据 ID 与依赖（查库先行，命中即引；零新 job）

- **E-0245 增补（JGAP-EV 2026-12-06）**（`docs/evidence/e0245.md` 增补节）：壳体
  `0x6f1df7d0` 12 条全录——ECX=[ebp+8]→`FUN_6f1d1410` 解析门；null→`pop ebp; ret`
  静默 void（EAX=0）；命中→`edx=[obj]vt; ecx=obj; pop ebp; jmp [edx+0x5c]` 尾跳槽23；
  CTriggerWar3 vt `0x6f975340` slot23(+0x5c)=`0x6f0385d0` 继承共享体直读；清表原语
  三联分立（动作 `8dc0`／条件 `8e90`／事件 `8f70`）＝Destroy* 本体不清任何表。
- **E-0292 定谳**（`docs/evidence/e0292.md`，契约闭合 2026-11-19）：vt+0x5c 全族=
  「延迟关系解除请求登记槽」非立即销毁槽；槽23 薄壳 `0x6f0385d0`（代理桶查
  `FUN_6f037350` {+0x10=tag,+0xc=idx}→lga+ 门 `0x2b61676c`）→真体 `0x6f10a830`：
  `[桶+0x20]==0` 幂等门→`CSiRequest<VPrRelation>` 构造（`FUN_6f10aa60`，RTTI 串
  `0x6fb7f040` 直证）→桶+0x20=请求；**无立即句柄除名/容器回收/表清/排程取消**；真回收
  =PrRelation 请求泵（未决①，沿留）；重复 Destroy* 全静默（桶+0x20 已设→解析门 null）。
- 摘要钉值：`evidence/summaries/jgap-ev-static.txt` §Q2＋`jgap-ev-emu.txt` E3/E4/E5；
  产品先例＝DestroyTimer（E-0292 消费注记）/DestroyGroup/RemoveLocation（消费注记二）
  =`destroy_requested` 一次性旗标（幂等静默）不除名容器。
- **原始输入核验（本窗实测）**：raw `out-20261119001530-e0290a-destroy-slot-0zka.json`
  `content[].text` JSON 解析——`0x6f0385d0` procedure_assembly 10 条与 E-0292 §③ 逐条
  对合（`CMP [EAX+0xc],0x2b61676c`／`JNZ 0x6f10a830`）；raw
  `out-20261119001703-e0290b-timer-vt-s3vo.json`——`0x6f10a830` procedure_pseudo_code
  ＝`if ([in_ECX+0x20]==0){…FUN_6f10aa60(in_ECX,…); [in_ECX+0x20]=uVar3}` 幂等门＋请求
  写位；subject.digest 两件均=e04d1716…（基准同）。jgap-ev 两探针 fresh 复跑（零桥、
  盘面 Game.dll 直读）：static **91/91 PASS**、emu **31/31 PASS**（`--check` MISMATCH
  ＝stdout 末尾 `PASS=… FAIL=0` 统计行伪影，正文行逐字节一致——diff 仅尾两行）。
  jgap-ev 为零桥窗无 REA raw，原始输入=两探针＋两摘要＋盘面字节（均在库闭合）。

## 证据契约（写码前登记）

- **权威面**：e0245 增补 Q2 壳体 12 条＋e0292 §③ 槽23/真体逐句＋emu E3（null 静默）
  ／E4（真壳→桶查→真体派发）向量；机械转录＝壳体控制流（解析门→静默/登记）。
- **契约条目**：
  1. 分派沿守：`DestroyTrigger` 已在 `TRIGGER_DOMAIN`（native.rs 单一分派
     `TriggerHost::call`），本刀只改宿主臂，分发零改动。
  2. 解析门产品形＝触发器类型门（`trigger_of_mut`）：null（0）／未知句柄／非触发器对象
     （boolexpr、tcnd/triggeraction 包装）→None→**静默 void**（`Ok(null_slot)`）——壳
     null 支 `pop ebp; ret` 同形（emu E3）。
  3. 命中→`TrigObj::Trigger` 新字段 `destroy_requested: bool` 一次性置位
     （TimerObject/GroupRecord/LocationRecord 同形承载）；幂等＝重写 true 零增量副作用
     （引擎=桶+0x20 已设→解析门 null——观察面一致）。
  4. 零表清/零除名/零队列触碰：conditions/actions/六计数字段/cond_removals 不动；
     `pending`/`ring` 已入队动作保持原状态；`TriggerClearActions` 独立路径沿守
     （三联分立）。已请求触发器后续 TriggerEvaluate/TriggerExecute/fire 照常命中
     （泵未跑行为）；真回收=请求泵＝E-0292 未决① 沿留，本刀交付截至请求登记。
  5. save/restore：六字段 wire（E-0211 存档域体级序）无旗标槽＝不建模持久化（运行态
     会话状态，沿守不扩面）。

## 验收输入与预期（全部先于代码登记）

| # | 输入（`TriggerHost::call` 正常入口） | 预期 |
|---|---|---|
| a | CreateTrigger→AddCondition→AddAction→DestroyTrigger(t) | `Ok(null_slot)`；`object(t)`=Some(Trigger{destroy_requested:true, conditions/actions 原样}) |
| b | DestroyTrigger(t) 重复调用 | `Ok(void)`；旗标仍 true、对象其余零变化（幂等静默） |
| c | DestroyTrigger(0)／未知句柄／boolexpr 句柄／Wrapper 句柄 | `Ok(void)`；对象表零变化（三种无效句柄） |
| d | TriggerExecute 已排队动作后 DestroyTrigger(t) | `take_pending_actions` 返回原 [entry, trigger=t] 原状态 |
| e | 旧拒绝断言（jass_trigger_e0211 `host_boolexpr_tree_and_attach` 尾） | 撤销 DestroyTrigger Err 断言；TriggerEvaluate 叶拒锚断言沿守不动 |
| f | battle_boolexpr_e0211 domain.rs/nested.rs 拒面发生器 | `DestroyTrigger(null)`→`DestroyForce(null)`（现行 ArmedReject 沿守臂「vt+0x5c 析构槽体未转录（E-0245 未决⑦）」；同套件 walkform.rs 同发生器先例）——叶计 0／journal Err 行／后续语句停走覆盖不变，断言改「拒:DestroyForce」 |
| g | 共享审计联动（空参探针） | DestroyTrigger 分类 ArmedReject→ArmedOk（族锁只锁有臂数 64/64 不变——实测读数入本记录，审计文件归并行 Q1 窗/归属窗合入） |

## 实现范围

- `script_runtime/trigger_host.rs`：`TrigObj::Trigger` 增 `destroy_requested` 字段
  （证据注记）；`CreateTrigger` 构造站补初值 false；`DestroyTrigger` 臂＝类型门静默
  void＋一次性旗标（替换原 `Err(TriggerUnsupported)`）；头注「明确不支持」面更新。
- `script_runtime/tick_exec/native/collections.rs`：DestroyForce/RemoveRect 臂注释订正
  （「与 DestroyTimer/DestroyTrigger 同策」已被本刀推翻——改为 E-0292 定谳＋Force/Rect
  对齐未消费沿守口径；纯注释零行为）。
- 测试：`jass_trigger_e0211.rs` 旧拒绝断言更新＋新 2 测（a/b/d 合一＋c）；battle_boolexpr
  两文件发生器替换＋注释。
- 其余 8 处 `TrigObj::Trigger` 站全为 `..` 解构（本窗逐点核）＝零波及；save_restore
  六字段模式不含旗标＝契约条目 5，零改动。

## 未决项（沿留，非阻塞）

- **E-0292 未决①**：`CSiRequest<VPrRelation>` 处理泵（桶+0x38 链读者）——真回收执行者
  与 fire 排程/销毁请求相互作用；本刀只登记请求，泵面归后续取证/写码循环。
- Force/Rect 两名的 destroy_requested 对齐（E-0292 勘误候选登记面）——本窗不动码。
- 行为面扩散观察：地图脚本 `Unit*_DropItems` 族含 `DestroyTrigger(GetTriggeringTrigger())`
  （ev-p2-initbase-consume-closure 在档），拒→静默后此类函数不再中途拒停；melee/停点
  系不在本窗定向清单，全量口径归收班/验收级。
- 审计头注/计数叙述（若有）归审计归属窗合入；本刀实测读数见「验证结果」。

## 验证结果（主目录定向实跑）

- `cargo check -p war3` **EXIT=0**（22 警告均他窗既有文件 unit_decay/production 等，本窗触及文件零警告——grep 复核）。
- `jass_trigger_e0211` **9/9**（旧拒绝断言撤销；新增
  `destroy_trigger_registers_relation_request_once_e0292`＝首次登记+幂等重复+条件/动作/
  `+0x58/+0x5c` 计数保持+已入队动作原状态、
  `destroy_trigger_invalid_handles_silent_void_e0245_e0292`＝null/未知句柄/boolexpr 叶/And
  节点/动作包装五无效输入静默 void+对象表零变化）。
- `battle_boolexpr_e0211` **80/80**（domain.rs/nested.rs 发生器
  `DestroyTrigger(null)`→`DestroyForce(null)`：叶计 0／journal Err 行／后续语句停走覆盖
  不变，断言改「拒:DestroyForce」；walkform.rs 先例同源零变化）。
- `jass_tick_exec_e0211_e0231` **20/20**（R135 并行窗套件共存绿）。
- `native_coverage_audit_e0211` **15/15**；全表读数 **ArmedOk=1180 ArmedReject=111
  TableUnsupported=0 NotInTable=0 Panic=0**（R135 班 1179/112 基上 +1/−1＝本刀
  DestroyTrigger 翻面；拒因直方图零 DestroyTrigger 条目）。
- `evidence_index_format` **5/5**（E-0245/E-0292 两行四 token 增补后全表结构/列上限合规）。
- rustfmt 五码件 `--edition 2021`；trigger_host.rs 被翻 LF 后按行尾守卫配方恢复 CRLF、
  `--check` clean 复核（collections/domain/nested CRLF 保持，jass_trigger 套件原生 LF）。
- fmt/EOL 后与 HEAD 三移（10a20a7c→e987e755→b15b927c，均零触本窗五文件）后全量复跑：
  check EXIT=0＋四套件同数全绿。
- **全量未跑（多窗口令 2026-12-05）**；本窗零 REA job、零 War3.exe 启动/attach、零运行期
  探针、零新 E-ID。

## 收班

- 提交 **`8224e7c22b37`**（window_stage 临时 index，files changed=11 回读核对＝五码件＋
  e0245/e0292 两注记＋EVIDENCE 净增量 2/2＋TRACKS 1/1＋台账 +8/0＋本记录 130 行；
  `git show --stat` 逐件归属核过，三共享文档行落库 grep 核 2/1/1）；CAS 一次过、零卷入
  （提交时工作树仅余他窗 Force/Rect 对齐窗在途 records.rs/新任务记录，零触碰）。
- SKIP-WORKTREE-SYNC 三件＝脚本未回写盘面（本窗已自行以 blob 字节同步
  EVIDENCE/TRACKS/台账盘面，盘面==入库字节）；EOL-NORMALIZE 两件＝e0245/e0292 盘面
  autocrlf 检出形归一入库形。
- 提交后动作＝本节回填（R132/R133 先例同法，独立登记批提交 `2023ac28`）。
- 全量未跑（多窗口令 2026-12-05）；本窗零 REA job、零 War3.exe 启动/attach、零运行期
  探针、零新 E-ID。

## 收班后解耦批（R137 交接注记，2026-12-07）

- `2023ac28` 落库后，并行 **E0292-W 窗**（DestroyForce/RemoveRect 对齐；其任务书
  `battle-force-rect-e0292-consume-20261207.md` 开工基 `10a20a7c`、号位亦认领 R137——
  本刀 `8224e7c` 先落保号，该窗按先提交保号惯例让号）开始在途：collections.rs
  DestroyForce/RemoveRect 臂翻 `destroy_requested` 形＝本刀登记的「Force/Rect 对齐
  未消费沿守」被其刀直接消费，本刀为其改选的拒面发生器 `DestroyForce(null)`
  （domain.rs/nested.rs）随之失效（battle_boolexpr_e0211 混合树 3 红＝本窗两测＋
  walkform〔该窗自修〕）。
- 解耦＝本窗两文件发生器改 `GetTournamentScore(null)`（presentation 臂无条件结构化拒
  ——锦标赛走查 visitor FUN_6f24d610 体未逐＝E-0278 面③界外深体；该窗 walkform.rs
  同发生器先例＝同套件单一发生器一致）；混合树复跑 battle_boolexpr_e0211 **80/80**、
  fmt --check clean、两文件 CRLF 恢复。
- `jass_tick_exec_e0211_e0231` `initbase_four_family_containers` 一红＝该窗在途自修面
  （其 modified 清单内），零触碰。
- 本刀 collections.rs 注释（「Force/Rect 对齐未消费＝结构化拒沿守」）被其刀取代——其
  任务书已明示两窗同域先后落码语义连贯并由其刀接管该注释，本窗零触碰。
- 号位交接：本刀 R137（`8224e7c` 先落保号）；E0292-W 窗让号 R138（由该窗收班自记）。
