//! 单位操作命令域静态契约（E-0210 P2 写码刀4；刀18 补发送侧六带逐体归型；
//! 输入与命令域窗口·队列刀补 `chain` 记录链/出站缓冲队列侧模型）。
//!
//! 证据锚：docs/evidence/e0210.md 四事实+刀18 节（命令码全表/泵 case 全表/wire
//! 载荷/发送侧/SEND_PATHS 归型表），权威映射=`evidence/summaries/e0210-commands.txt`
//! 表1-4+`evidence/summaries/e0210d18-sendband.txt`；队列侧=`chain`（E-0219
//! 事实①+定谳①② × E-0231 事实D）。
//! 「玩家操作→命令码→网络序→对局消费」静态链；运行期 turn 泵行为
//! （param_2 三模式实参来源）沿留未决②。

// ===== 子模块（2026-11-14 规范一致性重构拆出；crate::netcmd::* 经 re-export 路径零变） =====

pub mod chain;
pub mod pump;
pub mod pump_statics;
pub mod sendpaths;
pub mod stream;
pub mod tables;
pub mod wire;

pub use chain::*;
pub use pump::*;
pub use pump_statics::*;
pub use sendpaths::*;
pub use stream::*;
pub use tables::*;
pub use wire::*;
