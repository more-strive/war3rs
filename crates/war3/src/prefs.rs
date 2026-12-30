//! CPreferencesWar3 偏好表与读写契约（Game.dll `.rdata` / 静态代码面）。
//!
//! 证据链：
//! - E-0005：读取器 `FUN_6f023ed0` 域 `0..0x4e`（79 项）、未命中以 `atol(默认值串)` 取值后回存。
//! - E-0009：表区与串池形状（79×16、子键指针数组、blob 布局）。
//! - E-0028：本实现 + 真档回归双实现对照。
//! - **E-0032**：表基址与字段偏移代码级定案（`0x6f950dc8` 起 79×16，
//!   `{char* 名称; int 子键索引; int 值类型; char* 默认值}`），名称由**数组直索引**
//!   而非链式假设；读侧数值/字符串双路、写侧选择器哨兵、注册表键构造全部落代码。
//! - **E-0036**：79 项表编入 [`ENTRY_DATA`] + 运行时缓存/装载/保存（注册表后端注入），
//!   编入副本与真档逐项一致、值类型/选择器/写侧物化由证据测试锚定。
//! - **E-0161 面②**：[`probe_registry_int`] 消费 `FUN_6f023cc0` 型 0 分支，
//!   绕缓存探测注册表读取是否成功；型 1 直通仍沿留（E-0184 事实⑤）。
//!
//! 勘误（E-0032 对 E-0009/E-0028 的订正）：旧实现按 `0x6f950dd0` 取基址，
//! 名称靠「前项第 3 字段」链式补偿才凑对，子键索引整体错位一项（Video 组被记成
//! 22 项，实为 23 项；末项 `chatsupport` 实属 `\Misc`，非「被 `\Video` 常量占用」）。
//!
//! 未复现的部分：缓存桶结构（`this+0x44`/`this+0x4c` 数值桶、
//! `this+0x1c`/`this+0x24` 字符串桶的节点布局与扩容算法，已取证见 E-0161/E-0184）。
//! 本模块的运行时缓存只实现
//! **接口级可观察行为**（命中/未命中取默认并回存、数值与字符串两套缓存分离），
//! 不冒充桶布局等价。
//!
//! 运行时（PROJECT.md「成品资产策略」：成品不读 Game.dll）：79 项表以
//! [`ENTRY_DATA`] 编入二进制；注册表访问经 [`RegistryStore`] 由调用方注入。
//! hive 与 `Software\Blizzard Entertainment\` 根前缀见 E-0038/E-0218；
//! `win32_registry` 后端复用 `loader::installroot` 的常量与读序。

use crate::pe::PeImage;
use std::collections::HashMap;

// ===== 子模块（2026-11-14 规范一致性重构拆出；crate::prefs::* 经 re-export 路径零变） =====

pub mod apply;
pub mod runtime;
pub mod table;

pub use apply::*;
pub use runtime::*;
pub use table::*;

#[cfg(feature = "win32")]
pub mod win32_registry;
