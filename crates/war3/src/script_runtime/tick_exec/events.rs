//! 死亡、区域进出和物品事件的发射及分发报告。

use crate::script_runtime::boot::CompiledProgram;
use crate::script_runtime::stream_vm::VmError;
use crate::script_runtime::trigger_events::{self, DispatchOutcome, EvalInput};

use super::{TickExecDomain, TriggerJournalOp};

/// 死亡链分发宿主桶（E-0263 §5 asm 钉三桶——**勘正 E-0247「全域带」读法：
/// 玩家单位带实=owner 玩家对象桶分发**；单位线=单位自桶；widget 面=dedw
/// sub 桶）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeathBucket {
    /// 0x80214——FUN_6f668890（GetOwningPlayer 核）返回值直入 ECX→
    /// FUN_6f242e80（键专用 wrapper，唯一 caller=FUN_6f65e170）。
    OwnerPlayer,
    /// 0x80235——FUN_6f65d6e0 单位自桶（45 callers 连片发射原语）。
    UnitSelf,
    /// 0x80259——FUN_6f633650 素 CEvent{0xd01a0}→dedw notify FUN_6f25e6d0
    /// 归因→CScriptEvent{0x80259}→sub 桶（FUN_6f0562e0 CObserver 槽4 纯
    /// 转发→FUN_6f056340 桶走查——E-0263 §5 体级补链）。
    WidgetDedwSub,
}

/// 激发键→分发宿主桶（E-0263 §5 asm 钉）。
fn death_bucket(key: u32) -> DeathBucket {
    match key {
        trigger_events::KEY_PLAYER_UNIT_DEATH => DeathBucket::OwnerPlayer,
        trigger_events::KEY_UNIT_DEATH => DeathBucket::UnitSelf,
        _ => DeathBucket::WidgetDedwSub,
    }
}

/// 死亡链单键报告（激发核→分发站→动作环逐门结果）。
#[derive(Debug, Clone, PartialEq)]
pub struct DeathKeyReport {
    /// 激发键。
    pub key: u32,
    /// 分发宿主桶。
    pub bucket: DeathBucket,
    /// 在册门短路（FUN_6f0566d0 零注册——gate 先于 AGILE 借出/FUN_6f245080）。
    pub gate_short_circuit: bool,
    /// 源活性门读数（"dcsw"——显式输入回显）。
    pub source_valid: bool,
    /// 分发站逐触发器结果（注册序）。
    pub dispatched: Vec<(i32, DispatchOutcome)>,
    /// 动作执行（Fired+eval_passed 弹取——进入字→退出）。
    pub action_runs: Vec<(
        u32,
        Result<crate::script_runtime::stream_vm::VmExit, VmError>,
    )>,
}

/// 死亡事件发射报告（FUN_6f65e170 三键序逐键——键序=
/// [`trigger_events::death_emission_keys`] 引擎序）。
#[derive(Debug, Clone, PartialEq)]
pub struct DeathEmissionReport {
    /// 垂死单位句柄。
    pub unit: i32,
    /// 击杀源（显式输入回显）。
    pub killer: Option<i32>,
    /// 逐键报告（0x80214→0x80235→0x80259）。
    pub keys: Vec<DeathKeyReport>,
}

/// 区域链单键报告（E-0267 消费：region 绑定门/filter 门→分发站→动作环）。
#[derive(Debug, Clone, PartialEq)]
pub struct RegionKeyReport {
    /// 激发键（0x80205/0x80206）。
    pub key: u32,
    /// 在册门短路（键零注册或 region 绑定门全拒）。
    pub gate_short_circuit: bool,
    /// region 绑定门外计数（他 region 注册行——[reg+0x34] 不匹配）。
    pub region_gate_rejected: usize,
    /// filter 门拒计数（带 filter 且评价 false 的注册行——[reg+0x38]）。
    pub filter_gate_rejected: usize,
    /// 分发站逐触发器结果（注册序）。
    pub dispatched: Vec<(i32, DispatchOutcome)>,
    /// 动作执行（Fired+eval_passed 弹取——进入字→退出）。
    pub action_runs: Vec<(
        u32,
        Result<crate::script_runtime::stream_vm::VmExit, VmError>,
    )>,
}

/// 区域事件发射报告（E-0267 消费：单键〔enter/leave〕发射）。
#[derive(Debug, Clone, PartialEq)]
pub struct RegionEmissionReport {
    /// 事件键。
    pub key: u32,
    /// region 句柄。
    pub region: i32,
    /// 进/出单位句柄。
    pub unit: i32,
    /// 单键报告。
    pub report: RegionKeyReport,
}

// ===== 物品事件发射（E-0309 契约 I3 消费；2026-12-02 I2-W 写码窗） =====

/// 物品事件两键的分发宿主桶（E-0263 §5 asm 钉：玩家单位带＝owner 玩家对象桶
/// 〔物品键 wrapper thiscall ECX＝owner〕；单位线＝单位自桶 `FUN_6f65d6e0`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemBucket {
    /// 玩家键 `0x80230..232`（`EVENT_PLAYER_UNIT_{DROP,PICKUP,USE}_ITEM`）。
    OwnerPlayer,
    /// 单位键 `0x80255..257`（`EVENT_UNIT_{DROP,PICKUP,USE}_ITEM`）。
    UnitSelf,
}

/// 物品事件单键报告（激发核→分发站→动作环逐门结果）。
#[derive(Debug, Clone, PartialEq)]
pub struct ItemKeyReport {
    /// 激发键。
    pub key: u32,
    /// 分发宿主桶。
    pub bucket: ItemBucket,
    /// 在册门短路（`FUN_6f0566d0` 零注册——gate 先于 AGILE 借出/fire 核）。
    pub gate_short_circuit: bool,
    /// 源活性门读数（"dcsw"——显式输入回显）。
    pub source_valid: bool,
    /// 分发站逐触发器结果（注册序）。
    pub dispatched: Vec<(i32, DispatchOutcome)>,
    /// 动作执行（Fired+eval_passed 弹取——进入字→退出）。
    pub action_runs: Vec<(
        u32,
        Result<crate::script_runtime::stream_vm::VmExit, VmError>,
    )>,
}

/// 物品事件发射报告（两键序＝玩家键→单位键，[`crate::world_runtime::item::ItemEventKind::emission_keys`]）。
#[derive(Debug, Clone, PartialEq)]
pub struct ItemEmissionReport {
    pub kind: crate::world_runtime::item::ItemEventKind,
    /// 持有单位句柄。
    pub unit: i32,
    /// 被操作物品句柄。
    pub item: i32,
    /// 逐键报告。
    pub keys: Vec<ItemKeyReport>,
}

impl TickExecDomain {
    /// 单位死亡事件发射（E-0263 消费，2026-11-17 写码窗 W2 线A——纯消费
    /// 零新 job；档=`docs/evidence/e0263.md`+`e0247.md`）。
    ///
    /// **发射面**（FUN_6f65e170 死亡发射体转录）：前提=死亡跨越已由世界域
    /// 裁定（E-0247 单一源 `death_gate`/receive_damage 管线——管线 journal
    /// 零死亡发射键=E-0240 消费注记「真实分发=trigger_events 域」；本函数
    /// 零世界模拟零跨越判定——调用方持跨越事实后显式调用）。
    ///
    /// 键序=`trigger_events::death_emission_keys(true)` 引擎序（E-0247 发射
    /// 链单一源）：0x80214（owner 玩家桶——FUN_6f242e80 键专用 wrapper）→
    /// 0x80235（单位自桶——FUN_6f65d6e0）→0x80259（widget 面——
    /// FUN_6f633650 素 CEvent→dedw notify FUN_6f25e6d0 归因转换→sub 桶）。
    /// 每键=在册门 FUN_6f0566d0 零注册短路（gate 先于 AGILE 借出）→
    /// FUN_6f245080 激发核转录（journal `DeathFireCore`）→按注册序逐触发器
    /// 走分发站 [`trigger_events::dispatch`]（journal `Dispatched`）→
    /// Fired+eval_passed 弹动作环（journal `ActionRun`——execute_family1_fire
    /// 同形）。
    ///
    /// `source_valid`=tag "dcsw" 源活性门读数（FUN_6f25bc60 vt+0x1c——显式
    /// 输入）；fire 窗口置事件源槽（GetTriggerUnit 底座）、收口清（回收）。
    pub fn emit_unit_death(
        &mut self,
        program: &CompiledProgram<'_>,
        unit: i32,
        killer: Option<i32>,
        source_valid: bool,
    ) -> DeathEmissionReport {
        self.core
            .journal_push(TriggerJournalOp::DeathEmitted { unit, killer });
        let mut keys = Vec::new();
        for key in trigger_events::death_emission_keys(true) {
            // 在册门（FUN_6f0566d0=[this+8]!=0 桶查询——零注册短路，引擎
            // gate 先于 AGILE 借出/FUN_6f245080）。
            let targets = self.core.registry.registered_for(*key);
            if targets.is_empty() {
                keys.push(DeathKeyReport {
                    key: *key,
                    bucket: death_bucket(*key),
                    gate_short_circuit: true,
                    source_valid,
                    dispatched: Vec::new(),
                    action_runs: Vec::new(),
                });
                continue;
            }
            self.core.journal_push(TriggerJournalOp::DeathFireCore {
                key: *key,
                source: unit,
                source_valid,
                bucket: death_bucket(*key),
            });
            // fire 核窗口：事件源槽=CScriptEvent{+0x10}（FUN_6f2651d0
            // (source,1) 源句柄注册面——GetTriggerUnit 读回；ctx 压槽3=
            // 分发宿主对象=形状登记不落地）。
            self.core.ctx_event_source = Some(unit);
            self.core.ctx_event_key = Some(*key);
            let mut dispatched = Vec::new();
            let mut action_runs = Vec::new();
            for trigger in targets {
                let outcome = trigger_events::dispatch(
                    &mut self.core.host,
                    trigger,
                    *key,
                    source_valid,
                    EvalInput::Real,
                );
                self.core.journal_push(TriggerJournalOp::Dispatched {
                    trigger,
                    key: *key,
                    outcome: outcome.clone(),
                });
                if let DispatchOutcome::Fired(report) = &outcome {
                    if report.eval_passed {
                        action_runs.extend(self.drain_action_entries(program));
                    }
                }
                dispatched.push((trigger, outcome));
            }
            // 回收位（FUN_6f2662e0 对应面——窗口收口清）。
            self.core.ctx_event_source = None;
            self.core.ctx_event_key = None;
            keys.push(DeathKeyReport {
                key: *key,
                bucket: death_bucket(*key),
                gate_short_circuit: false,
                source_valid,
                dispatched,
                action_runs,
            });
        }
        DeathEmissionReport { unit, killer, keys }
    }

    /// 区域事件发射（E-0267 消费：enter/leave 火面——检测链
    /// `world_runtime::region_detect` 产出经 region 绑定门/filter 门入
    /// 分发站；镜像 [`TickExecDomain::emit_unit_death`] 单键版）。
    ///
    /// 序：journal `RegionEmitted`→键=`kind.script_key()`→region 绑定门
    /// （`registered_for_region`——他 region 行拒）→filter 门（带 filter 行
    /// 过 `filter_eval(handle)`——评价面=调用方供给，filterfunc VM 调用
    /// 接线=下一刀）→零目标短路→`RegionFireCore`+ctx 事件源槽（进/出
    /// 单位=GetTriggerUnit 族底座）→`trigger_events::dispatch` 逐触发器→
    /// Fired+eval_passed 弹动作→窗口收口清。
    pub fn emit_region_event(
        &mut self,
        program: &CompiledProgram<'_>,
        kind: crate::world_runtime::region_detect::RegionEventKind,
        region: i32,
        unit: i32,
        filter_eval: &dyn Fn(i32) -> bool,
        source_valid: bool,
    ) -> RegionEmissionReport {
        let key = kind.script_key();
        self.core
            .journal_push(TriggerJournalOp::RegionEmitted { key, region, unit });
        let bound = self.core.registry.registered_for_region(key, region);
        let region_gate_rejected = self
            .core
            .registry
            .registered_for(key)
            .len()
            .saturating_sub(bound.len());
        let after_filter: Vec<i32> = bound
            .iter()
            .filter(|r| match r.filter {
                None => true,
                Some(fh) => fh == 0 || filter_eval(fh),
            })
            .map(|r| r.trigger)
            .collect();
        let filter_gate_rejected = bound.len() - after_filter.len();
        if after_filter.is_empty() {
            return RegionEmissionReport {
                key,
                region,
                unit,
                report: RegionKeyReport {
                    key,
                    gate_short_circuit: true,
                    region_gate_rejected,
                    filter_gate_rejected,
                    dispatched: Vec::new(),
                    action_runs: Vec::new(),
                },
            };
        }
        self.core.journal_push(TriggerJournalOp::RegionFireCore {
            key,
            source: unit,
            region,
            filter_pass: if filter_gate_rejected > 0 {
                Some(false)
            } else {
                bound.iter().any(|r| r.filter.is_some()).then_some(true)
            },
        });
        self.core.ctx_event_source = Some(unit);
        let mut dispatched = Vec::new();
        let mut action_runs = Vec::new();
        for trigger in after_filter {
            let outcome = trigger_events::dispatch(
                &mut self.core.host,
                trigger,
                key,
                source_valid,
                EvalInput::Real,
            );
            self.core.journal_push(TriggerJournalOp::Dispatched {
                trigger,
                key,
                outcome: outcome.clone(),
            });
            if let DispatchOutcome::Fired(report) = &outcome {
                if report.eval_passed {
                    action_runs.extend(self.drain_action_entries(program));
                }
            }
            dispatched.push((trigger, outcome));
        }
        self.core.ctx_event_source = None;
        RegionEmissionReport {
            key,
            region,
            unit,
            report: RegionKeyReport {
                key,
                gate_short_circuit: false,
                region_gate_rejected,
                filter_gate_rejected,
                dispatched,
                action_runs,
            },
        }
    }
}

impl TickExecDomain {
    /// 物品事件发射（E-0309 I3：`Unit_Emit{Drop,Pickup,UseItem}`——玩家键 wrapper
    /// ＋单位自桶原语；两键序＝[`crate::world_runtime::item::ItemEventKind::emission_keys`]）。
    ///
    /// 每键：journal `ItemFireCore`→在册门（`registered_for` 空＝短路，引擎 gate
    /// `FUN_6f0566d0` 先于借出）→fire 窗口置事件源槽（单位——wrapper
    /// `FUN_6f24d3c0(unit)` 填充）、事件键、被操作物品槽（`GetManipulatedItem`
    /// 读回面）→`trigger_events::dispatch` 逐触发器→Fired+eval_passed 弹动作→窗口
    /// 收口清。镜像 [`TickExecDomain::emit_unit_death`]。两键均按注册表全量分发
    /// （owner 玩家桶／单位自桶的过滤面未建模——与死亡发射同口径）。
    pub fn emit_item_event(
        &mut self,
        program: &CompiledProgram<'_>,
        kind: crate::world_runtime::item::ItemEventKind,
        unit: i32,
        item: i32,
        source_valid: bool,
    ) -> ItemEmissionReport {
        self.core
            .journal_push(TriggerJournalOp::ItemEmitted { kind, unit, item });
        let mut keys = Vec::new();
        for key in kind.emission_keys() {
            let bucket = if key == kind.player_key() {
                ItemBucket::OwnerPlayer
            } else {
                ItemBucket::UnitSelf
            };
            let targets = self.core.registry.registered_for(key);
            if targets.is_empty() {
                keys.push(ItemKeyReport {
                    key,
                    bucket,
                    gate_short_circuit: true,
                    source_valid,
                    dispatched: Vec::new(),
                    action_runs: Vec::new(),
                });
                continue;
            }
            self.core.journal_push(TriggerJournalOp::ItemFireCore {
                key,
                unit,
                item,
                source_valid,
                bucket,
            });
            self.core.ctx_event_source = Some(unit);
            self.core.ctx_event_key = Some(key);
            self.core.ctx_event_item = Some(item);
            let mut dispatched = Vec::new();
            let mut action_runs = Vec::new();
            for trigger in targets {
                let outcome = trigger_events::dispatch(
                    &mut self.core.host,
                    trigger,
                    key,
                    source_valid,
                    EvalInput::Real,
                );
                self.core.journal_push(TriggerJournalOp::Dispatched {
                    trigger,
                    key,
                    outcome: outcome.clone(),
                });
                if let DispatchOutcome::Fired(report) = &outcome {
                    if report.eval_passed {
                        action_runs.extend(self.drain_action_entries(program));
                    }
                }
                dispatched.push((trigger, outcome));
            }
            self.core.ctx_event_source = None;
            self.core.ctx_event_key = None;
            self.core.ctx_event_item = None;
            keys.push(ItemKeyReport {
                key,
                bucket,
                gate_short_circuit: false,
                source_valid,
                dispatched,
                action_runs,
            });
        }
        self.core
            .item_event_log
            .push(crate::world_runtime::item::inventory::ItemEventRecord {
                kind,
                unit,
                item,
                keys: kind.emission_keys(),
            });
        ItemEmissionReport {
            kind,
            unit,
            item,
            keys,
        }
    }
}
