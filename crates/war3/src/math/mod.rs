//! 中立数学原语（整数真模、软浮点、截断换算）。
//!
//! 2026-12-07 架构刀 R3：这些原语原本分别落在 `render` 与 `world_runtime`，
//! 两侧互借造成模块级双向依赖（render→sim、sim→render）。迁入本模块后只允许
//! 向下引用（render／world_runtime → math），原位置保留 `pub use` 兼容一版。
//! **纯位移，算法逐字不变**；数值契约由既有套件继续守。

pub mod cvtt;
pub mod softfloat;
pub mod true_mod;

pub use cvtt::*;
pub use softfloat::*;
pub use true_mod::*;
