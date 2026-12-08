# BOOLEXPR-W6 纯消费写码窗任务记录（2026-12-07）

## 目标

消费 `docs/evidence/e0211.md`「增补Z-3（BOOLEXPR-EV3，R148，提交 5bf55d41）」交付的落码契约四件（C13–C16）：

1. **C13 调码壳全形**（超时叶=0 确定面）：FUN_6f1bfac0 87 条新读数——op 预算 0x493e0 明写压栈（0x6f1bfb48）＋状态臂恰三特判 1/2/6（1/6 同路销子 VM 置空、2 附 FUN_6f18cb00("Script function timeout!", 码+1)）＋其余码原样返＋a5=+tex（0x6f27a1b0 tag getter）上下文注入臂（boolexpr 调码路恒 0）＋解释器出口站全集恰 6（1 正常 RETURN/2 op 耗尽〔pc 先推进再 cmp 预算〕/3 Sleep/4 sync wait/6 未初始化读·压栈/7 除零——无 0 号出口站）＋JASS 布尔返回位型＝帧槽 0 值 dword 原样单字透传无布尔钳制（0x6f7f284c 字节钉；op 预算耗尽 rc=2 出参零写＝超时叶 EAX=0 确定面）＋「返串槽」勘误＝临时子 VM 缓存槽（FUN_6f7e2f40 派生/0x6f7e3900 销 VM；状态 1/2/6 体内销、0/3/4/7 留槽调用方 eval 尾销）。
2. **C14 0x12 通知 VM-attended 边界**：0x12 通知同步内联全序（changed 门 setne→前置 RELEASE(旧)→元素写 FUN_6f7ec6e0→未变化 je 回环零通知→后置 RETAIN(新)→新键名查→臂尾 jmp 派发环头）＋0x11 写先于名查同形；引擎无延迟队列/续体泵概念、臂内嵌套 VM 执行同步完成返回后原地续跑＝产品 0x12 通知调用点 VM-attended 边界与 0x15 臂同构。
3. **C15 槽8 带写契约**（seq 基恒 0）：五族基类槽8 缺省恒零体（FUN_6f0385c0=xor eax,eax;ret 4）＋CTriggerWar3 vt 0x6f975340 唯一覆写 0x6f279450（无条件恒零；直调基类取 seq 基恒 0→双站 seq=0/1、EAX=2 恒定）；槽8 带写真体＝FUN_6f043dd0→REQAPP 0x6f0f26e0（blob 0x2c 整体拷贝＋0x2c 步长记录）＋REQFLUSH 0x6f0f25d0（{4448,0,1,seq,kind,0×4,−1,−1}）·SLOT8 真体双站（站 1 模板 [+0xc]=2＋seq=0、站 2 [+0xc]=1＋seq=1＝movdqu 两模板仅 +0xc 异；out=0 带零写）。
4. **C16 q 解析核**：FUN_6f02f040→FUN_6f03a290 根单例惰建→FUN_6f03a170 自由链 pop／分配链→新 q {+4=0,+8=0,+0xc='+agl',+0x10='+aga'} 计数 ++→FUN_6f03a760 [q+0x10]=[ebx+4] tag 写站·q 经 EAX 返回；emu 三跑＝无类型级缓存（C8「若 q 按类型缓存则全实例共用 kind 对」读法作废——TriggerKindSource 建模面不变）。

## 证据 ID 与资源/REA 依赖（查库命中即引、零新取证）

- `docs/evidence/e0211.md` 增补Z-3 全节（Z-3§1–§6、落码契约 C13–C16、勘误候选四则）；上游增补Z／消费注记Z/Z-2/Z-3/Z-4 沿引。
- `evidence/summaries/e0211-boolexpr-ev3-static.txt`（11,998 B，sha256 `484f5bb3f95d4ab148e52d7cead6f889fd19b73a0f8474c95dd415350f829e9b`，49/49）——G1（调码壳站/出口站/RETURN 位型）、G2（0x12 全序）、G3（槽8/带/族表）、G4（q 解析核）、G5（43 站收窄）行。
- `evidence/summaries/e0211-boolexpr-ev3-emu.txt`（3,756 B，sha256 `a215f332fa4b2717e7f49aa1ed3ee0fd2f8cfd4cff7dfc098e00a13ca1a6bc82`，14/14）——H1（布尔位型/超时出参零写/状态臂 3/7/0）、H2（槽8 真体双站/FUN_6f0385c0 恒零）、H3（无类型级缓存三跑）行。
- 交叉在档：E-0330 §3.1/G6/G9（返回码域/派生销 VM 对合）；E-0242 文末同步收窄段；E-0211 增补K 类型码表。
- 目标二进制 Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（摘要 G0/H0 断言一致；本窗纯消费零 REA job、零 War3.exe 启动/attach、零运行期探针）。

## 产品现承载（开工盘点，基 HEAD=6e84be2a）

- 叶调码两路：域层 `tick_exec/boolexpr_eval.rs` `CoreRealm::eval_leaf`→`runtime.rs` `run_core_entry`（BOOT_OP_LIMIT=300,000＝0x493e0 同值）；臂内 `tick_exec/native/nested.rs` `ArmRealm::leaf_request`→`stream_vm.rs` `run_nested_entry`（BOOT_OP_LIMIT 同值）→`outcome_row` 同映射（status=exit.code、out=return_value.unwrap_or(0)）。
- `leaf_value`（boolexpr/mod.rs）：`(状态码==1)?出参:0` 已落（C2）；超时 rc=2 `return_value=None`→0 已同形。
- `stream_vm.rs` 0x27 RETURN 边界臂＝`EXIT_COMPLETED, Some(slots[0].value)`＝帧槽 0 原值透传（无布尔钳制）已同形。
- `stream_vm.rs` 0x12 臂＝值变化门∧串型门→前置 notify(replaced=1)→写→后置 notify(replaced=0)；`notify_string_array_write` 转发桥默认空；**通知后无续体泵**（消费注记Z-2 披露⑤——本窗 C14 落点）。0x11 臂＝纯写无 pair A 名查面（E-0242 U-VE-3 沿留）。
- 槽8 带写（C15）＝产品无承载面（全 src 无 0x279450/REQAPP/REQFLUSH/带模型）——新模块落契约。
- `TriggerKindSource`（boolexpr/mod.rs）＝类型级单点建模在档（C8）——C16 勘误落注记不改行为。
- 开工在途件复核：rustfmt 残留两件（stream_vm.rs/ai_natives/entry.rs）机械证 format-only 后已 checkout 还原；e0278.md（BLIGHT-EV2 已落 4d08cb45=R160）/e0231.md（TIMER-EV2）/e0335.md（归属不明）/flow_save.rs（SAVELD-W2）＝他窗在途零触碰。

## 证据契约与验收输入/预期（写码前定）

### C13 产品落点

| 项 | 落点 | 验收输入→预期 |
|---|---|---|
| op 预算命名钉 | `stream_vm.rs` 新 `CALL_SHELL_OP_LIMIT=300_000`（0x493e0；站 0x6f1bfb48 `push 0x493e0`＝G1.oplimit）；`run_nested_entry` 与 `runtime.rs run_core_entry` 改用之（值同 BOOT_OP_LIMIT，纯命名承载——域层叶与动作环单条进入字共面，引擎调码族同预算） | 常量==0x493e0；摘要 G1.oplimit 行在档 |
| 超时叶=0 | e2e：条件函数＝死循环（`loop endloop`）触发器 fire→eval_leaf→run_core_entry 300,000 派发耗尽→`EXIT_OP_LIMIT`(2)、`return_value=None`（出参零写）→leaf=0、eval 不通过；journal `ConditionRun` 行 `Ok(exit{code:2, return_value:None})` | 摘要 H1.oplimit 行（rc=2、出参零写）对合 |
| 布尔位型透传 | VM 级：`takes nothing returns integer` 函数 `return 7`→`VmExit{code:1, return_value:Some(7)}`＝帧槽 0 值原样单字、无布尔钳制（0x6f7f284c 字节钉＝G1.ret_arm；emu H1.bool_nonstd imm=7→*out=7） | exit.return_value==Some(7) |
| 出口站全集 | 产品退出码常量集 {1,2,3,4,6,7}＝引擎出口站全集恰 6、无 0 号站（G1.exits）；产品码 0 面＝结构化失败（有意偏差②，引擎调码路不可达——状态 0 无需建行为） | 常量断言＋摘要 G1.exits 行在档 |
| 状态臂 1/2/6/其余 | 域层/臂内叶映射注记：1/2/6 销子 VM 置空（产品＝逐调新建实例、drop 即销＝结构面差异登记——引擎缓存槽状态 0/3/4/7 留槽调用方 eval 尾销）；2 附 `"Script function timeout!"` 日志臂（FUN_6f18cb00(串, 码+1)）＝引擎诊断通道、产品承载＝ConditionRun 行 status=2（无引擎日志通道对位面——登记） | 注记＋H1.arm3/7/0 行对合（1/2/6 之外不销不日志） |
| 「返串槽」更名 | `settle_native`/`run_nested_entry` 文档注记＝临时子 VM 缓存槽（FUN_6f7e2f40 派生/0x6f7e3900 销 VM——E-0330 G9 对合）；产品内无「返串」旧读法残留（grep 已核） | 摘要 G1.vmcache 行在档 |
| a5=+tex 臂 | 文档登记：FUN_6f1bfac0 第 6 栈参＝可注入 CTriggerExecution('+tex'，0x6f27a1b0 tag getter) 上下文实例，boolexpr 调码路 FUN_6f1da9a0 恒传 0＝产品不建 | 摘要 G1.a5tex 行在档 |

### C14 产品落点

| 项 | 落点 | 验收输入→预期 |
|---|---|---|
| 通知点续体泵 | `notify_string_array_write` 桥调用返回后挂 `settle_native` 泵（与 0x15 臂同构——C14「续体泵挂通知调用返回后」）；无挂起请求时泵零代价直返 | e2e 直驱 VM：桥在 on_string_array_write 内登记嵌套请求→0x12 臂前置/后置通知返回后各泵——嵌套函数真跑（结局经 resume_nested 回填、全局副作用可见） |
| 未变化零通知 | 既有值变化门（old≠new∧串型）保持；同值重写零 notify | 桥记录 notify 序＝[pre(old,true), post(new,false)]，同值重写无第三行 |
| 0x11 写先于名查 | 注记：引擎 0x11 标量写先于 pair A 名查（G2.c11_order）；产品 0x11 无 pair A 面＝E-0242 U-VE-3 沿留登记不建 | 摘要 G2.c11_order 行在档 |
| 同步内联注记 | 0x12 臂注释＝引擎全序（changed 门→前置 RELEASE→元素写→未变化零通知→后置 RETAIN→新键名查→jmp 环头；臂尾 0x6f7f1f63 直跳派发环头＝无延迟队列/续体泵概念） | 摘要 G2.tail 行在档 |

### C15 产品落点

| 项 | 落点 | 验收输入→预期 |
|---|---|---|
| 带写契约模型 | `world_runtime/boolexpr/slot8_band.rs` 新模块：`slot8_write(out)`＝seq 基恒 0（FUN_6f0385c0 恒零体常量钉）→双站各 REQAPP+REQFLUSH(kind1)→EAX=2 恒定；`out=None`→零写仍返 2 | H2.slot8：EAX=2、带 2→6（Some）；out=0 臂 EAX=2 零写 |
| REQAPP 记录 | blob 0x2c 拷贝＋改写 {[+8]=0, [+0x1c]=arg4, [+0x20]=4448}；模板 [+0xc] 保留＝站 1=2/站 2=1；模板头两 dword [0]/[4] 未钉＝显式输入（登记不猜） | H2.station1：记录 0/2 字段逐项 |
| REQFLUSH 记录 | {tag=4448, +4=0, +8=1(kind), +0xc=seq, +0x10=kind, +0x14..0x20=0×4, +0x24=−1, +0x28=−1}；seq=0/1 | H2.station1/H2.slot8 行逐项 |
| 族带写臂 | 注记全表（0x6f043db0=kind1/0x6f044640=kind2/0x6f044440=kind3 薄包装；FUN_6f0f2810=0x2c 记录追加）；带读侧＝q vt 槽10（Z8 在档）、带条目→存档 wire 与 kind 类归属＝存档/上报域消费窗接口（登记不取） | 摘要 G3.family 行在档 |

### C16 产品落点

| 项 | 落点 | 验收输入→预期 |
|---|---|---|
| 无类型级缓存勘误注记 | `TriggerKindSource` 文档增 Z-3§4 段：q 解析核＝每解析新 q（根单例惰建＋自由链复用，emu 三跑 q2≠q1→推回复用 q1）；C8「按类型缓存则全实例共用 kind 对」条件不成立＝读法作废；产品类型级单点建模保留（登记非行为改判——引擎面＝kind 随 q 实例、q 表项值域运行期沿留①） | 摘要 H3.qcache 行在档；建模面零改（MODEL_ANCHOR 不变） |

### 勘误候选四则产品侧处置

1. 「返串槽」→临时子 VM 缓存槽：产品无旧读法残留，落正向注记（C13 行）。
2. §9 43 站收窄 16+38：证据侧收窄；产品面 boolexpr 求值站清单未建（无消费面）——只注记不改码。
3. Z-2§7 恒零收窄（FUN_6f0385c0 无条件恒零）：C15 模型以常量+注记承载（无条件恒零非「ctx 无句柄对」条件面）。
4. C8 类型缓存读法作废：TriggerKindSource 注记（C16 行）。

## 实现范围（文件面）

- `crates/war3/src/script_runtime/stream_vm.rs`：CALL_SHELL_OP_LIMIT 常量＋run_nested_entry/settle_native/0x27 臂/0x12 臂/0x11 臂注记＋notify_string_array_write 泵挂接。
- `crates/war3/src/script_runtime/tick_exec/runtime.rs`：run_core_entry 改用 CALL_SHELL_OP_LIMIT（一行）。
- `crates/war3/src/script_runtime/tick_exec/boolexpr_eval.rs`：eval_leaf C13 注记。
- `crates/war3/src/script_runtime/tick_exec/native/nested.rs`：outcome_row C13 注记。
- `crates/war3/src/world_runtime/boolexpr/slot8_band.rs`：新模块（C15 模型）＋mod.rs 挂载/导出。
- `crates/war3/src/world_runtime/boolexpr/mod.rs`：TriggerKindSource C16 注记＋档头 Z-3 消费行。
- `crates/war3/tests/battle_boolexpr_e0211.rs`＋`battle_boolexpr_e0211/shell.rs`（新）＋`battle_boolexpr_e0211/slot8.rs`（新）：C13/C14/C15/C16 验收。
- 在途窗文件面零交集复核（runtime.rs/boolexpr_eval.rs/nested.rs/stream_vm.rs/boolexpr 域均不在五在途窗清单内）。

## 验证计划（聚焦口径）

定向：`battle_boolexpr_e0211` 全套扩展＋同域回归（`trigger_events_e0211`、`native_coverage_audit_e0211` 只跑、`jass_tick_exec_e0211_e0231`）＋触及域（stream_vm 面＝`jass_stream_e0211`、journal/stopmap 面未动不跑）。`cargo check -p war3 --all-targets`＋rustfmt 触及件。全量未跑（多窗口令 2026-12-05）。

## 台账号位史

开工 HEAD=6e84be2a 末节 R160（BLIGHT-EV2 4d08cb45）初认 R161；班中 FXENV-FHDRV-W 两提交（0f2ce6e9＋自纠 31b9fc78）先落保号 R161（其 TRACKS 行自纠＝BLIGHT-EV2 概要「⓪ R160」前缀回补），本窗让号实取 **R162**（提交前重读 HEAD=31b9fc78 末节=161 核定；认领未落任何提交＝让号干净）。

## 验证结果

隔离树（`git archive 6e84be2a`＋本窗 9 文件、独立 target、testdata Junction；主目录验证披露：班中他窗新在途件 `blight_core.rs` 破 lib 编译挡主目录构建＝按 R142 先例走隔离树；rustfmt 终态复同步后复跑）：七套件全过 **EXIT=0**——

- `battle_boolexpr_e0211` **93/93**（80→+13：shell.rs 7＋slot8.rs 6）；
- `jass_stream_e0211` 19／`jass_tick_exec_e0211_e0231` 23／`jass_vm_exec_e0211` 7／`native_coverage_audit_e0211` 15／`trigger_events_e0211` 11／`variable_events_e0242` 4（同域六套件 79 测全绿）；
- `cargo check -p war3 --all-targets` EXIT=0（本窗九文件零新增告警）；
- `evidence_index_format` **5/5 EXIT=0**（提交后 HEAD=ca621b67 终态文档同步隔离树实跑——EVIDENCE 开发段 40 字≤45 机械锁）；
- rustfmt 九触及件全过、抽查幂等（新件逐字节复跑一致）；行尾原生保持（LF 五件：stream_vm/boolexpr mod/slot8_band/shell/slot8；CRLF 四件：runtime/boolexpr_eval/nested/根测试——全纯无混合）；
- LNK1104 一次（七套件并发链失败）＝`--no-run` 一轮收敛复跑绿；
- 首跑红四测自纠如实：①Z-3 摘要 sha 钉测试误用相对路径（workdir 不符）②station_blob 两模板异字节断言误写四字节（LE 高三字节同 0，实异恰 1 字节＝[+0xc] 低字节）③C14 raw session 未跑 `<init>`＝全局声明面以 VarCell 显式种子承载〔arr=STRING/pump_hits=INTEGER〕④超时 e2e 漏 run_fn("arm")＋tick 时刻沿 domain.rs 用 0.06。
- 全量未跑（多窗口令 2026-12-05）。

## 未决项

- 产品内 `on_string_array_write` 仍无实现方（E-0242 U-VE-3 沿留）——C14 泵为该线预置，接线时零改。
- 槽8 带读侧（q vt 槽10＝Z8 在档）、带条目→存档 wire 映射、kind 1/2/3 类归属＝存档/上报域消费窗接口（登记不取）。
- 模板头两 dword（[0x6f975400]/[0x6f9753f0] 头 8 字节）未钉＝`slot8_write` 显式输入。
- 族带写臂 kind2/3 薄包装的 REQFLUSH [+8] 字段面未钉（SLOT8 站路字面 1 在档）——登记。
- 增补Z-3 沿留维持：沿留①运行期配方／0x6f378310·0x6f75cf09 两未确认站／生成器槽0 间接调用站全集／q 表项值域。

## 班中在途件对账（零触碰零卷入）

- 他窗新在途（班中先后出现）：`blight_core.rs`（BLIGHT 消费窗半成品，破 lib 编译——本窗零触碰走隔离树）、`units.rs`/`state.rs`（tick_exec 域他窗在途）、`world_entry/**`（FHDRV-W 已落 R161）、`flow_save.rs`×2＋`cache_hashtable_natives.rs`（SAVELD-W2）、`e0231.md`（TIMER-EV2）、`e0335.md`（归属不明）；开工时 rustfmt 残留两件（stream_vm.rs/ai_natives/entry.rs）机械证 format-only 后 checkout 还原（本窗基线净化，与在途改动无关）。

## 提交与共享文档对账

- 主提交＝**ca621b67**（14 文件：9 代码/测试＋e0211.md 直列追加＋三共享文档 BLOBFILE 自 HEAD=31b9fc78 字节构造＋本记录）；提交后 `git diff HEAD~1 HEAD` 三共享文档逐行核他窗段落存在性全过＝EVIDENCE 仅 E-0211 行变更（R122 段保留＋本窗 token 追加、E-0313 行零牵连）／TRACKS 仅 TR-BATTLE 行变更（R162 头插、R161 FHDRV-W/R160 BLIGHT-EV2/R159 段全保留）／台账 +8 行零删除（R160/R161 节原样）；CR 总数守恒（EVIDENCE/TRACKS 各恰 1）；台账梯次 …R160/R161/R162 零重复。
- 收班补记＝本小提交（任务记录验证结果补 evidence_index_format 读数与提交号）。
