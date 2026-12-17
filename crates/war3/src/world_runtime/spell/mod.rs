//! 非攻击技能/施法与订单下发运行时域（E-0310 全档消费：S1–S16）。
//!
//! 证据＝`docs/evidence/e0310.md`（Q1–Q5、S1–S6、增补二/三/四）与其四份汇总：
//! `e0310-spell-{static,emu}.txt`（140/140、101/101）、
//! `e0310-e0309-e0308-e0247-closure.txt`（Q1 1077/1077）、
//! `e0310-us1-us2-us4-{static,emu}.txt`（81/81、51/51）、
//! `e0256-e0310-prod-order-{static,emu}.txt`（158/158、78 向量/83 断言）。
//!
//! 逐子模块：
//! - [`data`]（S1）：`AbilityData.slk`/`AbilityMetaData.slk` 四档覆盖序行视图与
//!   `CAbilityDefData` stride-0x68 逐级参数；
//! - [`ability`]（S1/S2）：`CAbility` 布局、`FindAbility` 7 硬编码槽＋链表、增删、
//!   等级（含原版 `Inc` max+1 越界）、永久引用计数与玩家禁用门；
//! - [`precast`]（S3）：7 级前置门与冷却（含 `0.01f` 重排）；
//! - [`cast`]（S4）：5 阶段状态机与扣蓝/效果/冷却/打断时序；
//! - [`events`]（S5）：10 枚双码施法事件与 9 个 `GetSpell*`；
//! - [`orders`]（S6）：348 条静态订单表、三组 `Issue*` 门控与路由；
//! - [`order_table`]（S6）：订单名↔ID 静态表与对象名表；
//! - [`command_bar`]（S7）：`CCommandBar` 运行期序标表（TSHash 桶表、
//!   `RegisterOrder` 首注册胜、`GetOrderFlags` 真体、`Reg5/Reg7` 壳与 33 处已知旗标站点）；
//! - [`issue_core`]（S8）：`IssuePt_Core`/`IssueTgt_Core` 两核逐位路由；
//! - [`order_variants`]（S9）：20 名 `IssueBuild*/IssueInstant*/IssueNeutral*/Group*`
//!   变体入口链（群组 12 人上限、群组立即无上限）；
//! - [`chase`]（S10）：超距追击子订单 `0xd0174`/`0xd016b` 与「追—验—再追/收尾」闭环；
//! - [`channel`]（S11）：引导波次、跟进与打断链（含暴风雪停与烈焰风暴落地门）；
//! - [`effect`]（S12＋U-S20 首批）：`vt+0x394` 通用提交门、`vt+0x3c0` 四路派发与代表 4CC 表；
//!   目标类判定 `0x6f5c5210`、神圣之光体 `0x6f5b9fc0`；子模块 [`effect::aoe_scan`]（AOE 扫圆核
//!   `0x6f56a7f0`＋逐目标回调 `0x6f573b10`）与 [`effect::missile_hit`]（雷击弹体命中体
//!   `0x6f56b690`）＝E-0169 增补九/十共享核；子模块 [`effect::terrain_sample`]（地形高度
//!   采样器 `0x6f634b40`＝Q3 表 `AEbl` 行所引核，E-0264 增补十三⑦）＝U-S20 续批；
//!   子模块 [`effect::effect_body`]（AUdc 死亡缠绕体/AUfn 霜冻新星体/AHtc-AOws 共用体/
//!   AHtb-ANfb 发射面＝E-0310 增补六）与 [`effect::flag_getters`]（`vt+0x42c` 逐类取值器
//!   微体群＋槽值表＋`vt+0x430` 挂 Buff 三体＝E-0310 增补八）＝U-S20 第六批；子模块
//!   [`effect::class_effects`]（AOcl/AEbl/AHwe/AOsf/Ablo/Aply 六类效果体＋'BOsf'＋通用
//!   施加原语＝E-0310 增补七）＝U-S20 第七批；
//! - [`order_getters`]（S14）：六名订单事件取值器（双键门）；
//! - [`skill`]（S15）：`AbilityId`/`AbilityId2String`/`GetLearnedSkill(Level)`/
//!   `UnitModifySkillPoints` 六门；
//! - [`shield`]（S16）：多盾 `0x2b..0x32` 升序扫描、Spell Shield 最低优先级、
//!   `0xd0174` 移动目标重置与寻路节流门。
//!
//! **残留边界**（详见各模块头与 `.zcode/plans/battle-spell-closure-consume-20261203.md`）：
//! - `U-S19`：`Unit_CanIssuePt/Tgt/Imm` 的逐能力 `vt+0x25c/0x260` 订单匹配谓词与
//!   「全链最小错误码」归并次序未逐句建模（门值由调用方注入）；
//! - `U-S17`：`0xd015f`/`0xd0160` 恢复事件落地体未展开；
//! - `U-S18`：`vt+0x398`/`vt+0x388` 的逐类覆盖未展开；
//! - `U-S20`：46 个 `vt+0x3c0` 直接覆盖类的效果体、`vt+0x418/41c/420/424/428`
//!   逐类落地——**首批已落**（[`effect`] 目标类判定＋神圣之光体＋三个共享核，2026-12-17
//!   DOTA-SPECEFF-W），续批落 [`effect::terrain_sample`]（`AEbl` 行所引核，2026-12-17
//!   DOTA-SPECEFF3-W），第六批落 [`effect::effect_body`]＋[`effect::flag_getters`]
//!   （增补六/八九类效果面＋槽族面，2026-12-17 DOTA-SPECEFF6-W），第七批落
//!   [`effect::class_effects`]（增补七六类效果体，同日续棒）；余量未展开：增补五
//!   Renew 族/CL-HW 枚举形/ItemGiveGold/Exhume/FL-MB 生命周期槽、AOsh/AUcs 直线波核
//!   0x6f4efba0 与跳链核 0x6f4c4d00 全转录、弹道核全转录、执行向量；逐类
//!   闭合状态与证据缺口见 `.zcode/plans/dota-speceff-w-20261217.md`（首批）、
//!   `.zcode/plans/dota-speceff3-w-20261217.md`（续批复核）与
//!   `docs/evidence/e0310.md` 增补末节沿留；
//! - `U-S21`：句柄解引用链 `0x6f248370`/`0x6f6693c0` 与 `vt+0x180` 逐类吸收体未展开。

pub mod ability;
pub mod cast;
pub mod channel;
pub mod chase;
pub mod command_bar;
pub mod data;
pub mod effect;
pub mod events;
pub mod issue_core;
pub mod order_getters;
pub mod order_table;
pub mod order_variants;
pub mod orders;
pub mod precast;
pub mod shield;
pub mod skill;
