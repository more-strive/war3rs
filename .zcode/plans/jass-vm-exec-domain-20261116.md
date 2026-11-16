# JASS 独立执行域刀（2026-11-16 夜）：vm_exec 落码

任务令（编排窗）：实现 JASS 执行器的独立执行域，不接入主世界帧。允许新建
`crates/war3/src/script_runtime/vm_exec.rs` + `crates/war3/tests/jass_vm_exec_e0211.rs`
+任务记录；禁改 world_entry/tick_runtime/tick_consumers/jass/lib 及任何已有
窗口文件。

## 目标

已编译 JASS 指令流的确定性执行收拢为**事务性独立域**（栈/局部/全局/句柄/
串最小闭合面+已登记 native 分派+Unsupported 结构化拒），零 GameTick/定时器/
触发器接线，窄接口供后续集成窗口消费。

## 证据 ID（全部既有在库，零新 REA job）

- **E-0211**：J3（指令流产物+解释器 FUN_6f7f1a20 臂级+返回码域）；K/L
  （变量域/帧栈 0x16/0x27/0x08）；M（0x0f 函数引用）；N（real 软浮点+近似
  倒数表 0x6f952fc0×1025+real 相等容差 0.001f）；O（数组族 0x10/0x12）；
  R（串堆 intern+拼接 0x20 字面量域优先）；T（Convert* 恒等族块
  0x6f1db6d0..0x6f1db9f0 共 44 体）；U（CreateGroup）；V（config/main 体面
  十一名：宿主单例 DAT_6fbe4238/Player 幂等句柄/GetCameraMargin×128.0/
  SetMapMusic CMOVNZ 等）。
- **E-0231**：事实G/J/K（tick_exec/TimerEvent/触发器分发站/动作环形状=
  **不接线面的管辖声明依据**——「无独立 JASS tick 执行站」定谳在本域的
  承载形态=不设泵，timer/trigger 族 native 结构化拒）。

## 架构决策

1. **零 crate 依赖自包含**（lib.rs/script_runtime.rs 禁改 ⇒ 模块树不可挂）：
   沿 `compiler.rs`/`objdata.rs` 的 `#[path]` 双编译先例；测试直挂源文件。
   opcode/槽型/退出码/VA 锚常量自持同值；模块树注册（`pub mod vm_exec;`）
   归后续集成窗。
2. **解释器=stream_vm 同源转录**（同证据基逐臂对齐；唯一有意不转录臂=0x17
   ——stream_vm 同拒）。**对拍锁防双转录漂移**：`parity_with_lib_stream_vm`
   以同程序（loop/整实算术/串拼接/real 表除 7.0/3.0）双侧运行，逐字段比对
   退出码/返回值/**派发条数**/全局单元（acc/label 值+初始化位+数组）+串堆
   内容；RECIP 表 1025 项与 stream_vm 逐数值核对（python 比对=NUMERICALLY
   IDENTICAL）+real 除位型经对拍语义锁。
3. **事务性（产品契约，引擎无回滚——独立域隔离保证，档注偏差）**：
   `run_function` 单函数一事务；仅 `EXIT_COMPLETED`(1) 提交；`VmError`/码 6
   （未初始化读）/码 7（除零）/码 2（op 预算）整体回滚域快照（全局表/串堆/
   native 记录面/句柄序）。FuncNotFound（码 5 语义）域状态零变化。
4. **native 注册面**（argc/ret=NATIVE_TABLE sig 机械提取；va=表 fn_va）：
   实现=GetHandleId 恒等+Convert* 44 名（VA 序名单机械提取自表 fn_va 块界）
   +CreateGroup+Player+config/main 体面十一名（MapHostState/PresentationState/
   CameraMarginsPrefs 记录面，tick_exec 增补V 同源转录）；具名结构化拒=
   timer/trigger 世界帧族（真锚）+CreateUnit/IssueImmediateOrder 单位红线；
   通用回落 anchor=0（fn 位在 crate::jass 全表，零依赖不携带——档注）。

## 实现范围/红线

- 已实现：指令确定性执行（stream_vm 全闭包臂：字面量/拷贝/算术含 real 表除/
  比较/布尔/取负非/变量双域读写/数组/形参栈距/帧栈调用返回/跳转表/串拼接
  intern）；native 分派；结构化拒；域指纹（state_fingerprint 逐字节确定性）。
- 不实现（红线沿守）：战斗/寻路/AI/单位移动/技能公式——结构化拒；触发器/
  定时器族=世界帧域管辖；重入排空面（TriggerExecute 动作环）不在此分派
  （无触发器域）；`<init>`/config/main 链式编排（run_init 旗标）归集成窗
  （lib boot 契约已在）。

## 未决项

- 模块树注册（script_runtime.rs `pub mod vm_exec;`）=后续集成窗（本窗白名单
  禁改）；注册时 pub 面已按窄接口收拢。
- Convert* 名单为快照提取（表静态）；若 NATIVE_TABLE 增补V 续刀扩体面
  （如 SetPlayerStartLocation——邻窗 2026-11-16 夜在途刀），本域注册面按同
  证据源跟进归后续消费窗。
- 0x17 臂语义未取证（stream_vm 同拒沿留）。

## 验证结果（实际输出，非 IDE 口径）

- `cargo test -p war3 --test jass_vm_exec_e0211`：**7/7 通过**
  （constants_locals_globals / jass_call_frame_chain / proven_natives_dispatch /
  unsupported_native_structured_rejection / deterministic_double_run（指纹逐
  字节一致断言）/ error_atomicity_rollback（码 6 整体回滚）/ 
  parity_with_lib_stream_vm）。
- `rustfmt --check crates/war3/src/script_runtime/vm_exec.rs
  crates/war3/tests/jass_vm_exec_e0211.rs`：通过（FMT-OK）。
- clippy 自查：仅 RECIP 表 hex 分组警告 46 条=lib stream_vm 同表既有同数
  （同源转录零新增 lint 类）。
- 过程红一次（constants_locals_globals）：测试期望错非实现错——`<init>`
  returns nothing 形 0x27 边界返回=槽 0 残留值（引擎 *out=槽 0 同形，对拍锁
  已钉），期望改不断言具体值后绿。
- 邻窗在途干扰实录：21:34 tick_exec.rs 他窗活笔（增补V 续刀 SetPlayer
  StartLocation 面）致 lib 半成品红两分钟，波及本测试目标（链接 lib）；其
  收口后复跑 7/7 绿——归属他窗，本窗零代修。
