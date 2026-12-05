//! 证据锚（VA＝Game.dll 1.27a；地址/字节门＝证据锚，产物从不含）。来源：
//! `evidence/summaries/e0211-boolexpr-static.txt` §1/§3/§5/§6/§7/§8b/§11；
//! `GroupEnumUnitsInRangeOfLoc` 原生体一行出自 E-0253（见该常量注）。

/// CBooleanExpr::eval（vt+0x78 槽 30）：`mov eax,1; ret`。
pub const FN_EVAL_BASE_EXPR: u32 = 0x6f1e_0460;
/// CBooleanBinaryOp::eval：`mov eax,1; ret`。
pub const FN_EVAL_BASE_BINOP: u32 = 0x6f1e_0450;
/// CBooleanAnd::eval。
pub const FN_EVAL_AND: u32 = 0x6f1e_0420;
/// CBooleanOr::eval。
pub const FN_EVAL_OR: u32 = 0x6f1e_0490;
/// CBooleanNot::eval。
pub const FN_EVAL_NOT: u32 = 0x6f1e_0470;
/// CFilterFunc::eval（门序五路→调码体）。
pub const FN_FILTER_EVAL: u32 = 0x6f1e_04c0;
/// 调码体 FUN_6f1da9a0(code 持有者, a1..a5) ret 0x14。
pub const FN_CALL_CODE: u32 = 0x6f1d_a9a0;
/// 调 VM 体 FUN_6f1bfac0（入口无条件清出参；EAX＝状态码）。
pub const FN_VM_CALL: u32 = 0x6f1b_fac0;
/// 建链体 FUN_6f278820（TriggerAddCondition 尾调：恒建 tcnd 包装、头插入表；§E4b）。
pub const FN_ADD_CONDITION_CHAIN: u32 = 0x6f27_8820;
/// 原生体 `TriggerAddCondition`（§5：c 经 FUN_6f1cec10 解析→建链体→返回包装句柄）。
pub const FN_NATIVE_TRIGGER_ADD_CONDITION: u32 = 0x6f1f_9050;
/// 原生体 `TriggerEvaluate`（§5：null→EAX=0；否则尾跳 [`FN_TRIGGER_EVALUATE`]）。
pub const FN_NATIVE_TRIGGER_EVALUATE: u32 = 0x6f1f_90e0;
/// 原生体 `TriggerExecute`（§5：`FUN_6f279d30(0)`＝[`FN_TRIGGER_EXECUTE`]）。
pub const FN_NATIVE_TRIGGER_EXECUTE: u32 = 0x6f1f_9100;
/// 折算环 FUN_6f278bb0。
pub const FN_EVAL_LOOP: u32 = 0x6f27_8bb0;
/// 聚合器 FUN_6f279170。
pub const FN_EVAL_AGGREGATOR: u32 = 0x6f27_9170;
/// 聚合器七槽跳表。
pub const FN_AGG_JUMP_TABLE: u32 = 0x6f27_9210;
/// TriggerEvaluate 方法体 FUN_6f2798b0（S7.evaluate：压槽 2→聚合器→弹槽 2）。
pub const FN_TRIGGER_EVALUATE: u32 = 0x6f27_98b0;
/// TriggerExecute 方法体 FUN_6f279d30(flag)（S7.execute）。
pub const FN_TRIGGER_EXECUTE: u32 = 0x6f27_9d30;
/// 点火体 FUN_6f27c020（事件路径）。
pub const FN_FIRE: u32 = 0x6f27_c020;
/// IntMini 读值体 FUN_6f039860（解析句柄→`[对象+0x78]`）。
pub const FN_INTMINI_READ: u32 = 0x6f03_9860;
/// CTriggerWar3 槽 9 FUN_6f278b10（两枚 kind 单元取 ctx 表项 0／1）。
pub const FN_TRIGGER_SLOT9_ATTACH: u32 = 0x6f27_8b10;
/// 组枚举逐单位回调 FUN_6f2162f0。
pub const FN_GROUP_CALLBACK: u32 = 0x6f21_62f0;
/// 组枚举参数落位 FUN_6f222c60。
pub const FN_GROUP_ENUM_SETUP: u32 = 0x6f22_2c60;
/// ForceEnumPlayers 枚举重建核 FUN_6f211290。
pub const FN_FORCE_ENUM_BODY: u32 = 0x6f21_1290;
/// 原生体 GroupEnumUnitsInRange。
pub const FN_NATIVE_GROUP_ENUM_IN_RANGE: u32 = 0x6f1e_6960;
/// 原生体 GroupEnumUnitsOfPlayer。
pub const FN_NATIVE_GROUP_ENUM_OF_PLAYER: u32 = 0x6f1e_6b10;
/// 原生体 GroupEnumUnitsInRangeOfLoc（**非增补Z 静态摘要行**——出处 E-0253 §3/§7：
/// loc 解包→尾调 InRange 体；`evidence/summaries/e0211-natives.txt` 注册行）。
pub const FN_NATIVE_GROUP_ENUM_IN_RANGE_OF_LOC: u32 = 0x6f1e_69d0;
/// 原生体 ForceEnumPlayers。
pub const FN_NATIVE_FORCE_ENUM_PLAYERS: u32 = 0x6f1e_0d90;
