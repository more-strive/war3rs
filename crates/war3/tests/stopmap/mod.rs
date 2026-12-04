//! melee 停点盘点（STOPMAP-W，2026-12-03）——源条目落盘与停点选行工具（测试侧只读）。
//!
//! 口径：
//! - 产品七源 journal **逐条**落 TSV：`detail` 列＝该条目的 Rust `Debug` 原样（唯一
//!   改写＝制表/回车/换行字符换成空格，替换计数写进 `meta.txt`），`kind` 列＝
//!   variant 名——原始条目不挑字段、不丢行；不落 journal 的停点源逐条落 `pre_run.tsv`；
//! - 「停点行」只由 [`select`] 的编号规则从这些条目机械选出（每行回指规则 ID 与
//!   源 seq），选行 match 对产品枚举逐变体穷尽、不用通配；表由程序生成，不手抄；
//! - 只用链／执行域／运行时的只读访问器，零 `crates/war3/src/` 改动。
//!
//! 帧号约定：`-6..=-1`＝开跑前的六个引导站（编译／`<init>`／config／世界启动／main／
//! 开跑站链），`>=0`＝`WorldEntryChain::frame` 的 0 基帧号。
//! journal 下标→帧由 [`dump::Origins`] 的阶段标记定位（journal 单调追加、跑内不清）。
//!
//! 停点源全集与规则表见 [`select`] 模块头。两个非逐条源：`ai-state`（AI 状态逐帧采样判
//! 「已登记未推进」）、`corpus`（三文件调用位计数判「AI 线无调用方」——melee 八链动作体
//! 在地图脚本里，计数须扫全三文件，见 [`corpus`] 模块头）。
//!
//! 模块：[`dump`]（落盘工具／帧归属）·[`select`]（停点选行规则表）·[`lane`]（B8 入口
//! 复刻）·[`run`]（单次跑）·[`report`]（逐条落盘＋选行）·[`check`]（回读核验）·
//! [`corpus`]（语料闭包事实）·[`classify`]（三类归类侧表）·[`table`]（汇总表）·
//! [`synthetic`]（规则自检：实跑里恒不出现的规则用合成条目逐条过）。

#![allow(dead_code)]

pub mod check;
pub mod classify;
pub mod corpus;
pub mod dump;
pub mod lane;
pub mod report;
pub mod run;
pub mod select;
pub mod synthetic;
pub mod table;
