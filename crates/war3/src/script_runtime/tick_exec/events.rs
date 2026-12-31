//! 死亡、区域进出和物品事件的发射及分发报告。

use crate::script_runtime::boot::CompiledProgram;
use crate::script_runtime::stream_vm::VmError;
use crate::script_runtime::trigger_events::{self, DispatchOutcome};
use crate::world_runtime::boolexpr;
use crate::world_runtime::region_detect::RegionEventKind;
use crate::world_runtime::unit_attrs::CTX_FILTER_SLOT;

use super::boolexpr_eval::CoreRealm;
use super::{CtxSlot3, TickExecCore, TickExecDomain, TriggerJournalOp};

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

// ===== 单位交互／建造完成事件发射（E-0328 增补二 Q1 消费；M6 发射端） =====

/// 攻击事件玩家级键（`0x80212`＝`EVENT_PLAYER_UNIT_ATTACKED`；发射站
/// `0x6f242980`——`GetAttacker` 匹配臂 `0x6f248390` 读 `[evt+0x38/+0x3c]`）。
pub const KEY_PLAYER_UNIT_ATTACKED: u32 = 0x80212;
/// 救援事件玩家级键（`0x80213`＝`EVENT_PLAYER_UNIT_RESCUED`；发射站
/// `0x6f2439c0`）。
pub const KEY_PLAYER_UNIT_RESCUED: u32 = 0x80213;
/// 攻击事件单位级键（`0x8023e`＝`EVENT_UNIT_ATTACKED`；发射站 `0x6f65dbb0`
/// 调 `0x6f67b560` 写交互方至 `[evt+0x2c/+0x30]`）。
pub const KEY_UNIT_ATTACKED: u32 = 0x8023e;
/// 救援事件单位级键（`0x8023f`＝`EVENT_UNIT_RESCUED`；发射站 `0x6f65ed20`）。
pub const KEY_UNIT_RESCUED: u32 = 0x8023f;
/// 建造完成玩家级键（`0x8021c`；发射站 `0x6f242c80`——建筑单位为触发单位）。
pub const KEY_PLAYER_UNIT_CONSTRUCT_FINISH: u32 = 0x8021c;
/// 建造完成单位级键（`0x80241`；发射站 `0x6f65df00`）。
pub const KEY_UNIT_CONSTRUCT_FINISH: u32 = 0x80241;

/// 单位交互族（攻击/救援）——两名共读体，仅键集不同（E-0328 增补二 Q1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitInteractionKind {
    /// `GetAttacker`：键 `0x80212`（玩家级）→`0x8023e`（单位级）。
    Attack,
    /// `GetRescuer`：键 `0x80213`（玩家级）→`0x8023f`（单位级）。
    Rescue,
}

impl UnitInteractionKind {
    /// 两键激发序（玩家级先、单位级后——与死亡链 `0x80214→0x80235` 同序法）。
    pub const fn emission_keys(self) -> [u32; 2] {
        match self {
            Self::Attack => [KEY_PLAYER_UNIT_ATTACKED, KEY_UNIT_ATTACKED],
            Self::Rescue => [KEY_PLAYER_UNIT_RESCUED, KEY_UNIT_RESCUED],
        }
    }

    /// 玩家级键（该键窗口把交互方写入 `[evt+0x38/+0x3c]`）。
    pub const fn player_key(self) -> u32 {
        self.emission_keys()[0]
    }
}

/// 发射单键报告（攻击/救援/建造完成三族共用）。
#[derive(Debug, Clone, PartialEq)]
pub struct PayloadKeyReport {
    /// 激发键。
    pub key: u32,
    /// 玩家级键（交互方落 `+0x38/+0x3c`）；false＝单位级（落 `+0x2c/+0x30`）。
    pub player_level: bool,
    /// 在册门短路（`FUN_6f0566d0` 零注册）。
    pub gate_short_circuit: bool,
    /// 源活性门读数（显式输入回显）。
    pub source_valid: bool,
    /// 分发站逐触发器结果（注册序）。
    pub dispatched: Vec<(i32, DispatchOutcome)>,
    /// 动作执行（Fired+eval_passed 弹取）。
    pub action_runs: Vec<(
        u32,
        Result<crate::script_runtime::stream_vm::VmExit, VmError>,
    )>,
}

/// 单位交互事件发射报告（攻击/救援：两键序＝玩家级→单位级）。
#[derive(Debug, Clone, PartialEq)]
pub struct InteractionEmissionReport {
    pub kind: UnitInteractionKind,
    /// 被攻击者／被救者（触发单位＝ctx 槽 0 源）。
    pub target: i32,
    /// 攻击者／救援者（交互方——`GetAttacker`/`GetRescuer` 读回值）。
    pub actor: i32,
    /// 逐键报告。
    pub keys: Vec<PayloadKeyReport>,
}

/// 建造完成发射报告（`0x8021c`→`0x80241`；无交互方对）。
#[derive(Debug, Clone, PartialEq)]
pub struct ConstructEmissionReport {
    /// 建筑单位句柄（触发单位＝ctx 槽 0 源）。
    pub structure: i32,
    /// 逐键报告。
    pub keys: Vec<PayloadKeyReport>,
}

impl TickExecDomain {
    /// 单位死亡事件发射（E-0263 消费，2026-11-17 写码窗 W2 线A——纯消费
    /// 零新 job；档=`docs/evidence/e0263.md`+`e0247.md`）。
    ///
    /// 承伤/死亡链路→世界态记录同步（死亡旗标写方接线——E-0318 R449 沿留②
    /// 消费；E-0318 增补节本窗登记）。
    ///
    /// 输入=承伤管线致死产物
    /// [`crate::world_runtime::attack_chain::DeathProcessReport`]（写面已逐行
    /// journal：`DecayReadyBitSet`⑤＋`DeathFlagsSet`⑥）。引擎语义＝死亡处理器
    /// 对 `[unit+0x5c]` **同 dword 单源 OR 写**（E-0247）；产品双面＝执行链
    /// 显式输入域 `AttackTargetFace.damage.flags_0x5c` 像与脚本可读世界态
    /// `UnitRecord.flags_5c`——同步按 `|=` 保留世界态既有位（全值覆写=
    /// `set_unit_flags_5c` 测试/宿主面非产品语义）。写面单源=
    /// [`crate::world_runtime::attack_chain::DEATH_WRITE_FACE_5C`]；读侧
    /// DEAD=bit8（`flags_5c>>8&1`——E-0318 R444 契约）。引擎序＝写面（⑤⑥）
    /// 先于三键发射（⑦）——宿主先本函数后 [`Self::emit_unit_death`]。
    /// 垂死句柄取自 `report.emission.dying`（u32 承 i32 位型——产品句柄域=
    /// i32：`AttackExecuteInputs`/`AttackTargetFace` 以 u32 承载 i32 句柄
    /// 〔先例 harness `target as u32`〕、世界态记录键=i32——位型回转
    /// `as i32` 非值转换）；句柄无记录→None。
    pub fn apply_death_chain_flags_5c(
        &mut self,
        report: &crate::world_runtime::attack_chain::DeathProcessReport,
    ) -> Option<u32> {
        let unit = report.emission.dying as i32;
        let rec = self.core.units.get_mut(&unit)?;
        rec.flags_5c |= crate::world_runtime::attack_chain::DEATH_WRITE_FACE_5C;
        Some(rec.flags_5c)
    }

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
    /// 走分发站 [`Self::fire_trigger`]（journal `Dispatched`）→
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
            // 分发宿主对象=形状在档〔E-0263 FUN_6f26b980；Z-2§5 压 this〕、
            // 值面未钉→窗内槽 3=Undetermined——读方结构化拒禁静默 0，
            // E-0211 增补Z-2 C12）。
            let saved_slot3 = self.core.ctx_slot3;
            self.core.ctx_slot3 = CtxSlot3::Undetermined;
            self.core.ctx_event_source = Some(unit);
            self.core.ctx_event_key = Some(*key);
            // 击杀源槽（GetKillingUnit 读侧——E-0318 R444 匹配臂契约：发射
            // 侧 killer 对供给，None=无 killer 读侧返 0 非拒）。
            self.core.ctx_event_killer = killer;
            let mut dispatched = Vec::new();
            let mut action_runs = Vec::new();
            for trigger in targets {
                // 分发站→点火（域层 realm：条件函数真求值——槽 2 窗口在内；E-0211
                // 增补Z）→动作环；分发站逐门结果落档在 fire_trigger 内。
                let (outcome, runs) = self.fire_trigger(program, trigger, *key, source_valid);
                action_runs.extend(runs);
                dispatched.push((trigger, outcome));
            }
            // 回收位（FUN_6f2662e0 对应面——窗口收口清）。
            self.core.ctx_slot3 = saved_slot3;
            self.core.ctx_event_source = None;
            self.core.ctx_event_key = None;
            self.core.ctx_event_killer = None;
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
    /// 单位=GetTriggerUnit 族底座）+槽 4 窗（`[evtReg+0x34]=region`＝
    /// `GetTriggeringRegion` 读回源）→`Self::fire_trigger` 逐触发器→
    /// Fired+eval_passed 弹动作→窗口收口清（槽 4 还原）。
    pub fn emit_region_event(
        &mut self,
        program: &CompiledProgram<'_>,
        kind: RegionEventKind,
        region: i32,
        unit: i32,
        filter_eval: &dyn Fn(i32) -> bool,
        source_valid: bool,
    ) -> RegionEmissionReport {
        self.emit_region_event_with_filter(
            program,
            kind,
            region,
            unit,
            source_valid,
            |_, _, filter| filter_eval(filter),
        )
    }

    pub(super) fn emit_script_region_event(
        &mut self,
        program: &CompiledProgram<'_>,
        kind: RegionEventKind,
        region: i32,
        unit: i32,
    ) -> RegionEmissionReport {
        self.emit_region_event_with_filter(
            program,
            kind,
            region,
            unit,
            true,
            |domain, trigger, filter| {
                // E-0263: GetFilterUnit reads slot 7 while the region filter runs.
                domain.core.unit_attrs.ctx_push(CTX_FILTER_SLOT, unit);
                let result = boolexpr::eval_expr(
                    &mut CoreRealm {
                        core: &mut domain.core,
                        globals: &mut domain.globals,
                        program,
                        trigger,
                    },
                    filter,
                );
                domain.core.unit_attrs.ctx_pop(CTX_FILTER_SLOT, true);
                result.is_ok_and(|value| value != 0)
            },
        )
    }

    fn emit_region_event_with_filter(
        &mut self,
        program: &CompiledProgram<'_>,
        kind: RegionEventKind,
        region: i32,
        unit: i32,
        source_valid: bool,
        mut filter_eval: impl FnMut(&mut Self, i32, i32) -> bool,
    ) -> RegionEmissionReport {
        let key = kind.script_key();
        self.core
            .journal_push(TriggerJournalOp::RegionEmitted { key, region, unit });
        let bound: Vec<_> = self
            .core
            .registry
            .registered_for_region(key, region)
            .into_iter()
            .map(|row| (row.trigger, row.filter))
            .collect();
        let region_gate_rejected = self
            .core
            .registry
            .registered_for(key)
            .len()
            .saturating_sub(bound.len());
        let after_filter: Vec<_> = bound
            .iter()
            .filter_map(|&(trigger, filter)| {
                let accepted = match filter {
                    None | Some(0) => true,
                    Some(filter) => filter_eval(self, trigger, filter),
                };
                accepted.then_some(trigger)
            })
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
                bound
                    .iter()
                    .any(|(_, filter)| filter.is_some())
                    .then_some(true)
            },
        });
        let saved = RegionEventContext::enter(&mut self.core, key, region, unit);
        let mut dispatched = Vec::new();
        let mut action_runs = Vec::new();
        for trigger in after_filter {
            // 分发站→点火（域层 realm：条件函数真求值——槽 2 窗口在内；E-0211
            // 增补Z）→动作环；分发站逐门结果落档在 fire_trigger 内。
            let (outcome, runs) = self.fire_trigger(program, trigger, key, source_valid);
            action_runs.extend(runs);
            dispatched.push((trigger, outcome));
        }
        saved.restore(&mut self.core);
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

/// Slots set by the region dispatcher around conditions and actions (E-0263, E-0267).
#[derive(Debug)]
pub(super) struct RegionEventContext {
    slot3: CtxSlot3,
    source: Option<i32>,
    key: Option<u32>,
    region: i32,
    reg_present: bool,
}

impl RegionEventContext {
    pub(super) fn enter(core: &mut TickExecCore, key: u32, region: i32, unit: i32) -> Self {
        let ctx = &mut core.player_trig_geom.triggers.event_ctx;
        Self {
            slot3: std::mem::replace(&mut core.ctx_slot3, CtxSlot3::Undetermined),
            source: core.ctx_event_source.replace(unit),
            key: core.ctx_event_key.replace(key),
            region: std::mem::replace(&mut ctx.triggering_region, region),
            reg_present: std::mem::replace(&mut ctx.event_reg_present, true),
        }
    }

    pub(super) fn restore(self, core: &mut TickExecCore) {
        core.ctx_slot3 = self.slot3;
        core.ctx_event_source = self.source;
        core.ctx_event_key = self.key;
        let ctx = &mut core.player_trig_geom.triggers.event_ctx;
        ctx.triggering_region = self.region;
        ctx.event_reg_present = self.reg_present;
    }
}

impl TickExecDomain {
    /// 物品事件发射（E-0309 I3：`Unit_Emit{Drop,Pickup,UseItem}`——玩家键 wrapper
    /// ＋单位自桶原语；两键序＝[`crate::world_runtime::item::ItemEventKind::emission_keys`]）。
    ///
    /// 每键：journal `ItemFireCore`→在册门（`registered_for` 空＝短路，引擎 gate
    /// `FUN_6f0566d0` 先于借出）→fire 窗口置事件源槽（单位——wrapper
    /// `FUN_6f24d3c0(unit)` 填充）、事件键、被操作物品槽（`GetManipulatedItem`
    /// 读回面）→`Self::fire_trigger` 逐触发器→Fired+eval_passed 弹动作→窗口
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
            // 物品事件窗：槽 3 压栈面在档证据未及（物品线 notify 体未逐）→
            // Undetermined（C12 红线：来源未定禁静默 0）。
            let saved_slot3 = self.core.ctx_slot3;
            self.core.ctx_slot3 = CtxSlot3::Undetermined;
            self.core.ctx_event_source = Some(unit);
            self.core.ctx_event_key = Some(key);
            self.core.ctx_event_item = Some(item);
            let mut dispatched = Vec::new();
            let mut action_runs = Vec::new();
            for trigger in targets {
                // 分发站→点火（域层 realm：条件函数真求值——槽 2 窗口在内；E-0211
                // 增补Z）→动作环；分发站逐门结果落档在 fire_trigger 内。
                let (outcome, runs) = self.fire_trigger(program, trigger, key, source_valid);
                action_runs.extend(runs);
                dispatched.push((trigger, outcome));
            }
            self.core.ctx_slot3 = saved_slot3;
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

impl TickExecDomain {
    /// 单位交互事件发射（E-0328 增补二 Q1 消费——攻击/救援两族，`M6` 读侧的
    /// 数据来源端）。
    ///
    /// 键序＝[`UnitInteractionKind::emission_keys`]（玩家级 `0x80212`/`0x80213`
    /// 先、单位级 `0x8023e`/`0x8023f` 后）。每键：在册门（`FUN_6f0566d0` 零注册
    /// 短路）→ fire 窗口置 ctx 键与源槽（被攻击者/被救者＝`0x6f67c1e0`
    /// `[+0x20/+0x24]` 触发单位面）→ **按层级填载荷对**：
    /// - 玩家级：`0x6f24d3c0` 写触发单位至 `[+0x2c/+0x30]`、`0x6f24d000` 写
    ///   交互方至 `[+0x38/+0x3c]`；
    /// - 单位级：`0x6f67b560` 写交互方至 `[+0x2c/+0x30]`，玩家级对不填
    ///   （零初始化对——`GetAttacker` 在单位级键下不读它）。
    /// →`Self::fire_trigger` 逐触发器→Fired+eval_passed 弹动作→窗口收口
    /// 清（两对一并清）。
    pub fn emit_unit_interaction(
        &mut self,
        program: &CompiledProgram<'_>,
        kind: UnitInteractionKind,
        target: i32,
        actor: i32,
        source_valid: bool,
    ) -> InteractionEmissionReport {
        let mut keys = Vec::new();
        for (idx, key) in kind.emission_keys().into_iter().enumerate() {
            let player_level = idx == 0;
            let targets = self.core.registry.registered_for(key);
            if targets.is_empty() {
                keys.push(PayloadKeyReport {
                    key,
                    player_level,
                    gate_short_circuit: true,
                    source_valid,
                    dispatched: Vec::new(),
                    action_runs: Vec::new(),
                });
                continue;
            }
            // 交互事件窗：槽 3 压栈面在档证据未及 → Undetermined（C12 红线）。
            let saved_slot3 = self.core.ctx_slot3;
            self.core.ctx_slot3 = CtxSlot3::Undetermined;
            self.core.ctx_event_source = Some(target);
            self.core.ctx_event_key = Some(key);
            if player_level {
                self.core.set_event_ctx_agent_2c(target, target);
                self.core.set_event_ctx_agent_38(actor, actor);
            } else {
                self.core.set_event_ctx_agent_2c(actor, actor);
                self.core.clear_event_ctx_agent_38();
            }
            let mut dispatched = Vec::new();
            let mut action_runs = Vec::new();
            for trigger in targets {
                // 分发站→点火（域层 realm：条件函数真求值——槽 2 窗口在内；E-0211
                // 增补Z）→动作环；分发站逐门结果落档在 fire_trigger 内。
                let (outcome, runs) = self.fire_trigger(program, trigger, key, source_valid);
                action_runs.extend(runs);
                dispatched.push((trigger, outcome));
            }
            self.core.ctx_slot3 = saved_slot3;
            self.core.ctx_event_source = None;
            self.core.ctx_event_key = None;
            self.core.clear_event_ctx_agent_pairs();
            keys.push(PayloadKeyReport {
                key,
                player_level,
                gate_short_circuit: false,
                source_valid,
                dispatched,
                action_runs,
            });
        }
        InteractionEmissionReport {
            kind,
            target,
            actor,
            keys,
        }
    }

    /// 建造完成发射（E-0328 增补二 Q1：`0x8021c`（`0x6f242c80`）/`0x80241`
    /// （`0x6f65df00`）两站把**建筑单位**写为触发单位（槽 0）；无交互方对）。
    ///
    /// [`crate::script_runtime::misc_ui_flow_natives`] 的
    /// `GetConstructedStructure` 在本窗口内读 ctx 源槽即可取回建筑句柄。
    pub fn emit_unit_construct_finish(
        &mut self,
        program: &CompiledProgram<'_>,
        structure: i32,
        source_valid: bool,
    ) -> ConstructEmissionReport {
        let mut keys = Vec::new();
        for key in [KEY_PLAYER_UNIT_CONSTRUCT_FINISH, KEY_UNIT_CONSTRUCT_FINISH] {
            let player_level = key == KEY_PLAYER_UNIT_CONSTRUCT_FINISH;
            let targets = self.core.registry.registered_for(key);
            if targets.is_empty() {
                keys.push(PayloadKeyReport {
                    key,
                    player_level,
                    gate_short_circuit: true,
                    source_valid,
                    dispatched: Vec::new(),
                    action_runs: Vec::new(),
                });
                continue;
            }
            // 建造/升级载荷窗：槽 3 压栈面在档证据未及 → Undetermined（C12 红线）。
            let saved_slot3 = self.core.ctx_slot3;
            self.core.ctx_slot3 = CtxSlot3::Undetermined;
            self.core.ctx_event_source = Some(structure);
            self.core.ctx_event_key = Some(key);
            self.core.clear_event_ctx_agent_pairs();
            let mut dispatched = Vec::new();
            let mut action_runs = Vec::new();
            for trigger in targets {
                // 分发站→点火（域层 realm：条件函数真求值——槽 2 窗口在内；E-0211
                // 增补Z）→动作环；分发站逐门结果落档在 fire_trigger 内。
                let (outcome, runs) = self.fire_trigger(program, trigger, key, source_valid);
                action_runs.extend(runs);
                dispatched.push((trigger, outcome));
            }
            self.core.ctx_slot3 = saved_slot3;
            self.core.ctx_event_source = None;
            self.core.ctx_event_key = None;
            keys.push(PayloadKeyReport {
                key,
                player_level,
                gate_short_circuit: false,
                source_valid,
                dispatched,
                action_runs,
            });
        }
        ConstructEmissionReport { structure, keys }
    }
}
