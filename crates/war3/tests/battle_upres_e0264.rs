//! E-0264 增补（UPRES-EV 2026-12-05）定谳项消费验收（UPRES-W 纯消费写码窗，世界渲染线——
//! 零 REA job、零 War3.exe 启动/attach）。
//!
//! 权威面＝`docs/evidence/e0264.md`「增补：UPRES-EV 取证窗对未决①②④⑤⑥⑦⑧⑨⑩的收窄」节。
//! 预期值一律**机械解析**（不手抄）：
//! - `evidence/summaries/e0264b-emu.txt`（sha256 钉值）：§1 选圈半径定向行
//!   （gear·scale·源→f32 小端字节）与「N 例」计数、§2 玩家→色纹理索引式句与例数、
//!   §4 UberSplat 门序 PASS 句、§5 态值包装调用序 PASS 句；
//! - `evidence/summaries/e0264b-static.txt`（sha256 钉值）：§2 CUnit vt 呈现域槽行、
//!   §5 SelectionCircle 串普查行与五宿主站数、§6 Tokenizer 虚表、§11 Profile 分档带；
//! - 转录依据＝探针 `evidence/parsers/probe_e0264b_{static,emu}.py`（未改）：§2 十一例
//!   元组表、§1 定向用例表、§4 句柄常量、§5 期望序 `want` 表与替身返回值表、串常量
//!   `STRS` 表——全部自探针源解析；
//! - 详情档增补节 ②④⑤⑦⑨⑩ 各行里的地址与字段偏移。
//!
//! 口径：§1／§2／§4／§5 为引擎真字节执行台已对拍的面。`FUN_6f31f0d0` 消费链与
//! `FUN_6f703a70` 分档循环**无执行台向量**（证据句＋整函数钉字节）——其控制流预期由
//! 已钉函数体的指令流推出，并以字节门锁判读指令（表 `pinned_bytes::PINNED_BYTES`，
//! 字节自 `Game.dll` 机械提取）。
//!
//! `Game.dll` 在场且哈希过基线时跑锚址字节门（虚表槽／RTTI 名／串常量／全镜像 dword
//! 引用计数）；缺席即 skip-with-reason 早退。§3（⑥属性提供者发布体）、§6／§7（血条域）
//! 不在本刀。
//!
//! 子模块（`tests/upres_e0264/`，`#[path]` 挂载——`battle_quest_board_e0311` 同例）：
//! `support`（解析底座）、`pinned_bytes`（判读指令字节表）、`radius`（②）、`color`（④）、
//! `splat_shadow`（⑦⑩）、`state_wrap`（⑤）、`anchors_tiers`（⑧⑨＋⑤槽位）。

#![allow(dead_code)]

mod common;

#[path = "upres_e0264/anchors_tiers.rs"]
mod anchors_tiers;
#[path = "upres_e0264/color.rs"]
mod color;
#[path = "upres_e0264/pinned_bytes.rs"]
mod pinned_bytes;
#[path = "upres_e0264/radius.rs"]
mod radius;
#[path = "upres_e0264/splat_shadow.rs"]
mod splat_shadow;
#[path = "upres_e0264/state_wrap.rs"]
mod state_wrap;
#[path = "upres_e0264/support.rs"]
mod support;
