# JASS 运行时窗·刀1：控制流（if/loop/exitwhen/and/or）发射收口（2026-11-14）

## 目标（用户任务书优先序 1/2）

在 JASS 子集编译器+stream VM+native 表基础上闭合 war3map.j 控制流：①if/else 条件跳转；②loop/exitwhen。每个 opcode 有 REA 证据；界外函数整体回滚规则保留；先查库命中即消费。

## 证据 ID 与查库结论

- **E-0211 增补K④（raw 已在库，零新 REA job）**：发射体伪码 `evidence/raw/out-20261114073723-e0211k-c-codegen-xrj6.json` items 12/14/9/1/17（if=FUN_6f7e9920、loop=FUN_6f7e9a50、exitwhen=FUN_6f7e9650、and/or=FUN_6f7e91d0/9bf0）；构造器 `out-20261114072444-e0211k-a-ctors-rs92.json` items 12/27/28/2/3（NodeIf 三参 +0x20cond/+0x24then/+0x28else、NodeLoop/NodeExitWhen 单子、NodeAnd/Or +0x20左/+0x24右型 8）；装载遍 `out-20261114050401-e0211j-a-execchain-lccn.json` result[4]（0x03 臂记录扫描贯穿函数体至尾 0x04——体内 0x28 标记全量入跳转表，load_stream 既有 `_ => {}` 臂即此语义，零改动）。
- **勘正**：K 摘要行 83「loop=9bf0/91d0/9a50」标签错位——91d0=NodeAnd、9bf0=NodeOr（短路跳转形）、9a50=NodeLoop。FN_LOOP 常量 0x6f7e9bf0→0x6f7e9a50。
- 解释器臂侧 0x02/0x29/0x2a/0x2b/0x28 全部 J3 班已落码（VM 零改动）。

## 实现范围

`crates/war3/src/script_runtime/compiler.rs`：模块 doc 控制流节+五个新锚（FN_EXITWHEN/FN_AND/FN_OR/FN_LOOP_PUSH+FN_LOOP 勘正）；表达式三级优先 or<and<一元+`emit_shortcircuit`（FUN_6f7e91d0/9bf0 序：s1→0x2a|0x29→释→右→s2→0x2b→标→字面量 0|1 型 8→标）；`parse_stmts` 参数化停集+`parse_if`（elseif=else 位嵌套；无 else 支=两相邻标=引擎守卫恒发形）+loop（顶标/回跳/出口标+环栈 push/pop）+exitwhen（`0x29,a,stack[depth-1]`；环外=CompileError::Parse——引擎栈底读 UB 未取证）；槽计数器=单元级单调（编译 ctx 单穿）；括号分组递归下放（42 构造器无括号节点=文法层 `(e)`≡`e`）；语料坑二则：skip_statement 值关键字例外（`set a[i] = true` 悬垂）、consume_to_close_paren 助手。
`crates/war3/tests/jass_compiler_e0211.rs`：9→17 测（发射序逐字/分支执行/loop 执行回环值/死环预算→码 2/and·or 短路语义〔Mark 永不被调〕/优先级/两结构化 Parse 拒负例）。

## 资源/REA 依赖

零新 REA job（纯消费）。语料=testdata Booty Bay（冻结树 Junction）。

## 未决项

- FUN_6f7eb300 体未读（环出口槽压栈原语——三方算术互证=loop 压调用+尾弹深+exitwhen 读 stack[depth-1]；产品=编译器内环栈，体级归后续取证窗）。
- K② 算术/比较二元表达式（NodeAdd 族 vt+8 桩 eb240/eb280 callers 空）——用户优先序外最大空洞。
- 形参（K⑤ FUN_6f7e9300 CONCAT 伪影）→优先序 3；0x16 JASS 调用帧栈（J3-⑥ FUN_6f7f1810 体未取）→优先序 4——**两件的证据均未闭合，写码面维持 CompileUnsupported/UnsupportedOp**，需取证窗投 job 后再开刀。
- trigger 创建/注册/派发（优先序 5；E-0211 面A/触发器族 RTTI 在库未消费）。

## 验证结果（冻结 worktree 7cf73266+本刀文件单变量；主树他窗 netcmd/chain 在途破 lib 不代修不触碰）

- jass_compiler_e0211 **17/17**；回归 jass_stream_e0211 14/14+jass_runtime_e0211 14/14+jass_e0211 7/7+game_session_e0212 8/8+evidence_index_format 5/5（编辑后 EVIDENCE 复跑）。
- `cargo check -p war3 --all-targets` 零错；本刀文件零警告；rustfmt clean。
- `./war3rs.ps1 test`（PowerShell）止于 baseline_corpus_audit 在档红（E-0130 语料漂移白名单，HEAD 台账同形）；`cargo test --workspace --no-fail-fast`=**1516 过/6 挂**，红集=baseline_corpus_audit 1+render_e0135 3+game_host_chain 2（WARP 环境面），全部在档白名单零新增。
- Booty Bay 语料解锁：编译函数 **102→121**（main 仍 K② 算术界外）；`corpus_config` 仍真 native 过桥至 0x16 结构化停。

## 登记

docs/evidence/e0211.md 消费注记五+docs/EVIDENCE.md E-0211 行增补 token（K④闭）+docs/TRACKS.md TR-BATTLE 已落码段；本档。

## 刀2（同窗续刀）：帧栈与 0x16 JASS 调用（优先序 3/4）

取证（2 job 12 调用，共享热桥 driver 18420）：FUN_6f7f1810（0x16 调用体）/2fb0（返回地址弹）/3100（实参栈压原语）/3020（返回地址槽压）/ec780/ec4b0（帧拆表）+FUN_6f7e9300 汇编+NodeParam vtable 0x6fa63ca4 直读。raw/jobs/摘要=`evidence/{raw,jobs}/out-*-e0211l-*`+`summaries/e0211l-frame.txt`。

- **0x16**：返回地址槽 {型:1,值:pc 字下标} 压调用方实参栈→新帧{栈空,+4=调用方}→pc=FuncAddr 进入字；**0x27**：边界帧→返 1（out=槽 0）；否则弹帧→自调用方栈弹返回地址→恢复 pc（=0x16 下一指令=调用方 0x0b 自清）。实参不搬移；槽 0=共享返回寄存器。
- **0x08 形参**：值=调用方帧栈 [depth−b]，{a=型,b=N−k+2,imm=symref}；发射体=FUN_6f7e9cc0（**K⑤ 勘正**：K 摘要「FN_DECL_ARRAY=9cc0/NodeParam=9300」两标签均错——vtable 直证；9300=14 vtable 槽共享体 owner 沿留）。K⑨/J3-⑥ 闭。
- 落码：stream_vm.rs Frame/帧栈/0x16/0x27/0x08/实参栈帧位化+UnknownFunction；compiler.rs 形参解析+0x08 发射+数组锚勘正+skip_statement and/or/not 例外（blizzard.j:987 实测）。tests 17→22。
- 验证（冻结树 7cf73266 单变量）：jass_compiler_e0211 22/22+域回归（stream 14/runtime 14/jass 7/session 8/index 5）+check --all-targets 零错零警告+fmt clean；全量 no-fail-fast **1521 过/6 挂全在档白名单**（E-0130 漂移 1+WARP 5）零新增。**Booty Bay 编译函数 102→121→386**；config 真实执行 0x16 链（InitCustomPlayerSlots 进入执行）至 SetPlayerSlotAvailable（BJ 体内数组写=子集外回滚）→UnknownFunction 结构化停=诚实边界。
- 沿留：L①..L⑦（见 e0211l-frame.txt §6）。下一刀：trigger 面（优先序 5）/K② 算术比较（386 外主要阻塞）。

## 刀3（同窗续刀）：触发器对象域与派发（优先序 5）

取证（1 job 13 调用）：CreateTrigger/Condition/And/Or/Not/TriggerAddCondition/TriggerAddAction/TriggerEvaluate/TriggerExecute/DestroyTrigger 未取体+FUN_6f279d30/6f2798b0/6f1d1410；面2 既有 raw 复用（聚合器/动作环/装配）。摘要=evidence/summaries/e0211m-trigger.txt。

- 闭：创建/注册链（生成器槽 7+句柄注册 FUN_6f2651d0；boolexpr 树 Not@+0x24）；TriggerExecute 派发（动作环=逐动作同步执行）；0x0f 函数引用（发射体+解释器臂双侧）。
- 未闭（结构化拒）：TriggerEvaluate（FUN_6f278bb0/6f039860 体未取）；DestroyTrigger/ClearActions；事件注册族（=游戏 tick 事件源面）。
- 落码：compiler 0x0f 发射（FN_CODEREF）+stream_vm 0x0f 臂+重入排空协议（take_reentrant_calls+压边界帧+独立计数）+trigger_host.rs TriggerHost 模型+script_runtime.rs 挂 mod+tests/jass_trigger_e0211 5 测。
- 验证（冻结树 7cf73266 单变量）：jass_trigger 5/5+jass_compiler 22/22+域回归全绿+check 零错（本刀文件零警告）+fmt clean；全量 no-fail-fast **1526 过/6 挂=在档白名单**零新增。
- 交付边界：`set t=CreateTrigger() / call TriggerAddAction(t, function F) / call TriggerExecute(t)` 全链真实执行（F 经重入排空跑完，全局副作用可观测；动作序=添加序）。事件派发（RegisterTimerEvent 等）显式沿留。

## 刀4（同窗续刀）：二元表达式与 real/串算术（K② 收口——循环令扫描）

取证（2 job+3 单发 16 调用）：vtable 区 0x6fa63d20 640B 直读（14 二元类 vt+8=FUN_6f7e9300）+getter 区 0x6f7eb0e0 240B（恒返 op 表）+FUN_6f7fb5c0（fourCC 词法）+FUN_6f053ff0 汇编+倒数表 0x6f952fc0 1025 项+real/串助手 10 体。摘要=evidence/summaries/e0211n-binops.txt。

- **K② 勘正**：eb240/eb280 callers 空非困局——二元发射体=共享 FUN_6f7e9300（vtable 直证）；**FUN_6f7e96b0=NodeFile**。
- real 除=FUN_6f052af0 b×近似倒数（表法逐指令转录——非 IEEE 除按位保留）；real 相等=容差 0.001f；串相等=intern id 同构；串拼接=串堆沿留。
- 落码：编译器优先级链+emit_binary+fourCC 词法；VM real 四则+RECIP_TABLE。tests 22→27+jass_stream 两断言新证据态。
- 验证（冻结树 7cf73266 单变量）：jass_compiler 27/27+trigger 5/5+stream 14/14+域回归全绿+check 零错+fmt clean；全量 no-fail-fast **1530 过/6 挂=在档白名单**零新增。
- **语料里程碑：Booty Bay 编译函数 102→121→386→618；main 与 config 均编译**；界外 1679→748（余=数组族主体——下一刀候选：数组族 0x06/0x10/0x12）。

## 刀5（同窗续刀）：数组族——编译器子集终结（循环令扫描）

取证（1 单发 2 调用+既有 raw 复用）：FUN_6f7ed050/6f7ec6e0 体；NodeSet/NodeVar 数组支与解释器 case 5/6/7、0x10、0x12 原文在库复核。摘要=evidence/summaries/e0211o-arrays.txt。

- 机制：数组性=运行期惰性存储；**J3 摘要 0x12 臂 a/b 倒置勘误**（a=索引 b=值）；越界/null 读→0。
- 落码：编译器数组声明/读/写三路径（三界外 note 退役）；VM VarCell.array+0x10/0x12 臂。tests 27→30。
- 验证（冻结树 7cf73266 单变量）：jass_compiler 30/30+域回归全绿+check 零错+fmt clean；全量 no-fail-fast **1527 过/7 挂=在档白名单**（E-0130 1+WARP 5+world_entities flake 1）零新增。
- **语料终态：Booty Bay 全量编译（界外仅剩 native 声明面 token）；config 全函数真实执行至完成（码 1、746 派发）**。窗口五刀合计：编译函数 102→全量，config 从首个 0x16 结构化停→全链完成。
