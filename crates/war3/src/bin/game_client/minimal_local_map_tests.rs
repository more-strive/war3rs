//! Synthetic two-slot map exercising the ordinary local LOOP handshake.
//! The MPQ writer is test-only; its wire shape follows game_session_e0212.

use std::path::{Path, PathBuf};

use war3::mapload::{parse_w3i_info, W3I_SEGMENTS_FULL};
use war3::mpq::{crypt::CryptTable, TableKey};

use super::super::super::local_match::LocalMatchLoading;
use super::*;

const SCRIPT: &str = "globals\ninteger fixtureStage = 0\nendglobals\nfunction config takes nothing returns nothing\nset fixtureStage = 1\nendfunction\nfunction main takes nothing returns nothing\nset fixtureStage = fixtureStage + 1\nendfunction\n";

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
    for value in [33, 33, 0, 0] {
        word(&mut out, value);
    }
    for _ in 0..33 * 33 {
        out.extend_from_slice(&[0, 0x20, 0, 0x20, 2, 0, 0]);
    }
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
        let mut launch = loop {
            if let WorldAssemblyStep::Ready(launch) = stepper.step().unwrap() {
                break launch;
            }
        };
        let chain = launch.driver.chain();
        assert_eq!(chain.chain_phase(), ChainPhase::WorldInitialized);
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
        let exec = launch.driver.chain_mut().script_exec_mut().unwrap();
        assert_eq!(
            exec.global("fixtureStage").unwrap().value,
            2,
            "config then main completed"
        );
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
        let first_clock = launch.driver.push_frame(FrameInput::tick(25));
        assert!(first_clock.game_ms > 0);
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
        assert!(sync.local_loading.is_none());
        assert_eq!(
            sync.driver.push_frame(FrameInput::tick(0)).game_state,
            state::PLAYING
        );
        assert!(sync.driver.push_frame(FrameInput::tick(25)).game_ms > 0);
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
