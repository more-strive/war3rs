//! 非攻击技能/施法与订单下发运行时域（E-0310 首批契约 S1–S6 消费，2026-12-02 S2-W
//! 写码窗，纯消费零 REA job、零 War3.exe 启动）。
//!
//! 证据＝`docs/evidence/e0310.md`（Q1–Q5、S1–S6）与 `evidence/summaries/e0310-spell-{static,emu}.txt`
//! （静态 140/140、真字节 101/101 PASS）。逐子模块：
//! - [`data`]（S1）：`AbilityData.slk`/`AbilityMetaData.slk` 四档覆盖序行视图与
//!   `CAbilityDefData` stride-0x68 逐级参数；
//! - [`ability`]（S1/S2）：`CAbility` 布局、`FindAbility` 7 硬编码槽＋链表、增删、
//!   等级（含原版 `Inc` max+1 越界）、永久引用计数与玩家禁用门；
//! - [`precast`]（S3）：7 级前置门与冷却（含 `0.01f` 重排）；
//! - [`cast`]（S4）：5 阶段状态机与扣蓝/效果/冷却/打断时序（效果体＝回调钩 U-S4）；
//! - [`events`]（S5）：10 枚双码施法事件与 9 个 `GetSpell*`；
//! - [`orders`]（S6）：348 条静态订单表、三组 `Issue*` 门控与路由。
//!
//! **显式边界**：U-S1 超距追击、U-S2 引导波次、U-S3 `GetOrderFlags` 表与
//! `IssueBuild/Neutral/Instant/Group*` 变体、U-S4 派生技能 `vt+0x394` 效果体与
//! fourCC 工厂绑定——均未证，以回调钩/显式输入/具名 Unsupported 承载，不猜实现。

pub mod ability;
pub mod cast;
pub mod data;
pub mod events;
pub mod order_table;
pub mod orders;
pub mod precast;
