//! Creation position events sourced by a JASS native (E-0250 G, E-0263, E-0267).

use crate::script_runtime::tick_exec::events::RegionEventContext;
use crate::world_runtime::region_detect::{RegionDispatchEvent, RegionEventKind};
use crate::world_runtime::unit_attrs::CTX_FILTER_SLOT;

use super::*;

#[derive(Debug)]
pub(crate) struct RegionFrame {
    name: &'static str,
    unit: i32,
    events: std::vec::IntoIter<(RegionEventKind, RegionDispatchEvent)>,
    current: Option<RegionEvent>,
}

#[derive(Debug)]
struct RegionEvent {
    key: u32,
    region: i32,
    registrations: std::vec::IntoIter<(i32, Option<i32>)>,
    accepted: Vec<(i32, u32)>,
    had_filter: bool,
    rejected: bool,
    filter: Option<(i32, bx::ExprMachine)>,
    fire: Option<(RegionEventContext, FireFrame)>,
}

#[derive(Debug)]
struct RegionActions;

impl FireStation for RegionActions {
    fn name(&self) -> &str {
        "region"
    }

    fn anchor(&self) -> u32 {
        0x6f259f90
    }

    fn run_actions_inline(&self) -> bool {
        true
    }

    fn finish(self: Box<Self>, _: &mut TickExecCore) -> Result<Slot, NativeUnsupported> {
        Ok(Slot { kind: 0, value: 0 })
    }
}

impl RegionFrame {
    pub(super) fn name(&self) -> &str {
        self.name
    }

    pub(super) fn anchor(&self) -> u32 {
        0x6f259f90
    }

    pub(super) fn trigger(&self) -> i32 {
        self.current.as_ref().map_or(0, |event| {
            if let Some((trigger, _)) = event.filter.as_ref() {
                *trigger
            } else {
                event.fire.as_ref().and_then(|(_, fire)| fire.cur).map_or(0, |c| c.0)
            }
        })
    }

    pub(super) fn run(
        &mut self,
        core: &mut TickExecCore,
        mut leaf: Option<&LeafOutcome>,
    ) -> Result<Flow, EvalBlocked> {
        loop {
            let event = match &mut self.current {
                Some(event) => event,
                slot @ None => {
                    let Some((kind, dispatch)) = self.events.next() else {
                        return Ok(Flow::Done(super::super::handle_slot(self.unit)));
                    };
                    let key = kind.script_key();
                    let region = dispatch.region as i32;
                    core.journal_push(TriggerJournalOp::RegionEmitted {
                        key,
                        region,
                        unit: self.unit,
                    });
                    slot.insert(RegionEvent {
                        key,
                        region,
                        registrations: core.registry.registered_for_region(key, region)
                            .into_iter()
                            .map(|row| (row.trigger, row.filter))
                            .collect::<Vec<_>>()
                            .into_iter(),
                        accepted: Vec::new(),
                        had_filter: false,
                        rejected: false,
                        filter: None,
                        fire: None,
                    })
                }
            };
            if event.filter_step(core, self.unit, &mut leaf) {
                return Ok(Flow::Suspended);
            }
            if event.fire.is_none() && !event.accepted.is_empty() {
                core.journal_push(TriggerJournalOp::RegionFireCore {
                    key: event.key,
                    source: self.unit,
                    region: event.region,
                    filter_pass: event.had_filter.then_some(!event.rejected),
                });
                let saved = RegionEventContext::enter(core, event.key, event.region, self.unit);
                let fire = FireFrame::new(Box::new(RegionActions), std::mem::take(&mut event.accepted));
                event.fire = Some((saved, fire));
            }
            if let Some((_, fire)) = &mut event.fire {
                match fire.run(core, leaf.take()) {
                    Ok(Flow::Suspended) => return Ok(Flow::Suspended),
                    Ok(Flow::Done(_)) => {}
                    Err(error) => {
                        self.abandon(core);
                        return Err(error);
                    }
                }
            }
            self.abandon(core);
        }
    }

    pub(super) fn abandon(&mut self, core: &mut TickExecCore) {
        if let Some(event) = self.current.take() {
            if event.filter.is_some() {
                core.unit_attrs.ctx_pop(CTX_FILTER_SLOT, true);
            }
            if let Some((saved, mut fire)) = event.fire {
                fire.abandon(core);
                saved.restore(core);
            }
        }
    }
}

impl RegionEvent {
    /// Evaluate the registration filters in the filter-unit window before event dispatch.
    fn filter_step(
        &mut self,
        core: &mut TickExecCore,
        unit: i32,
        leaf: &mut Option<&LeafOutcome>,
    ) -> bool {
        loop {
            let (trigger, machine) = match &mut self.filter {
                Some(filter) => filter,
                slot @ None => {
                    let Some((trigger, filter)) = self.registrations.next() else {
                        return false;
                    };
                    let Some(filter) = filter.filter(|&filter| filter != 0) else {
                        self.had_filter |= filter.is_some();
                        self.accepted.push((trigger, self.key));
                        continue;
                    };
                    self.had_filter = true;
                    core.unit_attrs.ctx_push(CTX_FILTER_SLOT, unit);
                    slot.insert((trigger, bx::ExprMachine::new(filter)))
                }
            };
            let mut realm = ArmRealm::new(core, *trigger);
            let step = match leaf.take() {
                Some(leaf) => machine.resume(&mut realm, leaf),
                None => machine.step(&mut realm),
            };
            match step {
                Ok(Step::Suspended) => return true,
                Ok(Step::Done(value)) if value != 0 => self.accepted.push((*trigger, self.key)),
                _ => self.rejected = true,
            }
            core.unit_attrs.ctx_pop(CTX_FILTER_SLOT, true);
            self.filter = None;
        }
    }
}

impl TickExecCore {
    pub(in crate::script_runtime::tick_exec::native) fn finish_created_unit(
        &mut self,
        name: &'static str,
        unit: i32,
    ) -> Result<Slot, NativeUnsupported> {
        if !self.vm_attended() || unit == 0 {
            return Ok(super::super::handle_slot(unit));
        }
        self.nested_start(ArmFrame::Region(Box::new(RegionFrame {
            name,
            unit,
            events: self.initial_region_events(unit),
            current: None,
        })))
    }
}
