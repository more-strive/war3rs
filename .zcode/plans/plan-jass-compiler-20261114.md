# 台账：JASS 编译器刀（E-0211 增补K）2026-11-14

## 目标
把 script_runtime 从「已有指令流解释器」推进到最小真实地图脚本编译链：scanner DFA/LR 归约环/错误表/编译产物布局查清（不预设 AST/字节码/指令流），子集函数（native 声明/字面量/局部变量/简单 native 调用/return）源码→指令流→StreamVm 执行，界外语法结构化 CompileUnsupported，真实 war3map.j 语料回归，config/main 真实执行推进（不把函数名扫描当执行）。

## 证据
- E-0211（面1/2+J1+J3 全档）；本刀新增增补K：J①② 表 dump（零桥 probe_e0211k_tables.py 双跑同哈希 28fae6e1）+5 job 54 调用零 isError（a 构造器批/b 符号定位/c 发射体批/d 文件族/e 双目 callers 空负结果）。
- 自足摘要 evidence/summaries/e0211k-compilerchain.txt（§1 J② 37 关键字全表+DFA 定谳/§2 J① dump/§3 节点族 42 构造器映射/§4 发射序全录/§5 解释器臂补读/§6 语料/§7 K①..K⑨/§8 消费落码）。
- 目标哈希开工复核 e04d1716…（Game.dll 1.27.0.52240）。

## 资源/REA 依赖
共享热桥 driver 18400（零冷启动/零切目标/零 --stop）；冻结 worktree D:/temp/jc_frozen @HEAD ffb692a5+本刀文件单变量（主树他窗 fdf/cframe 在途破编译——不代修不卷入）。

## 实现范围
- `script_runtime/compiler.rs`（新，~1440 行，tests #[path] 双编译——文件白名单不含 script_runtime.rs/lib.rs）：词法=引擎 token 码全表+字面量族+转义集；发射=寄存器游标位图/调用表达式恒槽 0/`<init>` 先行/函数尾对；子集文法；界外=CompileUnsupported{行,构造,VA 锚,详}+界外函数整函数回滚（doom 旗）。
- `stream_vm.rs`：扩臂 0x05/06/07/0b/0e/11/13/14/15+串字面量 symref 直载（旧 Unsupported 勘正）+VmSession（全局表跨函数+NativeBridge）+三生命周期参数。
- `boot.rs`：CompiledProgram.symbol_names+compile_product_with_names+run_named_in（会话形；旧 run_named 保留委托）。
- 测试：jass_compiler_e0211 9 测；jass_stream_e0211 两断言按新证据态更新（0x11→UnresolvedSymbol；串→symref 直载）。

## 验证（实际输出）
jass_compiler_e0211 **9/9**（交付边界=真实函数 GetRandomDirectionDeg〔blizzard.j〕源→流→执行→返回 real 值；QueuedTriggerCountBJ 全局读返回 0；CustomDefeatLoadBJ 双 native 调用源序；config 编译+`<init>` 571 全局→真 native 过桥→0x16 结构化停）。回归：jass_stream 14/14+jass_runtime 14/14+jass_e0211 7/7+game_session 8/8+evidence_index_format 5/5。本刀文件零警告；rustfmt 五叶 clean。语料编译面=Booty Bay 三文件 102 函数/1679 界外记录/791 native/71 type。

## 未决项（K①..K⑨ 全录见摘要 §7）
LR 行内容稠密编码全解（K①）；算术/比较/逻辑类 vt+8 桩（K②——编译器对二元表达式结构化拒绝）；寄存器游标重置点（K③）；if/loop/exitwhen 逐段转录（K④）；形参记录发射体算术（K⑤）；NodeNull 语境型（K⑥）；调用点编译期 arity/型检查站（K⑦）；让出旗标（K⑧）；0x16 帧栈（K⑨=J3-⑥）。J3-① 补强：symref=id 索引+main 串指针混用（产品=首现序 id+侧表）。

## 备注
编译器语义边界显式声明：引擎编译失败=全单元产物 0；产品=子集内函数照常发射+界外逐条记录（回滚界外函数）——非引擎失败语义复刻。native 调用=宿主桥承载（本机禁跑引擎，FUN_6f7ef590 编组不产品化）。寄存器游标按函数边界重置（重置点未取证 K③）。
