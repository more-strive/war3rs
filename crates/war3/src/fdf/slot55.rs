//! 槽55 绑定机制（`fdf::slot55`，P1 线一刀②）。
//!
//! 证据：`docs/evidence/e0070.md`（事实① 槽55 助手族机制闭环：FUN_6f09ef40
//! 顺序消费/查子帧 + FUN_6f09c700 FDF 节点→屏幕持有者登记 + 逐屏按钮族三步
//! 「创建→CControlSet 挂链→事件接线」）+ E-0163（① FUN_6f09f000 步进器体
//! 定案=名字哈希查子帧、③ Hilighted 装载表 @0x6f95cbc0 2 条 +NULL 终止、
//! 槽63 do-while 遍历、FUN_6f18e490 intern 登记体）+ E-0166（三屏槽55 字段级
//! 三元组全表 MM15/SP19/SS32 + 字段写站形「帧指针引用计数 ++→旧值 --/零释放
//! →[this+off]=帧」+ 查名机制寄存器流：名字走 ECX、外层粗键恒 0）+
//! E-0165（§B2 CLoading 槽55 `FUN_6f2bd430` 残面：13 顺序绑定对表〔勘误
//! E-0124「×11」〕+ 三段非空门 + `+0x1e4` 双分支矩阵 + CLoadingPlayerSlot
//! 数组带全链）+ E-0101（注册对三步链：查子控件→CControlSet 集挂→
//! FUN_6f0bf020(事件,屏,1)）。
//!
//! 装配全序（E-0166 事实①/②）：
//! ```text
//! 屏槽55 loader（逐屏覆写体）
//!   ├─ FUN_6f09c700 公共头：FDF 节点→屏幕持有者登记（node[6]=this）
//!   ├─ 查名族 FUN_6f2c3840(名,id,使能)/FUN_6f2c38c0(名,id) / 裸查 FUN_6f09ef40
//!   │     └─ 帧指针引用计数 ++（+4）→ 旧值 --/零释放 → [this+off]=帧
//!   ├─ FUN_6f0bf020(id, this, 1) 事件注册（注册对名→事件号）
//!   └─ vt+0x10c(使能态) / FUN_6f7c0920 音频挂接（helper 三参变体）
//! ```
//!
//! **未证处不实现**：外层粗键非 0 用户集与 FUN_6f09fee0/6f09fa70 调用方全景
//! （E-0166 未决⑤）；Hilighted/Disabled 值 0x64/0x65 的消费方（0x18 带名→值
//! 注册表的读方未证——本面只落装载与 intern 面）；SS 动态数组 +0x264 消费方
//! 遍历；vt+0x10c 使能位与 DAT_6fbe55a8 显示门业务语义；`FUN_6f029ab0()`
//! 返回值业务名（网关/BN 可用性候选，未逐句）；CLoading LoadingBar 进度值
//! 写方（E-0165 未决③，E-0206 收窄中——运行期，不实现不猜）；帧显隐
//! vt+0xd0/vt+0xd4 的**极性**（E-0165 §⑥ 原口径「0xd0 显」与 E-0177 勘误
//! 候选「0xd4=显示/0xd0=隐藏」相反，归归属窗复核——矩阵只落槽位形状级）。
//! 字段偏移全部按 E-0166/E-0165 对表原样转录，不推广到未对表屏。

// ===== 子模块（2026-11-14 规范一致性重构拆出；crate::fdf::slot55::* 经 re-export 路径零变） =====

pub mod bind;
pub mod tables;
pub mod tables_ext;
pub mod tables_options;

pub use bind::*;
pub use tables::*;
pub use tables_ext::*;
pub use tables_options::*;

// ─────────────────────────
// 活档锚常量
// ─────────────────────────

/// 槽55 机制锚（E-0070/E-0163/E-0166）。
pub mod targets;

// ─────────────────────────
// E-0165 CLoading 槽55 残面（13 顺序绑定对表 + 三段门 + 0x1e4 矩阵 +
// CLoadingPlayerSlot 数组带；`FUN_6f2bd430` 1448B/43 块——E-0064「6,057B」
// 勘误候选）
// ─────────────────────────

/// E-0165 §B2 CLoading 面锚（CLoadingPlayerSlot 数组带全链 + 槽55 体/旗标）。
pub mod loading_targets;

/// E-0287 增补（E-0287D）屏 22 `CLoadingPlayerSlot` 玩家槽带：四站表＋逐行绑定＋
/// 数组带构造/就绪消费/释放分工（屏 1 CLoading 宿主消费）。
pub mod loading_band;

pub use loading_band::*;

/// E-0287 增补二（MENU-E0287-EV2）就绪流标识转换（泵记录哈希；两写站与等级源
/// 共用原语）。
pub mod ready_route;

/// E-0287 增补二行内容语义（名字链/种族键表/队色下标/等级源与 Level 臂）。
pub mod loading_row_content;

/// E-0287 增补二带填装编排（分档旗/三趟/标题行发射/行高推进/容器高）。
pub mod loading_band_fill;

#[cfg(test)]
mod tests;
