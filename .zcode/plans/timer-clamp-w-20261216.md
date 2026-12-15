# 任务记录：TIMER-CLAMP-W 触发器计时器两级钳消费裁决与落码窗（battle 台账 R397）

- **日期/窗型**：2026-12-16；battle 线（对局线计时域，E-0231 承载）写码窗；模型 GLM-5.3-Flash；调度基点 HEAD=2ba66a1b。
- **目标**：消费 E-0264 增补十一 B 登记的写码候选——裁定触发器计时器通道（TriggerRegisterTimerEvent→FUN_6f25cce0）是否走到 CAgentTimer::Start slot2 归一段；闭合则落码两级钳，不闭合则零行为注记。

## 证据 ID 与依赖

- 在库引用（查库先行命中即引）：E-0264 增补十/十一（B 段消费候选·14 向量）；E-0231（WS1 订阅原语全表/结构性定谳/CAgentTimerExtended 类名与装填站/订阅句柄底座 FUN_6f037ca0/队列布局）；E-0269（0x6f25cce0 误锚勘正→真入口 0x6f1f9d60/0x6f1fa060·soft_f32_to_i32 转录「域外不入契约」自注）；E-0211（M⑤ CTriggerWar3 字段表·注册族五步）；E-0211p/e0211s raw（注册族 21 体·FUN_6f0437e0 伪码）；E-0245 §33（AGILE 借出链第四互证）；E-0330 G2（120 秒分层分块）；E-0330 增补三（soft_fmod 商偏差）；TIMER-EV2/EV4（Extended 体既有模型·EM3c 负超时向量）。
- 零桥直读（本窗新证，脚本基 evidence/parsers/zero_disasm_func.py＋内联 capstone）：FUN_6f1f9d60 全体 47 条／FUN_6f1dd0c0 全体 69 条／FUN_6f25cce0 站前 9 条／FUN_6f1012b0 30 条／FUN_6f0219f0 43 条／FUN_6f1deab0（CreateTimer 对照）76 条／FUN_6f2774d0（CTriggerExecution ctor）前 55 条／FUN_6f2014c0（plain +0x34 ctor）前 35 条／FUN_6f25b6b0（CTimerEventReg 工厂）41 条／0x6f0430d0 Extended StartCore 全体 389B 站级转录；vt 直读＝0x6f95254c slot2=0x6f042fc0／0x6f952aa0 slot2=0x6f0430d0／0x6f97414c 16 槽；imm 扫描＝0x6f952aa0 全像 11 站／plain C7 形 +0x34 恰 1 站 0x6f20154a；RTTI 名读＝TD 0x6fb873bc=CTimerEventReg／COL 0x6fa7cecc→TD 0x6fb87e0c=InstanceGenerator<CTimerEventReg>。
- 基准哈希核验＝certutil：War3.exe 487622df…5e0f2／Game.dll E04D1716…0C3A 双符。

## 裁定（对应任务书三步）

1. **通道入口闭合**：TriggerRegisterTimerEvent→FUN_6f1dd0c0（AGILE 借出链·E-0245 §33 同链）借出 CTimerEventReg 实例→FUN_6f25cce0（`add ecx,0x34`·零桥字节）→FUN_6f0437e0（容器 vt 槽2·e0211s 在库伪码）→容器＝CTimerEventReg+0x34 内嵌 **CAgentTimerExtended**→slot2＝**0x6f0430d0 Extended StartCore**。候选前提修正：经 FUN_6f0437e0（非 FUN_6f043700）且落点非 plain Start 体。
2. **闭合且适用——落码**（行为改动限 timer_start_e0231 一处）：模数上限钳**不适用**（0x6f0430d0 零 [Q+0x48]/[0x6fb59398] 站）不落码；非层臂 eps 下限钳落码（TIMER_DUR_EPS_FLOOR_1E4=1e-4f；NaN 分叉＝共享体先经 int 转换，与 plain 体 V11 透传形态分叉）；两通道同体收敛（去 extended_channel 计算分支；period=node+8=dur 槽）。
3. （不适用——通道闭合，按第 2 步落码。）

## 实现范围

- crates/war3/src/tick_consumers/mod.rs：timer_start_e0231 重写（同体收敛＋非层臂 eps 钳＋dur 槽映射＋文档注）。
- crates/war3/src/tick_consumers/anchors.rs：新常量 TIMER_DUR_EPS_FLOOR_1E4。
- crates/war3/src/script_runtime/tick_exec/native/timers.rs、access.rs：两 caller 注记对齐（零行为）。
- crates/war3/tests/timer_clamp_e0264.rs：新套件 3 测（eps 四向量＋模数钳缺席钉＋两通道同读数对合＋fmod 回绕）。
- crates/war3/tests/jass_tick_exec_e0211_e0231.rs：触发器通道钉更新（250s 层臂 220）＋非层臂 fmod 回绕钉；crates/war3/tests/tick_runtime_e0231.rs：文档注。

## 验证结果（只认实际输出；定向口径，全量未跑〔多窗口令〕）

- `cargo test --workspace --test timer_clamp_e0264 --test jass_tick_exec_e0211_e0231 --test trigger_journal_e0211_e0231 --test tick_runtime_e0231`：`3 passed`／`40 passed`／`5 passed`／`33 passed`，EXIT=0（日志 .local/timer-clamp-w/test4.log）。
- `cargo check -p war3 --lib`：Finished，零 warning。
- rustfmt --edition 2021 七件跑后 `--check` 全 CLEAN。
- 自检红三轮 3 笔全自身钉值缺陷（V10「1e-3 不变」／V11「NaN 透传」误迁移 plain 体向量；face0 旧钉）逐笔按体语义修正；V10 修正反证共享体 fmod 回绕真实在体（soft_fmod(1e-3,120)=0x3A83126E 低 1ulp）。

## 未决项（沿留移交 R398 起）

1. CTimerEventReg 13 槽语义＋子构造 0x6f254e10 体；CTimerExpireEventReg 配对工厂归属（+0x34 Extended 站宿主 FUN_6f255400/FUN_6f2012e0 类名未读）。
2. 借出链 tag→记录→[记录+0x54] 生成器映射与 InstanceGenerator<CTimerEventReg> slot7（0x6f021bb0）体（实例身份终证＝运行期他机）。
3. 引擎 int(NaN) 域外位形（soft_f32_to_i32 转录自注不入契约；运行期他机）。
4. EventReg 工厂族带全谱（InstanceGenerator<CRegionEventReg> 名串邻位观察）。
5. e0231 三勘误候选裁定（归其窗）：WS1 装填站 2 漏站／TIMER-EV2 ⑥ 两句／e0211p「源对象 vt 槽2」错记（后者归 e0211）。

## 账目

- docs/evidence/e0264.md（增补十二·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）
- docs/evidence/e0231.md（注记·同口径）
- .zcode/plans/battle-parity-ledger.md（R397 节·同口径）
- docs/tracks/tr-battle.md（前沿行 R397 插入·同口径）
- crates/war3 五件＋crates/war3/tests/timer_clamp_e0264.rs（新件）＋本记录（LF 新件）
- 工作件留 .local/timer-clamp-w/ 不入仓；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；他窗在途件零触碰零卷入。
