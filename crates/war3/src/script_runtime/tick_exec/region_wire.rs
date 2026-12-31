//! 区域检测结果 → enter/leave 事件 → trigger 执行域接线（E-0267 消费；纯消费
//! 零新取证，2026-12-11 REGION-EVENT-W 写码窗）。
//!
//! **证据锚**（`docs/evidence/e0267.md` §4/§5/§6；摘要
//! `evidence/summaries/r3b-region_master.txt`；E-0231 增补 WS16/WS18 的格域与
//! `'lga+'` 闭环命中即引）：
//! - 检测站 `FUN_6f11c150`（§4）逐跨格产出双道记录——leave 道 tag
//!   `0x6370266c` 遍历旧格剩项、enter 道 tag `0x63702665` 遍历新格剩项，**每项
//!   `[entry+0x30]宿主->vt+0x20（槽8）(&record)`**；
//! - 槽8=`FUN_6f03a3b0` 4CC 白名单转发（15 tag；未命中记录丢弃）→命中则
//!   `[host+0x54]->vt+0x18（槽6）`；
//! - 槽6=`FUN_6f042c20` 标签路由（仅 `0x63702665`/`0x6370266c` 两臂，其余
//!   tag 无动作）→`FUN_6f0425e0`/`FUN_6f042630` 派发（provider 链门
//!   `[comp+0xc]→[[+0x30]]≠0`→source→静态单例 `{键,source,ECX=region}`）→
//!   region 槽5 桶走查→…→`CScriptEvent{0x80205/0x80206}`→trigger（§4）；
//! - 下游火面=本域 [`TickExecDomain::emit_region_event`]（region 绑定门
//!   `[reg+0x34]`＋filter 门 `[reg+0x38]`→分发站→动作环；E-0263 §3）。
//!
//! **接线形**：原版两段是**同一次同步调用链**（位置更新→检测站→逐记录虚调→
//! 派发→region 树→pending→drain→trigger），故产品侧单入口
//! [`TickExecDomain::region_detect_step`]＝检测站＋接线一次做完；
//! [`TickExecDomain::wire_region_detect`] 供已有报告（如跨多个调用点复用的
//! 检测结果）单独接线。道序＝引擎序：**leave 道在前、enter 道在后**，道内按
//! 格条目链序。
//!
//! **未闭边界（结构化，不猜不吞）**：
//! - provider 链门 `[comp+0xc]→[[+0x30]]≠0` 体未逐句（E-0267 §4 门形在档）→
//!   [`RegionWireGates::provider_chain_bound`] 显式输入；source 取
//!   [`PosCompDetect::owner_unit`]（provider 链解析结果的模型承载）；
//! - `[host+0x54]` 目标持有形态=E-0267 未决⑥→[`ProximityMap::bind_region`]
//!   显式绑定；未绑定/region=0＝零转发（[`RegionWireSkip::TargetUnbound`]）；
//! - 白名单 15 tag 中仅 enter/leave 两 tag 有路由臂（路由体两臂 asm 直证）→
//!   其余 13 tag 记录**过白名单但不产事件**（[`RegionWireSkip::Routeless`]，
//!   非丢弃口径猜测）；
//! - filter 门评价体=`[reg+0x38]` boolexpr 求值（VM 调用面=E-0211 增补P② 结构化
//!   停域）→ [`RegionWireGates::filter_eval`] 显式供给；
//! - 新格坐标量化体未档（E-0269 未决④邻域）→ [`TickExecDomain::
//!   region_detect_step`] 的 `new_cell` 仍为调用方显式输入（本刀不自行量化）。

use crate::script_runtime::boot::CompiledProgram;
use crate::world_runtime::player_trig_geom::geom_region::world_to_region_cell;
use crate::world_runtime::region_detect::{
    detect_cell_change, obj_flags, region_dispatch, region_route, tag_filter_relay, DetectRecord,
    DetectReport, PosCompDetect, ProximityMap, RegionDispatchEvent, RegionEventKind, RelayOutcome,
};

use super::events::RegionEmissionReport;
use super::{TickExecCore, TickExecDomain};

/// 一条记录未走到火面的原因（引擎侧静默面的产品显式化——不伪造事件）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionWireSkip {
    /// 4CC 白名单未命中（`FUN_6f03a3b0` 记录丢弃——零转发零事件）。
    NotWhitelisted,
    /// 宿主无 region 绑定（`[host+0x54]` 空/未给——零转发；未决⑥显式面）。
    TargetUnbound,
    /// 白名单命中但路由体两臂未含该 tag（`FUN_6f042c20` 其余 tag 无动作）。
    Routeless,
    /// provider 链门败（`[comp+0xc]→[[+0x30]]==0`——派发体零动作，无 source）。
    ProviderChainDown,
}

/// 一条记录的接线全迹（逐门读数＋可选火面报告）。
#[derive(Debug, Clone, PartialEq)]
pub struct RegionWireDelivery {
    /// 检测站产出的记录（含调用点接收方 [`DetectRecord::host`]）。
    pub record: DetectRecord,
    /// 宿主 `[+0x54]` 目标读数（None=未绑定/region=0）。
    pub region: Option<i32>,
    /// 路由臂（仅 enter/leave 两 tag 有值）。
    pub route: Option<RegionEventKind>,
    /// 派发体产出（静态单例填充面；门过时 Some）。
    pub dispatch: Option<RegionDispatchEvent>,
    /// 火面报告（region 绑定门/filter 门/分发站/动作环；派发后必 Some——
    /// 零注册行也在报告中以 `gate_short_circuit` 承载）。
    pub fire: Option<RegionEmissionReport>,
    /// 未走到火面的原因（火面 Some 时恒 None）。
    pub skip: Option<RegionWireSkip>,
}

/// 一次检测报告接线汇总（`deliveries` 序＝引擎道序：leave 道在前、enter 道后）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RegionWireReport {
    /// 逐记录处置。
    pub deliveries: Vec<RegionWireDelivery>,
}

impl RegionWireReport {
    /// 实际进入火面的条数。
    pub fn fire_count(&self) -> usize {
        self.deliveries.iter().filter(|d| d.fire.is_some()).count()
    }

    /// 指定跳过原因的条数。
    pub fn skip_count(&self, skip: RegionWireSkip) -> usize {
        self.deliveries
            .iter()
            .filter(|d| d.skip == Some(skip))
            .count()
    }

    /// 火面报告逐条（按道序）——调用方对账 actions/journal 用。
    pub fn fires(&self) -> impl Iterator<Item = &RegionEmissionReport> {
        self.deliveries.iter().filter_map(|d| d.fire.as_ref())
    }
}

/// 检测站＋接线的单入口产出（`detect`＝检测站报告；`wire`＝事件侧全迹）。
#[derive(Debug, Clone, PartialEq)]
pub struct RegionCellReport {
    /// 检测站报告（`FUN_6f11c150`；含记录栈/双代标/三旗门计数）。
    pub detect: DetectReport,
    /// 接线报告。
    pub wire: RegionWireReport,
}

/// 接线门输入（引擎读数=显式输入；各字段注即证据边界）。
#[derive(Clone, Copy)]
pub struct RegionWireGates<'a> {
    /// provider 链门 `[comp+0xc]→[[+0x30]]≠0`（`FUN_6f0425e0`/`2630` 门；
    /// 链形在档、体未逐句=显式）。
    pub provider_chain_bound: bool,
    /// 源活性门读数（`FUN_6f25bc60` vt+0x1c——显式输入）。
    pub source_valid: bool,
    /// filter 门评价体（`[reg+0x38]` 句柄→boolexpr 评价；零句柄行免检）。
    pub filter_eval: &'a dyn Fn(i32) -> bool,
}

/// 宿主供给的单个位置组件。`detect.owner_unit` 是位置读穿与事件源共用的脚本句柄。
pub struct RegionTrackedUnit {
    pub component_id: u32,
    pub detect: PosCompDetect,
    /// `RegionWireGates::provider_chain_bound` 的组件读数。
    pub provider_chain_bound: bool,
    /// `RegionWireGates::source_valid` 的源活性读数。
    pub source_valid: bool,
}

/// 世界帧的区域检测输入。宿主随局维护空间索引、区域绑定和组件现行格。
pub struct RegionPositionTracking<'a> {
    pub map: &'a mut ProximityMap,
    /// 每组件一项，按宿主提供的顺序处理。
    pub units: &'a mut [RegionTrackedUnit],
    /// 将读穿的世界坐标换为检测站的格坐标。
    pub world_to_cell: &'a dyn Fn([f32; 2]) -> (i32, i32),
    /// 根据脚本单位句柄和过滤器句柄，供给已登记过滤器的求值结果。
    pub filter_eval: &'a dyn Fn(i32, i32) -> bool,
    /// 每次有效世界位置变化追加一项，同格位移也有报告。
    pub reports: &'a mut Vec<RegionPositionReport>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RegionPositionReport {
    pub unit: i32,
    pub previous_position: [f32; 2],
    pub position: [f32; 2],
    pub cell: RegionCellReport,
}

impl TickExecCore {
    /// Creation tail position notification (E-0250: 6f66d950 writes with notify=1).
    pub(super) fn initial_region_events(
        &self,
        unit: i32,
    ) -> std::vec::IntoIter<(RegionEventKind, RegionDispatchEvent)> {
        let Some([x, y]) = self.unit_position(unit) else {
            return Vec::new().into_iter();
        };
        self.script_region_events(unit, None, [x, y])
    }

    fn script_region_events(
        &self,
        unit: i32,
        previous: Option<[f32; 2]>,
        position: [f32; 2],
    ) -> std::vec::IntoIter<(RegionEventKind, RegionDispatchEvent)> {
        let domain = self.terrain_widget.terrain.domain();
        let to_cell = |[x, y]: [f32; 2]| world_to_region_cell(x, y, domain.min_x, domain.min_y);
        let old_cell = previous.map(to_cell);
        let cell = to_cell(position);
        if old_cell == Some(cell) {
            return Vec::new().into_iter();
        }

        let mut map = ProximityMap::new();
        // Both cells use the same region handle so the detector can cancel overlaps.
        for (&region, record) in &self.player_trig_geom.geom.regions {
            if record.destroy_requested {
                continue;
            }
            let host = region as u32;
            for cell in old_cell.into_iter().chain([cell]) {
                if record.cells.contains(&cell) {
                    map.attach(cell, host, obj_flags::NOTIFIABLE | obj_flags::ENTER_BIT);
                    map.bind_region(host, region);
                }
            }
        }
        let mut component = PosCompDetect {
            gate_a8: 1,
            cell: old_cell,
            owner_unit: unit,
        };
        let report = detect_cell_change(&mut map, &mut component, unit as u32, cell);
        region_deliveries(&map, &component, &report, true)
            .filter_map(|delivery| Some((delivery.route?, delivery.dispatch?)))
            .collect::<Vec<_>>()
            .into_iter()
    }
}

impl TickExecDomain {
    pub(crate) fn advance_script_region_positions(
        &mut self,
        program: &CompiledProgram<'_>,
        units: impl Iterator<Item = i32>,
        advance: impl FnOnce(),
    ) {
        let previous: Vec<_> = units
            .filter_map(|unit| Some((unit, self.core.unit_position(unit)?)))
            .collect();
        advance();
        let updates: Vec<_> = previous
            .into_iter()
            .filter_map(|(unit, previous)| {
                let position = self.core.unit_position(unit)?;
                (previous != position).then_some((unit, previous, position))
            })
            .collect();
        for (unit, previous, position) in updates {
            if self.core.units().get(&unit).is_none_or(|record| record.removed) {
                continue;
            }
            for (kind, event) in self.core.script_region_events(unit, Some(previous), position) {
                self.emit_script_region_event(program, kind, event.region as i32, event.source_unit);
            }
        }
    }

    pub(super) fn notify_initial_region_position(
        &mut self,
        program: &CompiledProgram<'_>,
        unit: i32,
    ) {
        for (kind, event) in self.core.initial_region_events(unit) {
            self.emit_script_region_event(program, kind, event.region as i32, event.source_unit);
        }
    }

    /// 围绕一次行走推进读取位置，运动借用结束后同步执行区域动作。
    pub(crate) fn advance_region_positions(
        &mut self,
        program: &CompiledProgram<'_>,
        tracking: RegionPositionTracking<'_>,
        advance: impl FnOnce(),
    ) {
        let previous: Vec<_> = tracking
            .units
            .iter()
            .map(|unit| self.core.unit_position(unit.detect.owner_unit))
            .collect();
        advance();
        // 先读取本批位置，避免前一个组件的脚本动作改变后一个组件的运动读数。
        let updates: Vec<_> = tracking
            .units
            .iter_mut()
            .zip(previous)
            .filter_map(|(unit, previous)| {
                let previous = previous?;
                let position = self.core.unit_position(unit.detect.owner_unit)?;
                (previous != position).then_some((unit, previous, position))
            })
            .collect();
        for (unit, previous_position, position) in updates {
            let source = unit.detect.owner_unit;
            let cell = self.region_detect_step(
                program,
                tracking.map,
                &mut unit.detect,
                unit.component_id,
                (tracking.world_to_cell)(position),
                RegionWireGates {
                    provider_chain_bound: unit.provider_chain_bound,
                    source_valid: unit.source_valid,
                    filter_eval: &|filter| (tracking.filter_eval)(source, filter),
                },
            );
            tracking.reports.push(RegionPositionReport {
                unit: source,
                previous_position,
                position,
                cell,
            });
        }
    }

    /// 区域检测报告接线（E-0267 §4 逐记录虚调链＋§3 下游火面）。
    ///
    /// 逐记录序＝引擎道序（leave 道在前、enter 道在后；道内条目链序）：
    /// ① 槽8 白名单转发（[`tag_filter_relay`]：`[record+8]` 过 15 tag 表；
    /// 目标面=`[host+0x54]` 是否绑定）；② 槽6 标签路由（[`region_route`]）；
    /// ③ 派发体（[`region_dispatch`]：provider 链门→source→静态单例
    /// `{键,source,region}`）；④ 火面 [`Self::emit_region_event`]（region 绑定门
    /// `[reg+0x34]`＋filter 门 `[reg+0x38]`→分发站→动作环，journal 逐边）。
    ///
    /// 每门失败＝该记录零事件（[`RegionWireSkip`] 显式承载），不伪造、不吞。
    pub fn wire_region_detect(
        &mut self,
        program: &CompiledProgram<'_>,
        mgr: &ProximityMap,
        comp: &PosCompDetect,
        report: &DetectReport,
        gates: RegionWireGates<'_>,
    ) -> RegionWireReport {
        self.deliver_region_records(
            mgr,
            comp,
            report,
            gates.provider_chain_bound,
            |domain, kind, event| {
                domain.emit_region_event(
                    program,
                    kind,
                    event.region as i32,
                    event.source_unit,
                    gates.filter_eval,
                    gates.source_valid,
                )
            },
        )
    }

    fn deliver_region_records(
        &mut self,
        mgr: &ProximityMap,
        comp: &PosCompDetect,
        report: &DetectReport,
        provider_chain_bound: bool,
        mut emit: impl FnMut(&mut Self, RegionEventKind, RegionDispatchEvent) -> RegionEmissionReport,
    ) -> RegionWireReport {
        let deliveries = region_deliveries(mgr, comp, report, provider_chain_bound)
            .map(|mut delivery| {
                if let (Some(kind), Some(event)) = (delivery.route, delivery.dispatch) {
                    delivery.fire = Some(emit(self, kind, event));
                }
                delivery
            })
            .collect();
        RegionWireReport { deliveries }
    }

    /// 区域检测单步（位置更新路径调用形：检测站＋接线一次做完）。
    ///
    /// 序＝原版同步链：`FUN_6f11c150`（门/格比较/记录栈/新旧格条目/双代标/
    /// 三旗门/双道）→ 逐记录虚调链 → region 树 → drain → trigger。
    /// `new_cell`＝格坐标（量化体未档=E-0269 未决④邻域→显式输入）；
    /// `mgr`/`comp` 由世界侧持有（本条位置组件的检测态与共享空间索引）。
    ///
    /// 返回 `detect`＝检测站全报告（记录栈满拒＝零双道，`wire` 随空），
    /// `wire`＝事件侧全迹。
    pub fn region_detect_step(
        &mut self,
        program: &CompiledProgram<'_>,
        mgr: &mut ProximityMap,
        comp: &mut PosCompDetect,
        comp_id: u32,
        new_cell: (i32, i32),
        gates: RegionWireGates<'_>,
    ) -> RegionCellReport {
        let detect = detect_cell_change(mgr, comp, comp_id, new_cell);
        let wire = self.wire_region_detect(program, mgr, comp, &detect, gates);
        RegionCellReport { detect, wire }
    }
}

fn region_deliveries<'a>(
    mgr: &'a ProximityMap,
    comp: &'a PosCompDetect,
    report: &'a DetectReport,
    provider_chain_bound: bool,
) -> impl Iterator<Item = RegionWireDelivery> + 'a {
    report.leave.iter().chain(&report.enter).map(move |record| {
            let region = mgr.host_region(record.host);
            let mut delivery = RegionWireDelivery {
                record: *record,
                region,
                route: None,
                dispatch: None,
                fire: None,
                skip: None,
            };
            // ① 槽8 白名单（FUN_6f03a3b0）：未命中＝记录丢弃。
            if let RelayOutcome::NotWhitelisted(_) = tag_filter_relay(record, region.is_some()) {
                delivery.skip = Some(RegionWireSkip::NotWhitelisted);
                return delivery;
            }
            // 目标面 `[host+0x54]` 空→零转发（未决⑥ 显式绑定）。
            let Some(region) = region else {
                delivery.skip = Some(RegionWireSkip::TargetUnbound);
                return delivery;
            };
            // ② 槽6 路由（FUN_6f042c20 两臂）。
            let Some(kind) = region_route(record.tag) else {
                delivery.skip = Some(RegionWireSkip::Routeless);
                return delivery;
            };
            delivery.route = Some(kind);
            // ③ 派发体（FUN_6f0425e0/2630）：provider 链门→source→静态单例。
            let Some(ev) = region_dispatch(kind, region as u32, comp, provider_chain_bound) else {
                delivery.skip = Some(RegionWireSkip::ProviderChainDown);
                return delivery;
            };
            delivery.dispatch = Some(ev);
        delivery
    })
}
