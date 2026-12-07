# TRIGCLEAR-W 写码窗任务记录（2026-12-07，E-0245 增补 JGAP-EV 消费）

## 目标

把 JASS `TriggerClearActions`（`0x6f1f90a0` 壳→`FUN_6f278dc0` 清动作链核）从
`script_runtime/trigger_host.rs` 的「体未取」结构化拒绝改为按 E-0245 增补
（JGAP-EV 2026-12-06）Q2 定谳的行为：正常 native 入口经
`tick_exec/native.rs` 分派到触发器类型门，句柄无效/类型不符＝静默返回 void；
合法触发器清空其动作链（`[trig+0x44]`），条件、事件注册与计数不动。
只消费在库证据：零 REA job、零 War3.exe 启动/attach、零运行期探针、
零视觉/OCR/截图推断。

## 开工核对

- HEAD `66890236`；`python -I scripts/window_stage.py sentinel --fix`＝clean
  （index == HEAD tree）。
- 目标哈希（`testdata/WarcraftIIIFrozenThrone/`，sha256sum 实跑）：
  - War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2` ✓
  - Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` ✓
- 查库先行（命中即引，零重复取证）：
  - `docs/EVIDENCE.md` 索引 E-0245 行（增补列已列「JGAP-EV：销毁壳双体＋
    清动作链核」）；`docs/evidence/e0245.md`「增补（JGAP-EV 2026-12-06…）」
    §TriggerClearActions 壳体逐句＋§FUN_6f278dc0 清动作链核逐句＋销毁语义链定谳。
  - `evidence/summaries/jgap-ev-static.txt` §Q2（0x6f1f90a0 全体 11 条、
    FUN_6f278dc0 全体、CTriggerWar3 vt 0x6f975340 slot23）。
  - `evidence/summaries/jgap-ev-emu.txt` E3/E4（DestroyTrigger 壳）＋E5
    （TriggerClearActions 壳→清动作链真体：载荷 rc 1→0 析构恰一次、free 实参序
    `(node,0x6fb887e8,-2,0)`、链头清零→循环退出、`[nd+8]=0` 幂等写）。
  - 交叉：`docs/evidence/e0327.md` Q3（`TriggerRemoveAction 0x6f1fa420 →
    0x6f27b7b0` 定位 `+0x44` 链节点身份摘链＋元素 `vt+0x5c`＋引用计数递减）、
    `evidence/summaries/e0211p-trigger2.txt`（M③ 三联族）、
    `docs/evidence/e0211.md` M⑥（`FUN_6f278820` 条件链头插 `+0x34`）。
  - `evidence/summaries/e0211m-trigger.txt`：`TriggerAddAction 0x6f1f9010` →
    `FUN_6f278690` 包 CTriggerAction（体未逐＝插入位未证，产品按添加序）。

## 证据契约（逐句定谳面）

1. **入口门**（`0x6f1f90a0`，11 条全录）：`ECX=[ebp+8]` 句柄 →
   `FUN_6f1d1410` 解析；`test eax,eax; je` → null 支 `pop ebp; ret`（静默
   void，无写副作用）；命中支 `mov ecx,eax; pop ebp; jmp 0x6f278dc0`
   （尾跳，ECX=触发器对象）。
2. **清链核**（`FUN_6f278dc0`）：循环读 `[edi+0x44]`（动作链头，`jle` 即空、
   退出）；节点 `{+0/+4=ptr-diff 编码双链, +8=引用计数载荷}`；载荷释放＝
   `dec [载荷+4]`，归 0 时 `call [载荷 vt]`（vt[0] 析构，体未逐沿留）＋
   `[node+8]=0`（第二轮复读已清零必跳过＝SEH 双释放习语，非双析构）；解链
   写 `[解码 prev]=next`、`[next+4]=[node+4]`、`[node]=0`/`[node+4]=0`；
   节点释放 `push 0/-2/0x6fb887e8; push node; call 0x6f1205ce`（emu E5 实参序
   位级实证）；循环退出门＝链头空 → **动作链清空**。
3. **作用域**：`FUN_6f278dc0` 只触 `+0x44` 及其节点——条件链（`+0x34`）、
   事件注册环（`+0x2c`，站级三联第三员 `FUN_6f278f70`）、`+0x58/+0x5c/+0x60/
   +0x74` 计数/裸值均不动（三联族分立：`8dc0`=动作、`8e90`=条件、`8f70`=事件）。
   产品：只 drain `TrigObj::Trigger::actions`，其余字段与对象一律保留。
4. **包装句柄同步**（消费面无直接体证，按现有对象域协议定案）：
   `TriggerAddAction` 返回的 triggeraction 句柄＝CTriggerAction 对象注册句柄
   （`FUN_6f278690`→注册）；清链时载荷 rc→0 触发析构（同 §2），产品侧对应
   语义＝该包装句柄不再解析。产品把 `action_wrappers` 中 `owner==目标触发器`
   的映射整批摘除，使旧包装句柄对 `TriggerRemoveAction` 成为 no-op——尤其
   不能误删此后同 code 入口的新动作。**句柄表注销动作在 vt[0] 深体（未逐）**，
   故本处置是产品侧协议选择，登记在未决。
5. **队列分立**（任务书第 3 条）：动作链清空 ≠ 已入 VM 执行队列的动作。
   产品 `TriggerExecute` 在调用时把 `actions` 快照推入 `pending`（fire 环另队
   `ring`）；`TriggerClearActions` 只 drain `actions`，**不动** `pending`/`ring`。
   引擎侧 `FUN_6f279d30` 构建的每次执行动作环与 `+0x44` 链的引用关系
   （是否持引用、执行期清链是否影响已排队节点）**无体级证据** → 登记未决，
   保留现有队列行为（不因清链回收/改写已入队条目）。

## 验收输入与预期

| # | 入口 | 输入 | 预期 |
|---|---|---|---|
| 1 | 正常 native `try_call("TriggerClearActions", [无效句柄])` | 未注册句柄 / 0 | Ok，返回 void（无错误、无副作用） |
| 2 | `try_call("TriggerClearActions", [错误类型句柄])` | 条件包装 / boolexpr / triggeraction 包装句柄 | 同上（类型门拒；目标触发器动作链不变） |
| 3 | `TriggerClearActions` 空链触发器 | 刚 CreateTrigger | void；重复清空仍 void，`actions` 保持空 |
| 4 | 多动作清空 | AddAction×3 → Clear | `actions` 空；条件表/事件扩展/eval/exec 计数/`gate_kind_064`/`last_result_074` 全保持 |
| 5 | 另一触发器不受影响 | t1/t2 各有动作 → Clear(t1) | t1 空、t2 原样 |
| 6 | `TriggerAddAction → TriggerClearActions → TriggerExecute` | 旧动作置 `ran_old`，清空后 Execute | 旧动作不再被调度（VM 面 `ran_old` 保持 false；`pending` 无条目） |
| 7 | 清空后重新注册（同 code 入口） | AddAction(F) → Clear → AddAction(F) → Execute | 只执行**一次**（计数＋1），证明旧包装不吞新动作 |
| 8 | 旧包装句柄不误删新动作 | AddAction→w1 → Clear → AddAction(同 entry)→w2 → `TriggerRemoveAction(t,w1)` | `actions` 仍含新动作；`TriggerRemoveAction(t,w2)` 才摘除 |
| 9 | 队列分立（产品行为钉值） | AddAction→Execute（pending 已入队）→ Clear | `pending` 条目保留（现有队列行为；未决时序见契约 §5） |

## 实现范围

- `crates/war3/src/script_runtime/trigger_host.rs`：模块头证据段更新；
  `TriggerClearActions` 臂改落码；新增 `clear_trigger_actions`（类型门＋drain）。
- `crates/war3/src/script_runtime/tick_exec/native.rs`：`TriggerClearActions`
  成功后调用包装同步钩子（三分支并列 AddCondition/AddAction）。
- `crates/war3/src/script_runtime/player_trig_geom_natives.rs`：新增
  `sync_legacy_clear_actions`（仅 `owner==t` 的 `action_wrappers` 摘除，
  触发器类型门先行＝无效/错型句柄零副作用）。
- 测试：`crates/war3/tests/jass_trigger_e0211.rs`（宿主层 1/2/3/4/5/9＋VM 面 6/7）、
  `crates/war3/tests/battle_player_trig_geom_e0327.rs`（core 层 8＋清空与计数保持）。
- 共享文档：`docs/evidence/e0245.md` 消费注记、`docs/EVIDENCE.md` E-0245 行
  token、`docs/TRACKS.md` TR-BATTLE 行头插（收班按 HEAD 构造）。
- 不触碰：`DestroyTrigger`（独立任务）、boolexpr 求值、事件分发、HUD/渲染/FDF
  与 `render` 配置（他窗在途）。

## 未决（登记不移交写码）

- U-1：载荷析构 `call [载荷 vt]` 深体（`vt[0]`）——含句柄表注销与
  CTriggerAction 内部释放面，未取。
- U-2：`FUN_6f279d30`/`FUN_6f279d80` 动作环与 `+0x44` 链的引用关系——
  **执行期间清空对已排队动作的时序影响缺证**；调用站=`0x6f1f90a0`→
  `0x6f278dc0` 与 `0x6f1f9100`→`0x6f279d30`→`0x6f279d80`。
- U-3：`FUN_6f278690`（AddAction 包装／插入位）体未逐——产品按添加序承载。
- U-4：`FUN_6f1205ce`（节点 free）深体沿留。

## 验证口径

定向：`jass_trigger_e0211`、`battle_player_trig_geom_e0327`、
`jass_tick_exec_e0211_e0231`、`native_coverage_audit_e0211`、
`cargo check -p war3`；触及 EVIDENCE 索引后加跑 `evidence_index_format`。
**全量未跑（多窗口令 2026-12-05）**。

## 实现与验证结果

（2026-12-07 收刀回填）

- **落码**：
  - `crates/war3/src/script_runtime/trigger_host.rs`：新增
    `clear_trigger_actions(handle) -> Option<Vec<u32>>`（类型门＝仅
    `TrigObj::Trigger`；命中 `std::mem::take(actions)` 返回被清进入字，null／
    条件包装／boolexpr／动作包装一律 `None` 且零副作用）；
    `call` 的 `TriggerClearActions` 臂由 `TriggerUnsupported{0x6f1f_90a0}`
    改 `Ok(Some(null_slot()))`；模块头证据段补 TriggerClearActions 条并更新
    「明确不支持」只剩 DestroyTrigger。
  - `crates/war3/src/script_runtime/tick_exec/native.rs`：TRIGGER_DOMAIN 分派
    成功后（与 AddCondition/AddAction 钩子并列）调用
    `sync_legacy_clear_actions(self, handle_arg(args,0))`。
  - `crates/war3/src/script_runtime/player_trig_geom_natives.rs`：新增
    `sync_legacy_clear_actions`——先 `matches!(host.object(t), Trigger)` 类型门
    （无效/错型零副作用），再 `action_wrappers.retain(|_,(owner,_)| *owner != t)`。
    旧 triggeraction 句柄因此对 `TriggerRemoveAction` 成为 no-op，不误删清空后
    同 code 入口的新动作。
- **边界守持**：只 drain `actions`（`+0x44`）；`conditions`、`trigger_ext`、
  `+0x58/+0x5c/+0x60/+0x74` 全保留；`pending`/`ring` 不动（队列与链分立）。
- **测试**：
  - `crates/war3/tests/jass_trigger_e0211.rs` 新增
    `trigger_clear_actions_clears_chain_only_e0245`（无效/错型句柄静默 void＋
    零副作用、多动作清空、只清动作链、旁路触发器、重复清空、清后重注册可调度、
    队列分立钉值）与 `clear_actions_stops_old_actions_then_reregister_runs_e0245`
    （VM 面 `AddAction→ClearActions→Execute` 旧动作 0 次调度；两次「清空→重注册
    同入口→执行」各恰一次＝hits 2）。
  - `crates/war3/tests/battle_player_trig_geom_e0327.rs` 新增
    `e0327_trigger_clear_actions_wrapper_sync`（core 层：无效/类型不符句柄静默、
    包装表不变；清 t1 后 `action_wrappers` 仅余 t2 项；`TriggerRemoveAction(t1,w1/w2)`
    为 no-op、新动作保留；新包装 w3 精确摘除；重复清空）。
- **定向实跑（主目录）**：
  - `cargo check -p war3` → Finished，EXIT=0（22 条既有 naming warning，非本窗）。
  - `cargo test -p war3 --test jass_trigger_e0211` → **7 passed; 0 failed**。
  - `cargo test -p war3 --test battle_player_trig_geom_e0327` → **7 passed;
    0 failed**（原 6 测＋新 1 测）。
  - `cargo test -p war3 --test jass_tick_exec_e0211_e0231` → **19 passed;
    0 failed**。
  - `cargo test -p war3 --test native_coverage_audit_e0211` → **15 passed;
    0 failed**（native 表零变动）。
  - `cargo test -p war3 --test evidence_index_format` → **5 passed; 0 failed**。
  - `rustfmt --edition 2021 --check`（五个触及文件）→ clean。
- **共享文档**：`docs/evidence/e0245.md` 追加「消费注记（2026-12-07 写码窗·
  TRIGCLEAR-W…）」（直列）；`docs/EVIDENCE.md` E-0245 行开发列＋增补列各一
  token（工作树＝HEAD 纯单行增量，残差核过）；`docs/TRACKS.md` TR-BATTLE 行头插
  R132 段（同上；R131 已被 FXENV-EV4 窗先占号，本窗顺延 R132）；
  `.zcode/plans/battle-parity-ledger.md` R132 节——该文件工作树是陈旧基
  （缺 HEAD 的 R131 段），按 `git show HEAD:` 字节构造 BLOBFILE，不用工作树。
- **未决移交（取证窗）**：U-1 `vt[0]` 载荷析构深体（句柄表注销面）；U-2
  `FUN_6f279d30`/`FUN_6f279d80` 执行环与 `+0x44` 链引用关系＝执行期清空对已
  排队动作的时序影响缺证；U-3 `FUN_6f278690`（AddAction 包装/插入位）；U-4
  `FUN_6f1205ce`（节点 free）深体。
- **全量未跑（多窗口令 2026-12-05＋用户 2026-12-07 令「只跑当前窗口的修改测试」）**。

