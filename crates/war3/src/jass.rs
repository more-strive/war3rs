//! JASS 脚本域注册体系静态契约（E-0211 P2 写码刀6）。
//!
//! 证据锚：docs/evidence/e0211.md 面1（native 注册表全表）+面2（Jass2
//! 编译器）+面3（VM 执行器带）+面4（触发器族）。全表已落（刀14）：
//! `NATIVE_TABLE` 1291 唯一名（权威=`evidence/summaries/e0211-natives.txt`
//! E1+E2+刀6 勘正；转录前与 Game.dll 机械扫描 2458 站逐行 site/fn/sig
//! 对合零失配）；本模块另落形态契约+锚常量+返回型码映射，测试侧全 .text
//! 机械扫描逐名逐值对合。

/// 分发表节点布局（TSHashTable GetOrAdd 插入；桶项 0xc）。
pub mod dispatch_node;

// ===== 面2/3/4：编译器/VM/触发器带 VA 契约（消费窗对照锚） =====

pub mod vm;

pub mod trigger;

/// Jass2 编译器面契约（E-0211 增补J1：错误指针表定谳）。
///
/// **只承载契约，不实现编译器**：编译器内环（FUN_6f7f9070 LR 归约主环×
/// FUN_6f7faff0 scanner DFA）的结构已定性，但 LR 表族与 DFA 四表内容 dump
/// 未取（e0211.md 沿留 J①②）——错误**码表**是 .data 逐行可直读面，本模块
/// 机械转录；「何种源码触发何码」属编译器行为，未取证不实现。
pub mod compiler;

// ===== 子模块（2026-11-14 规范一致性重构续班拆出；crate::jass::* 经 re-export 路径零变） =====

pub mod native_table;
/// 编译产物=指令字流契约+装载遍（E-0211 增补J3；执行归
/// `script_runtime::stream_vm`——jass 层只承载产物格式契约）。
pub mod stream;
pub mod targets;

pub use native_table::*;
pub use stream::*;
pub use targets::*;
