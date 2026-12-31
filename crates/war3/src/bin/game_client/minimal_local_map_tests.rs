//! Synthetic two-slot map exercising the ordinary local LOOP handshake.
//! The MPQ writer is test-only; its wire shape follows game_session_e0212.

use std::path::{Path, PathBuf};

use war3::mapload::{parse_w3i_info, W3I_SEGMENTS_FULL};
use war3::mpq::{crypt::CryptTable, TableKey};

use super::super::super::local_match::LocalMatchLoading;
use super::*;

const SCRIPT: &str = "globals
integer fixtureStage = 0
unit fixtureFootman = null
boolean fixtureBlocked = false
boolean fixtureNeighborBlocked = true
boolean fixtureOutsideBlocked = false
boolean fixtureLastCellBlocked = true
boolean fixtureBlockedAfterSet = true
boolean fixtureFlyBlockedAfterSet = false
boolean fixtureBlighted = false
boolean fixtureBlightWritten = false
endglobals
function config takes nothing returns nothing
set fixtureStage = 1
endfunction
function main takes nothing returns nothing
set fixtureBlocked = IsTerrainPathable(1520.0, 944.0, PATHING_TYPE_WALKABILITY)
set fixtureNeighborBlocked = IsTerrainPathable(1552.0, 944.0, PATHING_TYPE_WALKABILITY)
set fixtureOutsideBlocked = IsTerrainPathable(-257.0, 944.0, PATHING_TYPE_WALKABILITY)
set fixtureLastCellBlocked = IsTerrainPathable(3839.0, 4223.0, PATHING_TYPE_WALKABILITY)
call SetTerrainPathable(1520.0, 944.0, PATHING_TYPE_WALKABILITY, true)
set fixtureBlockedAfterSet = IsTerrainPathable(1520.0, 944.0, PATHING_TYPE_WALKABILITY)
set fixtureFlyBlockedAfterSet = IsTerrainPathable(1520.0, 944.0, PATHING_TYPE_FLYABILITY)
set fixtureBlighted = IsPointBlighted(1552.0, 944.0)
call SetBlight(Player(0), 2048.0, 1408.0, 0.0, true)
set fixtureBlightWritten = IsPointBlighted(2064.0, 1424.0)
set fixtureFootman = CreateUnit(Player(0), 'hfoo', 128.0, 128.0, 0.0)
call CreateUnit(Player(0), 'u001', 320.0, 256.0, 0.0)
call CreateUnit(Player(0), 'hpea', 640.0, 256.0, 0.0)
set fixtureStage = fixtureStage + 1
endfunction
function fixtureSwapPathing takes nothing returns nothing
call SetTerrainPathable(1520.0, 944.0, PATHING_TYPE_WALKABILITY, false)
call SetTerrainPathable(1520.0, 944.0, PATHING_TYPE_FLYABILITY, true)
endfunction
";

fn word(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}
fn cstr(out: &mut Vec<u8>, value: &str) {
    out.extend_from_slice(value.as_bytes());
    out.push(0);
}
fn put(buf: &mut [u8], offset: usize, value: u32) {
    buf[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn w3i(ids: &[u32], loading_model: &str) -> Vec<u8> {
    let mut out = Vec::new();
    word(&mut out, 25);
    word(&mut out, 1);
    word(&mut out, 6059);
    for value in ["Local handshake", "Fixture", "", ""] {
        cstr(&mut out, value);
    }
    out.extend_from_slice(&[0; 48]); // camera bounds and complements
    word(&mut out, 32);
    word(&mut out, 32);
    word(&mut out, 0x1c14); // ordinary melee slot flags, E-0342 M
    out.push(b'L');
    word(&mut out, u32::MAX); // no loading preset
    cstr(&mut out, loading_model);
    for _ in 0..3 {
        cstr(&mut out, "");
    }
    word(&mut out, 0); // game data set
    for _ in 0..4 {
        cstr(&mut out, "");
    }
    out.extend_from_slice(&[0; 20]); // fog
    word(&mut out, 0);
    cstr(&mut out, "");
    out.push(0);
    out.extend_from_slice(&[0; 4]); // water tint
    word(&mut out, ids.len() as u32);
    for &id in ids {
        word(&mut out, id);
        word(&mut out, 1);
        word(&mut out, id + 1);
        word(&mut out, 0);
        cstr(&mut out, if id == 0 { "Player 1" } else { "Player 2" });
        for _ in 0..4 {
            word(&mut out, 0);
        }
    }
    for _ in 0..5 {
        word(&mut out, 0);
    } // forces, tech, upgrades, availabilities
    out
}

// E-0212 v11 header/7-byte tile read order; no original map payloads.
fn terrain() -> Vec<u8> {
    let mut out = b"W3E!".to_vec();
    word(&mut out, 11);
    out.push(b'L');
    word(&mut out, 0);
    word(&mut out, 6);
    for id in [b"Ldrt", b"Ldro", b"Ldrg", b"Lrok", b"Lgrs", b"Lgrd"] {
        out.extend_from_slice(id);
    }
    word(&mut out, 2);
    out.extend_from_slice(b"CLdiCLgr");
    for value in [33, 33, (-256.0f32).to_bits(), 128.0f32.to_bits()] {
        word(&mut out, value);
    }
    for _ in 0..33 * 33 {
        out.extend_from_slice(&[0, 0x20, 0, 0x20, 2, 0, 0]);
    }
    out
}

fn pathing() -> Vec<u8> {
    let mut out = b"MP3W".to_vec();
    for value in [0, 128, 128] {
        word(&mut out, value);
    }
    let mut cells = vec![0; 128 * 128];
    cells[25 * 128 + 55] = 0x06; // walk and fly obstruction
    cells[25 * 128 + 56] = 0x20; // blight without walk obstruction
    out.extend(cells);
    out
}

fn unit_overrides() -> Vec<u8> {
    // E-0229: w3u 版本 1，原型 hpea 覆盖 ucol；自定义 u001 继承 hfoo。
    let mut out = Vec::new();
    for value in [1, 1] {
        word(&mut out, value);
    }
    out.extend_from_slice(b"hpea\0\0\0\0");
    word(&mut out, 1);
    out.extend_from_slice(b"ucol");
    word(&mut out, 2);
    word(&mut out, 0);
    out.extend_from_slice(b"hpea");

    word(&mut out, 1);
    out.extend_from_slice(b"hfoou001");
    word(&mut out, 2);
    out.extend_from_slice(b"umvt");
    word(&mut out, 3);
    cstr(&mut out, "fly");
    out.extend_from_slice(b"u001");
    out.extend_from_slice(b"ucol");
    word(&mut out, 2);
    word(&mut out, 48.0f32.to_bits());
    out.extend_from_slice(b"u001");
    out
}

struct Encryptor([u32; 0x500]);
impl Encryptor {
    fn new() -> Self {
        let mut table = [0; 0x500];
        let mut value = 0x100001u32;
        for i in 0..0x100 {
            for row in 0..5 {
                value = value.wrapping_mul(125).wrapping_add(3) % 0x2aaaab;
                let hi = value;
                value = value.wrapping_mul(125).wrapping_add(3) % 0x2aaaab;
                table[row * 0x100 + i] = (hi << 16) | (value & 0xffff);
            }
        }
        Self(table)
    }
    fn encrypt(&self, bytes: &mut [u8], mut key: u32) {
        let mut seed = 0xeeee_eeeeu32;
        for chunk in bytes.chunks_exact_mut(4) {
            seed = seed.wrapping_add(self.0[0x400 + (key & 0xff) as usize]);
            let plain = u32::from_le_bytes(chunk.try_into().unwrap());
            chunk.copy_from_slice(&(plain ^ seed.wrapping_add(key)).to_le_bytes());
            seed = seed.wrapping_mul(33).wrapping_add(3).wrapping_add(plain);
            key = (key >> 11) | (!key).wrapping_shl(21).wrapping_add(0x1111_1111);
        }
    }
}

fn mpq(files: &[(&[u8], &[u8])]) -> Vec<u8> {
    let hash_size = 8usize;
    assert!(files.len() < hash_size);
    let hash_pos = 32;
    let block_pos = hash_pos + hash_size * 16;
    let data_pos = block_pos + files.len() * 16;
    let crypt = CryptTable::new();
    let enc = Encryptor::new();
    let mut hash = vec![0xff; hash_size * 16];
    let mut blocks = vec![0; files.len() * 16];
    let mut payloads = Vec::new();
    let mut cursor = data_pos;
    for (index, (name, content)) in files.iter().enumerate() {
        let mut disk = vec![0; 8];
        put(&mut disk, 0, 8);
        put(&mut disk, 4, (8 + content.len()) as u32);
        disk.extend_from_slice(content);
        put(&mut blocks, index * 16, cursor as u32);
        put(&mut blocks, index * 16 + 4, disk.len() as u32);
        put(&mut blocks, index * 16 + 8, content.len() as u32);
        put(&mut blocks, index * 16 + 12, 0x8000_0200);
        cursor += disk.len();
        payloads.push(disk);
        let mut slot = (crypt.hash_string(name, 0) as usize) & (hash_size - 1);
        while u32::from_le_bytes(hash[slot * 16 + 12..slot * 16 + 16].try_into().unwrap())
            != u32::MAX
        {
            slot = (slot + 1) & (hash_size - 1);
        }
        put(&mut hash, slot * 16, crypt.hash_string(name, 1));
        put(&mut hash, slot * 16 + 4, crypt.hash_string(name, 2));
        put(&mut hash, slot * 16 + 12, index as u32);
    }
    let mut out = vec![0; cursor];
    out[..4].copy_from_slice(&war3::mpq::MAGIC);
    put(&mut out, 4, 32);
    put(&mut out, 8, cursor as u32);
    out[14..16].copy_from_slice(&15u16.to_le_bytes());
    put(&mut out, 16, hash_pos as u32);
    put(&mut out, 20, block_pos as u32);
    put(&mut out, 24, hash_size as u32);
    put(&mut out, 28, files.len() as u32);
    enc.encrypt(&mut hash, crypt.table_key(TableKey::Hash));
    enc.encrypt(&mut blocks, crypt.table_key(TableKey::Block));
    out[hash_pos..hash_pos + hash.len()].copy_from_slice(&hash);
    out[block_pos..block_pos + blocks.len()].copy_from_slice(&blocks);
    let mut offset = data_pos;
    for disk in payloads {
        out[offset..offset + disk.len()].copy_from_slice(&disk);
        offset += disk.len();
    }
    out
}

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn fixture() -> Option<(Fixture, PathBuf)> {
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if let Some(reason) = super::super::super::install_root_missing(&source) {
        assert_ne!(
            std::env::var("WAR3_REQUIRE_DOTA_CORPUS").as_deref(),
            Ok("1"),
            "{reason:?}"
        );
        eprintln!("SKIP_ENV minimal local map: {reason:?}");
        return None;
    }
    static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
        "../../.local/minimal-local-map-{}-{}",
        std::process::id(),
        SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir_all(root.join("Maps/Corpus")).unwrap();
    let fixture = Fixture(root.clone());
    for name in [
        "Game.dll",
        "war3.mpq",
        "War3x.mpq",
        "War3xLocal.mpq",
        "War3Patch.mpq",
    ] {
        std::fs::hard_link(source.join(name), root.join(name)).unwrap();
    }
    let path = write_map(&root, "MinimalLocal", &[0, 1], "");
    Some((fixture, path))
}

fn write_map(root: &Path, name: &str, ids: &[u32], loading_model: &str) -> PathBuf {
    // E-0229 HM3W: magic, zero, cstr name, flags, player count.
    let mut map = b"HM3W".to_vec();
    word(&mut map, 0);
    cstr(&mut map, "Local handshake");
    word(&mut map, 0x1c14);
    word(&mut map, ids.len() as u32);
    map.resize(0x200, 0);
    let terrain = terrain();
    let info = w3i(ids, loading_model);
    assert_eq!(
        parse_w3i_info(&info, W3I_SEGMENTS_FULL)
            .unwrap()
            .segments
            .players
            .count,
        Some(ids.len() as u32)
    );
    map.extend_from_slice(&mpq(&[
        (b"war3map.w3i", &info),
        (b"war3map.w3e", &terrain),
        (b"war3map.wpm", &pathing()),
        (b"war3map.w3u", &unit_overrides()),
        (b"war3map.j", SCRIPT.as_bytes()),
    ]));
    let path = root.join(format!("Maps/Corpus/{name}.w3m"));
    std::fs::write(&path, map).unwrap();
    path
}

#[test]
fn synthetic_map_both_entries_complete_once_and_tick() {
    use war3::frame_driver::FrameInput;
    use war3::glue::teamsetup::AdvancedOptionsState;
    use war3::glue::w3gs::{decode_slot_record_band, parse_stat_string_encoded};
    use war3::netsession::state;
    use war3::script_runtime::stream_vm::NativeBridge;
    use war3::tick_runtime::WorldTickHost;
    use war3::world_entry::ChainPhase;
    let Some((_fixture, map)) = fixture() else {
        return;
    };
    let root = map.parent().unwrap().parent().unwrap().parent().unwrap();
    for menu in [true, false] {
        let handoff = menu.then(|| PlayHandoff {
            request: PlayRequest {
                map_path: map.clone(),
                flags: PLAY_REQUEST_GATE_BIT,
                game_type_flags: 0,
            },
            adv_flags: AdvancedOptionsState::for_skirmish().pack_flags(),
            multiplayer: false,
        });
        let mut stepper = WorldAssemblyStepper::new(
            Args::default(),
            root.to_path_buf(),
            map.display().to_string(),
            handoff.clone(),
            true,
        );
        if menu {
            stepper = stepper.with_menu_loading_screen();
        }
        let mut launch = loop {
            if let WorldAssemblyStep::Ready(launch) = stepper.step().unwrap() {
                break launch;
            }
        };
        let chain = launch.driver.chain();
        assert_eq!(chain.chain_phase(), ChainPhase::WorldInitialized);
        assert!(super::super::super::local_match::command_flush(chain).is_none());
        assert_eq!(chain.world().session_gate_state(), state::STATE_3);
        assert_eq!(chain.script_local_player_slot(), 0);
        assert_eq!(chain.world().session.record(0).unwrap().net_slot_02dc, 0x80);
        let record = chain.world().session.record(0).unwrap();
        let descriptor: Vec<u8> = record
            .descriptor_013c
            .iter()
            .flat_map(|word| word.to_le_bytes())
            .collect();
        let stats = &descriptor[0x30..0xb0];
        let end = stats.iter().position(|&byte| byte == 0).unwrap();
        let stats = parse_stat_string_encoded(&stats[..end]).unwrap();
        assert_eq!([stats.map_width, stats.map_height], [32, 32]);
        assert_eq!(stats.map_path, r"Maps\Corpus\MinimalLocal.w3m");
        assert_eq!(stats.creator, "WorldEdit");
        assert_eq!(stats.adv_flags, if menu { 0x648 } else { 0x0200_8000 });
        let band = decode_slot_record_band(record.setup_band().unwrap()).unwrap();
        assert_eq!(band.capacity, 2);
        assert_eq!(band.slots[0].encode(), [1, 100, 2, 0, 0, 0, 0x60, 1, 100]);
        assert_eq!(band.slots[1].encode(), [0, 100, 2, 1, 1, 1, 0x60, 1, 100]);
        assert_eq!(chain.slot_record_band().unwrap().records, band.slots);
        assert_eq!(chain.slot_record_band().unwrap().slots, [0, 1]);
        assert_eq!(
            chain.slot_record_band().unwrap().player_lookup.get(&1),
            Some(&0x80)
        );
        assert_map_pathing(launch.driver.chain_mut());
        let exec = launch.driver.chain_mut().script_exec_mut().unwrap();
        let local = exec.core.try_call("GetLocalPlayer", &[]).unwrap();
        assert_eq!(
            local.value,
            war3::script_runtime::tick_exec::PLAYER_HANDLE_BASE
        );
        assert_eq!(
            exec.core
                .try_call("GetPlayerSlotState", &[local])
                .unwrap()
                .value,
            1
        );
        assert_eq!(launch.driver.push_frame(FrameInput::tick(0)).game_ms, 0);
        assert_eq!(tick_handler_registrations(launch.driver.chain()), 0);
        assert_eq!(launch.driver.chain().unit_walk_ref().now(), 0.0);
        let mut nonlocal = launch.driver.host_mut().clone();
        assert!(!nonlocal.on_game_ready(1));
        assert!(
            !nonlocal.on_game_ready(0),
            "nonlocal event consumed the subscription"
        );
        assert!(!nonlocal.timer_batch_gate_3c());
        assert!(!launch.submit_loading_completion(1));
        assert!(launch.local_loading.is_some());
        assert_eq!(launch.driver.chain().command_chain().len(), 0);
        assert!(!launch.submit_loading_completion(-1));
        assert!(!launch.submit_loading_completion(12));
        let slot = if menu {
            use war3::glue::loadingpump::{Case1FlapWalk, LoadingScreenRt};
            let mut loading = LoadingScreenRt::new(0.0);
            loading.bind_completion_slot(launch.driver.chain().world().session.local_slot_0610);
            assert!(loading.take_completion_report().is_none());
            loading.pump_case1(0.0, 0, Case1FlapWalk::stable(false, true));
            let slot = loading.take_completion_report().unwrap();
            assert!(loading.take_completion_report().is_none());
            slot
        } else {
            LocalMatchLoading::synchronous_report(&launch.driver).unwrap()
        };
        assert_eq!(slot, 0);
        assert!(launch.submit_loading_completion(slot));
        assert!(!launch.submit_loading_completion(slot));
        assert_eq!(tick_handler_registrations(launch.driver.chain()), 0);
        assert_eq!(
            launch
                .driver
                .chain()
                .command_chain()
                .records()
                .iter()
                .filter(|r| r.frame == 0x1c)
                .count(),
            1
        );
        let frame = launch.driver.push_frame(FrameInput::tick(0));
        assert_eq!(frame.chain_phase_after, ChainPhase::Playing);
        assert_eq!(frame.game_ms, 0);
        if menu {
            assert_eq!(tick_handler_registrations(launch.driver.chain()), 0);
            let mut glue_exits = 0;
            assert!(launch
                .driver
                .act(|chain, host| { host.finish_menu_game_ready(chain, || glue_exits += 1) }));
            assert!(!launch
                .driver
                .act(|chain, host| { host.finish_menu_game_ready(chain, || glue_exits += 1) }));
            assert_eq!(glue_exits, 1);
        }
        assert_eq!(tick_handler_registrations(launch.driver.chain()), 1);
        launch
            .driver
            .chain_mut()
            .push_command_record(war3::world_entry::local_ready::game_ready_record());
        let first_clock = launch.driver.push_frame(FrameInput::tick(25));
        assert!(first_clock.game_ms > 0);
        assert_eq!(tick_handler_registrations(launch.driver.chain()), 1);
        assert_local_order_delivery(&mut launch.driver);
        eprintln!(
            "MINIMAL-LOCAL menu={menu} local=0 pid=1 ready=once first_frame_ms=25 game_ms={}",
            first_clock.game_ms
        );
        let mut sync = launch_world(
            &Args::default(),
            root,
            map.to_str().unwrap(),
            handoff,
            false,
        )
        .unwrap();
        assert_map_pathing(sync.driver.chain_mut());
        assert!(sync.local_loading.is_none());
        assert_eq!(tick_handler_registrations(sync.driver.chain()), 0);
        assert_eq!(
            sync.driver.push_frame(FrameInput::tick(0)).game_state,
            state::PLAYING
        );
        assert_eq!(tick_handler_registrations(sync.driver.chain()), 1);
        assert!(sync.driver.push_frame(FrameInput::tick(25)).game_ms > 0);
        assert_local_order_delivery(&mut sync.driver);
    }
}

fn assert_map_pathing(chain: &mut war3::world_entry::WorldEntryChain) {
    let exec = chain.script_exec_mut().unwrap();
    for (name, expected) in [
        ("fixtureStage", 2),
        ("fixtureBlocked", 1),
        ("fixtureNeighborBlocked", 0),
        ("fixtureOutsideBlocked", 1),
        ("fixtureLastCellBlocked", 0),
        ("fixtureBlockedAfterSet", 0),
        ("fixtureFlyBlockedAfterSet", 1),
        ("fixtureBlighted", 1),
        ("fixtureBlightWritten", 1),
    ] {
        assert_eq!(exec.global(name).unwrap().value, expected, "{name}");
    }
    let grid = &exec.core.terrain_widget().pathing;
    assert_eq!((grid.width(), grid.height()), (128, 128));
    assert_eq!(grid.get_cell(55, 25), Some(0x15ff_ffff));
    assert_eq!(grid.get_cell(56, 25), Some(0x20ff_ffff));

    let entity = |id| {
        chain
            .world_state()
            .script_units
            .units
            .iter()
            .find(|unit| unit.obj_id == id)
            .unwrap()
            .entity
            .get()
    };
    let foot = entity(*b"hfoo");
    let fly = entity(*b"u001");
    {
        let walk = chain.unit_walk_ref();
        for (unit, expected) in [
            (foot, 31.0 / 32.0),
            (fly, 1.5),
            (entity(*b"hpea"), 1.0 / 32.0),
        ] {
            let p = walk.provider_of(unit).unwrap();
            assert_eq!(
                p.collision_radius,
                Some(expected),
                "unit {unit} collision radius"
            );
            assert_eq!(p.radius, 0.8, "unit {unit} arrival radius");
        }
    }
    let cell = [1520.0, 944.0];
    assert_eq!(chain.unit_pathing_cell_passable(foot, cell), Some(true));
    assert_eq!(chain.unit_pathing_cell_passable(fly, cell), Some(false));
    assert_eq!(
        chain.unit_pathing_cell_passable(foot, [-257.0, 944.0]),
        Some(false)
    );
    assert_eq!(
        chain.unit_pathing_cell_passable(foot, [f32::MAX, 944.0]),
        Some(false)
    );
    assert_eq!(
        chain.unit_pathing_cell_passable(foot, [f32::NAN, 944.0]),
        None
    );
    assert_eq!(chain.unit_pathing_cell_passable(u32::MAX, cell), None);
    assert!(chain
        .script_run_named("fixtureSwapPathing", false)
        .is_some());
    assert_eq!(chain.unit_pathing_cell_passable(foot, cell), Some(false));
    assert_eq!(chain.unit_pathing_cell_passable(fly, cell), Some(true));
}

fn tick_handler_registrations(chain: &war3::world_entry::WorldEntryChain) -> usize {
    chain
        .ticks()
        .journal()
        .iter()
        .filter(|entry| {
            matches!(
                entry.op,
                war3::tick_runtime::JournalOp::HandlersRegistered { .. }
            )
        })
        .count()
}

fn assert_local_order_delivery(driver: &mut war3::frame_driver::FrameDriver<super::ClientHost>) {
    use super::super::super::frame_run::{push_frame_audited, Tally};
    use war3::frame_driver::FrameInput;
    use war3::jass::slot_kind;
    use war3::netcmd::{DispatchEvent, SendGateReadings, SuppressReason};
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};
    use war3::script_runtime::tick_exec::{
        PLAYER_SLOT_STATE_LEFT, PLAYER_SLOT_STATE_PLAYING, PLAYER_STATE_OBSERVER,
    };
    use war3::world_order::UnitOrder;
    use war3::world_runtime::motion_chain::MotionChainRow;
    use war3::world_runtime::unit_orders::ORDER_MOVE;

    let chain = driver.chain_mut();
    let unit = *chain
        .world_state()
        .script_units
        .units
        .iter()
        .find(|unit| unit.obj_id == *b"hfoo")
        .expect("footman placed by the test map");
    assert_eq!(unit.owner, chain.script_local_player_slot());
    assert!(chain.select_entity(unit.entity));
    let unit_id = unit.entity.get();
    let initial = chain
        .unit_position(unit_id)
        .expect("placed footman position");
    assert_eq!(initial, [128.0, 128.0]);
    let mut tally = Tally::default();
    let mut ts = 25;
    let mut expected_point = None;
    let mut walk_orders = 0;

    for (attempt, slot_state, observer, observer_cell, admitted) in [
        (0, PLAYER_SLOT_STATE_PLAYING, false, None, true),
        (1, PLAYER_SLOT_STATE_PLAYING, true, None, false),
        (2, PLAYER_SLOT_STATE_PLAYING, false, Some(-1), false),
        (3, PLAYER_SLOT_STATE_LEFT, false, Some(0), false),
        (4, PLAYER_SLOT_STATE_PLAYING, false, Some(0), true),
    ] {
        let chain = driver.chain_mut();
        if attempt != 0 {
            let core = &mut chain.script_exec_mut().unwrap().core;
            core.map_host_mut()
                .slot_states
                .insert(unit.owner, slot_state);
            core.set_player_observer(unit.owner, observer);
            if let Some(value) = observer_cell {
                let local = core.try_call("GetLocalPlayer", &[]).unwrap();
                let state = Slot {
                    kind: slot_kind::INTEGER,
                    value: PLAYER_STATE_OBSERVER,
                };
                let value = Slot {
                    kind: slot_kind::INTEGER,
                    value,
                };
                core.try_call("SetPlayerState", &[local, state, value])
                    .unwrap();
            }
        }
        let target = [unit.x + 256.0, unit.y + 32.0 * attempt as f32];
        chain
            .submit_unit_order(
                UnitOrder::point_order(ORDER_MOVE, target[0], target[1]),
                &SendGateReadings::OPEN,
            )
            .unwrap();
        let previous_steps = chain.command_chain().journal().len();
        for _ in 0..12 {
            ts += 25;
            push_frame_audited(driver, FrameInput::tick(ts), &mut tally);
        }
        let chain = driver.chain();
        let steps = &chain.command_chain().journal()[previous_steps..];
        assert_eq!(steps.len(), 1, "one submitted batch, no resend");
        assert_eq!(steps[0].frame, war3::replay::SUBCODE_TIME_SLOT);
        assert_eq!(steps[0].record_slot, 0);
        if admitted {
            assert!(matches!(
                steps[0].events.as_slice(),
                [DispatchEvent::Fired(event)] if event.sender == 0 && event.subcode == 0x11
            ));
            expected_point = Some(target);
            walk_orders += 1;
        } else {
            assert!(matches!(
                steps[0].events.as_slice(),
                [DispatchEvent::Suppressed {
                    subcode: 0x11,
                    reason: SuppressReason::RealtimeGate,
                    ..
                }]
            ));
        }
        assert_eq!(
            chain.unit_commands_ref().order_of(unit_id).unwrap().point,
            expected_point
        );
        assert!(!chain.unit_commands_ref().journal().iter().any(
            |row| matches!(row, MotionChainRow::LoaderApplied { unit, .. } if *unit == unit_id)
        ));
        assert_eq!(chain.unit_walk_ref().totals().orders, walk_orders);
        if attempt == 0 {
            let walk = chain.unit_walk_ref();
            assert!(walk.is_engaged(unit_id));
            let provider = walk.provider_of(unit_id).unwrap();
            assert_eq!(provider.collision_radius, Some(31.0 / 32.0));
            assert_eq!(provider.radius, 0.8);
            let position = walk.position_world(unit_id).expect("footman walk position");
            assert!(walk.now() > 0.0);
            assert!(
                position[0] > initial[0] && position[0] < target[0],
                "{position:?}"
            );
            assert!((position[1] - initial[1]).abs() <= 0.0503, "{position:?}");
            assert_eq!(chain.unit_position(unit_id), Some(position));
            let snapshot = chain.world_state();
            let visible = snapshot
                .script_units
                .units
                .iter()
                .find(|u| u.entity == unit.entity)
                .unwrap();
            assert_eq!([visible.x, visible.y], position);
            eprintln!(
                "MINIMAL-LOCAL-MOTION seconds={} from={initial:?} to={position:?}",
                walk.now()
            );
            drop(walk);
            let exec = driver.chain_mut().script_exec_mut().unwrap();
            let footman = exec.global("fixtureFootman").unwrap();
            let handle = Slot {
                kind: footman.kind,
                value: footman.value,
            };
            for (native, coordinate) in ["GetUnitX", "GetUnitY"].into_iter().zip(position) {
                let read = exec.core.try_call(native, &[handle]).unwrap();
                assert_eq!(read.value as u32, coordinate.to_bits(), "{native}");
            }
        }
    }
}

#[test]
fn synthetic_map_unsupported_fields_keep_setup_errors() {
    use super::super::super::local_match::{LocalMatchSetup, SetupError};
    let Some((_fixture, map)) = fixture() else {
        return;
    };
    let root = map.parent().unwrap().parent().unwrap().parent().unwrap();
    for (name, ids, model, expected) in [
        (
            "CustomScreen",
            &[0, 1][..],
            "LoadingScreen.mdx",
            SetupError::CustomLoadingScreen,
        ),
        (
            "FourSlots",
            &[0, 1, 2, 3][..],
            "",
            SetupError::UnsupportedLayout,
        ),
        (
            "GappedSlots",
            &[1, 7][..],
            "",
            SetupError::UnsupportedLayout,
        ),
        (
            "InvalidPlayer",
            &[0, 12][..],
            "",
            SetupError::InvalidData("invalid map player id".into()),
        ),
    ] {
        let map = write_map(root, name, ids, model);
        for options in [
            Some(war3::glue::teamsetup::AdvancedOptionsState::for_skirmish().pack_flags()),
            None,
        ] {
            let error = match LocalMatchSetup::load(root, map.to_str().unwrap(), options) {
                Ok(_) => panic!("unsupported setup accepted: {name}"),
                Err(error) => error,
            };
            assert_eq!(error, expected);
            eprintln!(
                "MINIMAL-BLOCKED map={name} menu={} code={} detail={}",
                options.is_some(),
                error.code(),
                error.detail()
            );
        }
    }
}
