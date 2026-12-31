//! E-0267 §4/§6：自建地图脚本、普通单位和区域，使用 Booty Bay 会话底座。

use super::{entity_at, extract_map, open_db, open_overlay, WireHost, FRAME_MS};
use war3::jass::EXIT_COMPLETED;
use war3::script_runtime::boot::RunOutcome;
use war3::script_runtime::tick_exec::{
    RegionEmissionReport, RegionPositionReport, RegionPositionTracking, RegionTrackedUnit,
};
use war3::script_runtime::trigger_events::{DispatchOutcome, KEY_ENTER_REGION, KEY_LEAVE_REGION};
use war3::tick_runtime::WorldTickHost;
use war3::world_entry::WorldEntryChain;
use war3::world_runtime::player_trig_geom::world_to_region_cell;
use war3::world_runtime::region_detect::{obj_flags, PosCompDetect, ProximityMap};

const START: [f32; 2] = [-4092.0, 16.0];

const SCRIPT: &str = r#"
globals
    region rw_a = null
    region rw_b = null
    region rw_invalid = null
    region rw_filtered = null
    filterfunc rw_filter = null
    integer rw_trace = 0
    unit rw_seen_unit = null
    region rw_seen_region = null
    real rw_seen_x = 0.0
    unit rw_unit = null
endglobals

function rw_walk takes nothing returns nothing
    local real target = -3888.0
    if rw_trace == 0 then
        set target = -4048.0
    elseif rw_trace == 1 then
        set target = -3984.0
    elseif rw_trace == 121 then
        set target = -3952.0
    endif
    if not IssuePointOrder(rw_unit, "move", target, 16.0) then
        set rw_trace = -1
    endif
endfunction

function rw_read takes nothing returns nothing
    set rw_seen_unit = GetTriggerUnit()
    set rw_seen_region = GetTriggeringRegion()
    set rw_seen_x = GetUnitX(rw_seen_unit)
endfunction

function rw_enter takes nothing returns nothing
    set rw_trace = 10 * rw_trace + 1
    call rw_read()
endfunction

function rw_leave takes nothing returns nothing
    set rw_trace = 10 * rw_trace + 2
    call rw_read()
endfunction

function rw_reject takes nothing returns boolean
    return GetFilterUnit() == null
endfunction

function main takes nothing returns nothing
    local trigger entered = CreateTrigger()
    local trigger left = CreateTrigger()
    call TriggerAddAction(entered, function rw_enter)
    call TriggerAddAction(left, function rw_leave)
    set rw_unit = CreateUnit(Player(0), 'hpea', -4092.0, 16.0, 0.0)
    set rw_a = CreateRegion()
    set rw_b = CreateRegion()
    set rw_invalid = CreateRegion()
    set rw_filtered = CreateRegion()
    call RegionAddCell(rw_a, -4060.0, 16.0)
    call RegionAddCell(rw_a, -4028.0, 16.0)
    call RegionAddCell(rw_b, -3996.0, 16.0)
    call RegionAddCell(rw_invalid, -3932.0, 16.0)
    call RegionAddCell(rw_filtered, -3900.0, 16.0)
    set rw_filter = Filter(function rw_reject)
    call TriggerRegisterEnterRegion(entered, rw_a, null)
    call TriggerRegisterEnterRegion(entered, rw_b, null)
    call TriggerRegisterEnterRegion(entered, rw_invalid, null)
    call TriggerRegisterEnterRegion(entered, rw_filtered, rw_filter)
    call TriggerRegisterLeaveRegion(left, rw_a, null)
    call TriggerRegisterLeaveRegion(left, rw_b, null)
endfunction
"#;

struct RegionHost<'a> {
    timestamp: i32,
    map: ProximityMap,
    units: [RegionTrackedUnit; 1],
    world_to_cell: &'a dyn Fn([f32; 2]) -> (i32, i32),
    filter_eval: &'a dyn Fn(i32, i32) -> bool,
    reports: Vec<RegionPositionReport>,
}

impl WorldTickHost for RegionHost<'_> {
    fn cgameui_present(&mut self) -> bool {
        true
    }
    fn cgameui_258_zero(&mut self) -> bool {
        true
    }
    fn timer_batch_gate_3c(&mut self) -> bool {
        true
    }
    fn region_position_tracking(&mut self) -> Option<RegionPositionTracking<'_>> {
        Some(RegionPositionTracking {
            map: &mut self.map,
            units: &mut self.units,
            world_to_cell: self.world_to_cell,
            filter_eval: self.filter_eval,
            reports: &mut self.reports,
        })
    }
}

impl RegionHost<'_> {
    fn frame(&mut self, chain: &mut WorldEntryChain, entity: u32) {
        self.timestamp += FRAME_MS;
        let timestamp = self.timestamp;
        let before = chain.unit_position(entity).unwrap();
        let count = self.reports.len();
        chain.frame(self, timestamp).expect("世界帧");
        let after = chain.unit_position(entity).unwrap();
        let updates = &self.reports[count..];
        if before == after {
            assert!(updates.is_empty());
        } else {
            assert_eq!(updates.len(), 1);
            assert_eq!(updates[0].previous_position, before);
            assert_eq!(updates[0].position, after);
        }
    }

    fn walk_to(
        &mut self,
        chain: &mut WorldEntryChain,
        entity: u32,
        x: f32,
    ) -> Vec<RegionPositionReport> {
        assert!(chain.unit_walk_mut().issue_move(entity, [x, START[1]]));
        for _ in 0..80 {
            self.frame(chain, entity);
            if chain.unit_walk_ref().arrived_frame(entity).is_some() {
                assert!(!self.reports.is_empty(), "应有实际位移");
                return std::mem::take(&mut self.reports);
            }
        }
        panic!("未到达 {x}，位置为 {:?}", chain.unit_position(entity));
    }
}

fn global(chain: &mut WorldEntryChain, name: &str) -> i32 {
    chain.script_exec_mut().unwrap().global(name).unwrap().value
}

fn fires(updates: &[RegionPositionReport]) -> Vec<&RegionEmissionReport> {
    updates
        .iter()
        .flat_map(|row| row.cell.wire.fires())
        .collect()
}

#[test]
fn ordinary_walk_drives_region_events_and_script_actions() {
    let map =
        extract_map("war3.mpq", "(2)BootyBay.w3m", "region_position").expect("Booty Bay 底座");
    let mut startup = WireHost {
        paused_04c: false,
        now_sec: 0.0,
    };
    let mut chain = open_overlay(&mut startup, &map, &open_db(), SCRIPT);
    std::fs::remove_file(map).unwrap();
    let run = chain.script_run_named("main", true);
    assert!(
        matches!(run, Some(RunOutcome::Ran { result: Ok(ref exit), .. }) if exit.code == EXIT_COMPLETED),
        "{run:?}"
    );
    let (entity, unit) = entity_at(&mut chain, START[0], START[1]).unwrap();
    let entity = entity.get();
    // 合成行走输入：到达半径为 4 世界单位，使停点落在所选格中。
    chain.unit_walk_mut().set_radius(entity, 0.125);
    let [a, b, invalid, filtered] =
        ["rw_a", "rw_b", "rw_invalid", "rw_filtered"].map(|name| global(&mut chain, name));
    let filter = global(&mut chain, "rw_filter");
    assert_ne!(filter, 0);

    let core = &chain.script_exec_mut().unwrap().core;
    let domain = core.terrain_widget().terrain.domain();
    let world_to_cell = |[x, y]: [f32; 2]| world_to_region_cell(x, y, domain.min_x, domain.min_y);
    let outside = world_to_cell(START);
    let geom = &core.player_trig_geom().geom;
    let mut spatial = ProximityMap::new();
    for (i, (region, cols)) in [(a, 1..=2), (b, 3..=3), (invalid, 5..=5), (filtered, 6..=6)]
        .into_iter()
        .enumerate()
    {
        let host = i as u32 + 1;
        let cells: Vec<_> = cols.map(|col| (outside.0 + col, outside.1)).collect();
        assert!(geom.regions[&region]
            .cells
            .iter()
            .copied()
            .eq(cells.iter().copied()));
        for cell in cells {
            spatial.attach(cell, host, obj_flags::NOTIFIABLE | obj_flags::ENTER_BIT);
        }
        spatial.bind_region(host, region);
    }
    let filter_calls = std::cell::Cell::new(0);
    let reject_filter = |source, handle| {
        assert_eq!((source, handle), (unit, filter));
        filter_calls.set(filter_calls.get() + 1);
        false
    };
    let mut host = RegionHost {
        timestamp: 0,
        map: spatial,
        units: [RegionTrackedUnit {
            component_id: 0x17,
            detect: PosCompDetect {
                gate_a8: 1,
                cell: Some(outside),
                owner_unit: unit,
            },
            provider_chain_bound: true,
            source_valid: true,
        }],
        world_to_cell: &world_to_cell,
        filter_eval: &reject_filter,
        reports: Vec::new(),
    };

    let into_a = host.walk_to(&mut chain, entity, -4048.0);
    let same_cell = &into_a[0];
    assert_eq!(same_cell.unit, unit);
    assert_eq!(same_cell.cell.detect.new_cell, Some(outside));
    assert!(!same_cell.cell.detect.record_pushed);
    assert!(same_cell.cell.wire.deliveries.is_empty());
    let entries = fires(&into_a);
    assert_eq!(entries.len(), 1, "最后一步 {:?}", into_a.last());
    let enter = entries[0];
    assert_eq!(
        (enter.key, enter.region, enter.unit),
        (KEY_ENTER_REGION, a, unit)
    );
    assert_eq!(enter.report.action_runs.len(), 1);
    assert_eq!(global(&mut chain, "rw_trace"), 1);
    assert_eq!(global(&mut chain, "rw_seen_unit"), unit);
    assert_eq!(global(&mut chain, "rw_seen_region"), a);
    let entered_at = into_a
        .iter()
        .find(|row| row.cell.wire.fire_count() == 1)
        .unwrap()
        .position[0];
    assert_eq!(global(&mut chain, "rw_seen_x") as u32, entered_at.to_bits());

    for _ in 0..4 {
        host.frame(&mut chain, entity);
    }
    assert!(host.reports.is_empty(), "停留期间没有位移或重复事件");
    assert_eq!(global(&mut chain, "rw_trace"), 1);

    let into_b = host.walk_to(&mut chain, entity, -3984.0);
    assert!(into_b
        .iter()
        .any(|row| row.cell.detect.deduped == 1 && row.cell.wire.deliveries.is_empty()));
    let crossed = into_b
        .iter()
        .find(|row| row.cell.wire.fire_count() == 2)
        .unwrap();
    assert_eq!(fires(&into_b).len(), 2);
    assert_eq!(
        crossed
            .cell
            .wire
            .fires()
            .map(|fire| (fire.key, fire.region, fire.report.action_runs.len()))
            .collect::<Vec<_>>(),
        [(KEY_LEAVE_REGION, a, 1), (KEY_ENTER_REGION, b, 1)]
    );
    assert_eq!(global(&mut chain, "rw_trace"), 121);
    assert_eq!(global(&mut chain, "rw_seen_region"), b);

    let out = host.walk_to(&mut chain, entity, -3952.0);
    let exits = fires(&out);
    assert_eq!(exits.len(), 1);
    assert_eq!(
        (
            exits[0].key,
            exits[0].region,
            exits[0].report.action_runs.len()
        ),
        (KEY_LEAVE_REGION, b, 1)
    );
    assert_eq!(global(&mut chain, "rw_trace"), 1212);

    host.units[0].source_valid = false;
    let into_invalid = host.walk_to(&mut chain, entity, -3920.0);
    let invalid_fires = fires(&into_invalid);
    assert_eq!(invalid_fires.len(), 1);
    let denied = invalid_fires[0];
    assert_eq!(
        (denied.key, denied.region, denied.unit),
        (KEY_ENTER_REGION, invalid, unit)
    );
    assert!(matches!(
        denied.report.dispatched.as_slice(),
        [(_, DispatchOutcome::SourceInvalid)]
    ));
    assert!(denied.report.action_runs.is_empty());

    host.units[0].source_valid = true;
    let into_filtered = host.walk_to(&mut chain, entity, -3888.0);
    let filtered_fires = fires(&into_filtered);
    let [leave, rejected] = filtered_fires.as_slice() else {
        panic!("{filtered_fires:?}")
    };
    assert_eq!((leave.key, leave.region), (KEY_LEAVE_REGION, invalid));
    assert!(leave.report.action_runs.is_empty());
    assert_eq!(
        (rejected.key, rejected.region, rejected.unit),
        (KEY_ENTER_REGION, filtered, unit)
    );
    assert_eq!(rejected.report.filter_gate_rejected, 1);
    assert!(rejected.report.gate_short_circuit);
    assert!(rejected.report.dispatched.is_empty() && rejected.report.action_runs.is_empty());
    assert_eq!(filter_calls.get(), 1);
    assert_eq!(global(&mut chain, "rw_trace"), 1212);
}

#[test]
fn ordinary_walk_uses_script_regions_without_host_tracking() {
    let map = extract_map("war3.mpq", "(2)BootyBay.w3m", "script_region_position")
        .expect("Booty Bay 底座");
    let mut host = WireHost {
        paused_04c: false,
        now_sec: 0.0,
    };
    let mut chain = open_overlay(&mut host, &map, &open_db(), SCRIPT);
    std::fs::remove_file(map).unwrap();
    let run = chain.script_run_named("main", true);
    assert!(matches!(run, Some(RunOutcome::Ran { result: Ok(ref exit), .. }) if exit.code == EXIT_COMPLETED), "{run:?}");
    let (entity, unit) = entity_at(&mut chain, START[0], START[1]).unwrap();
    let entity = entity.get();
    chain.unit_walk_mut().set_radius(entity, 0.125);

    let mut timestamp = 0;
    for (index, (trace, region)) in [(1, "rw_a"), (121, "rw_b"), (1212, "rw_b"), (12121, "rw_invalid")]
        .into_iter().enumerate()
    {
        let run = chain.script_run_named("rw_walk", false);
        assert!(matches!(run, Some(RunOutcome::Ran { result: Ok(ref exit), .. }) if exit.code == EXIT_COMPLETED), "{run:?}");
        for _ in 0..80 {
            timestamp += FRAME_MS;
            chain.frame(&mut host, timestamp).expect("世界帧");
            let walk = chain.unit_walk_ref();
            if walk.totals().orders == index as u32 + 1 && walk.arrived_frame(entity).is_some() {
                break;
            }
        }
        assert_eq!(chain.unit_walk_ref().totals().orders, index as u32 + 1);
        assert!(chain.unit_walk_ref().arrived_frame(entity).is_some());
        assert_eq!(global(&mut chain, "rw_trace"), trace);
        assert_eq!(global(&mut chain, "rw_seen_unit"), unit);
        assert_eq!(global(&mut chain, "rw_seen_region"), global(&mut chain, region));
    }
}
