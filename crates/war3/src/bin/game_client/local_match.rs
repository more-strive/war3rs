//! Ordinary local match setup and LOOP dispatch (E-0342 I/J/K/M, E-0344 P5).

use std::num::NonZeroU32;
use std::path::Path;

use war3::fdf::{self, tree::StringDomain};
use war3::frame_driver::{FrameDriver, OutboxFlushSpec};
use war3::glue::mapinfo::parse_map_lobby_meta;
use war3::glue::loadingpump::{Case1FlapWalk, LoadingScreenRt};
use war3::glue::teamsetup::{validate_slot_records, GameSetupSlots, SlotPlayerState};
use war3::glue::w3gs::{
    build_map_stat_string_encoded, decode_slot_record_band, encode_slot_record_band,
    try_split_frame, TcpW3gsPacket,
};
use war3::mapload::w3i::{parse_w3i_info, W3I_SEGMENTS_FULL};
use war3::netcmd::chain::ChainRecord;
use war3::netsession::{session_player_sender, state};
use war3::replay::SUBCODE_TIME_SLOT;
use war3::script_runtime::boot::{load_script_unit, resolve_script_name, ScriptNameResolution};
use war3::script_runtime::script_bootstrap::{ChainScriptStore, ScriptStore};
use war3::script_runtime::tick_exec::SlotRecordBand;
use war3::world_entry::local_ready::{LocalReadyEdge, LocalReadyEdgeOutcome};
use war3::world_entry::local_start::{
    LocalCreateInputs, LocalCreateRoom, LocalCreateTemplate, LocalStartClient, LocalStartEntry,
    LocalStartRouter,
};
use war3::world_entry::{ChainStartError, WorldEntryChain};

use super::client_host::{ClientHost, LocalGameReady};

pub(super) const SESSION_SLOT: i32 = 0;
const LOCAL_RECORD_INDEX: usize = 0;
const PLAYER_CAPACITY: u32 = war3::glue::teamsetup::NGS_CAPACITY_GATE;
const LOOP_GAME_ID: NonZeroU32 = NonZeroU32::MIN;

pub(super) struct LocalMatchSetup {
    entry: LocalStartEntry,
    descriptor: [u8; 0xb8],
    player_name: [u8; 16],
    slots: GameSetupSlots,
    custom_screen: bool,
}

/// Diagnostic categories for the existing setup checks, before StartError applies.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum SetupError {
    NonstandardSlots,
    CustomLoadingScreen,
    UnsupportedLayout,
    Resource(String),
    InvalidData(String),
}

impl SetupError {
    pub(super) fn code(&self) -> &'static str {
        match self {
            Self::NonstandardSlots => "unsupported-slot-type",
            Self::CustomLoadingScreen => "unsupported-loading-screen",
            Self::UnsupportedLayout => "unsupported-slot-layout",
            Self::Resource(_) => "resource-error",
            Self::InvalidData(_) => "invalid-data",
        }
    }

    pub(super) fn detail(&self) -> &str {
        match self {
            Self::NonstandardSlots => "local setup requires standard user slots",
            Self::CustomLoadingScreen => "local setup has no evidence for this custom loading screen layout",
            Self::UnsupportedLayout => "local slot band evidence covers two-slot melee and the DotA fixed layout",
            Self::Resource(detail) | Self::InvalidData(detail) => detail,
        }
    }
}

/// W3I declarations are not network occupations. Keep the original player
/// numbers, including gaps, until an entry-specific setup is available.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct DeclaredUsers {
    pub(super) ids: Vec<u8>,
    pub(super) custom_screen: bool,
}

impl DeclaredUsers {
    pub(super) fn read(
        count: Option<u32>,
        players: &[war3::mapload::w3i::W3iPlayer],
        custom_screen: bool,
    ) -> Result<Self, SetupError> {
        use SetupError::InvalidData;
        if count != Some(players.len() as u32) || players.len() > PLAYER_CAPACITY as usize {
            return Err(InvalidData("invalid map player count".into()));
        }
        let mut ids = Vec::with_capacity(players.len());
        for player in players {
            let [Some(id), Some(kind), ..] = player.fields_a else {
                return Err(InvalidData("missing map player id or type".into()));
            };
            if kind != 1 {
                return Err(SetupError::NonstandardSlots);
            }
            if id >= PLAYER_CAPACITY {
                return Err(InvalidData("invalid map player id".into()));
            }
            let id = id as u8;
            if ids.contains(&id) {
                return Err(InvalidData("duplicate map player id".into()));
            }
            ids.push(id);
        }
        Ok(Self { ids, custom_screen })
    }

    fn standard_players(
        &self,
        flags: u32,
    ) -> Result<[SlotPlayerState; PLAYER_CAPACITY as usize], SetupError> {
        // E-0342 M establishes occupations only for this two-user layout.
        if self.custom_screen {
            return Err(SetupError::CustomLoadingScreen);
        }
        if flags & 0x64 != 0x04 || !matches!(self.ids.as_slice(), [0, 1] | [1, 0]) {
            return Err(SetupError::UnsupportedLayout);
        }
        let mut players = [SlotPlayerState::default(); PLAYER_CAPACITY as usize];
        for &id in &self.ids {
            players[id as usize] = SlotPlayerState {
                state: 0,
                color: id,
                team: id,
                handicap_f: 1.0,
                ..SlotPlayerState::default()
            };
        }
        Ok(players)
    }
}

/// E-0342 O covers the fixed local layout with these ten map player numbers.
/// The slot fields themselves come from the same resource conversion as LAN.
fn build_local_slots(
    declared: &DeclaredUsers,
    flags: u32,
    raw_info: &[u8],
) -> Result<GameSetupSlots, SetupError> {
    let mut slots = GameSetupSlots::new();
    if declared.custom_screen
        && flags & 0x64 == 0x60
        && declared.ids == [1, 2, 3, 4, 5, 7, 8, 9, 10, 11]
    {
        let meta = parse_map_lobby_meta(raw_info, None).ok_or(SetupError::UnsupportedLayout)?;
        if meta.team_count != 2 {
            return Err(SetupError::UnsupportedLayout);
        }
        let mut players = [SlotPlayerState::default(); PLAYER_CAPACITY as usize];
        for slot in &meta.initial_slots {
            players[slot.color as usize] = SlotPlayerState {
                state: 0,
                color: slot.color,
                team: slot.team,
                race: slot.race,
                handicap_f: 1.0,
                ..SlotPlayerState::default()
            };
        }
        slots.rebuild(
            &players,
            false,
            declared.ids.len() as u8,
            meta.is_custom_forces,
            meta.fixed_player_settings,
            false,
            meta.team_count,
            true,
        );
        for slot in &mut slots.band.records {
            slot.slot_status = 0;
        }
    } else {
        let players = declared.standard_players(flags)?;
        slots.rebuild(&players, false, 2, false, false, false, 2, false);
        slots.game_type = 2;
    }
    Ok(slots)
}

impl LocalMatchSetup {
    pub(super) fn load(
        root: &Path,
        map: &str,
        skirmish_options: Option<u32>,
    ) -> Result<Self, SetupError> {
        use SetupError::{InvalidData, Resource};
        let path = Path::new(map);
        let store = ChainScriptStore::open(root, path).map_err(|e| Resource(format!("{e:?}")))?;
        let raw_info = store
            .read_map_file(b"war3map.w3i")
            .ok_or_else(|| Resource("missing war3map.w3i".into()))?;
        let info =
            parse_w3i_info(&raw_info, W3I_SEGMENTS_FULL).map_err(|e| InvalidData(format!("{e:?}")))?;
        let declared = DeclaredUsers::read(
            info.segments.players.count,
            &info.segments.players.items,
            info.has_custom_loading_screen(),
        )?;
        let slots = build_local_slots(&declared, info.flags, &raw_info)?;
        let Some([Some(width), Some(height)]) = info.pre_408 else {
            return Err(InvalidData("missing descriptor dimensions".into()));
        };
        let [width, height] = [width as u16, height as u16];
        let resolution = resolve_script_name(map, &|name| store.exists(name), true)
            .ok_or_else(|| Resource("missing map script name".into()))?;
        let third = match &resolution {
            ScriptNameResolution::Sidecar { name }
            | ScriptNameResolution::War3mapFallback { name } => name,
        };
        let hashes = load_script_unit(&store, third)
            .map_err(|e| Resource(format!("{e:?}")))?
            .map_descriptor_checksums(|name| store.read_map_file(name));

        let (global_strings, _) = store
            .read_install_file(r"UI\FrameDef\GlobalStrings.fdf")
            .ok_or_else(|| Resource("missing GlobalStrings.fdf".into()))?;
        let doc =
            fdf::parse(std::str::from_utf8(&global_strings).map_err(|e| Resource(e.to_string()))?)
                .map_err(|e| Resource(format!("{e:?}")))?;
        let strings =
            StringDomain::from_documents([&doc]).map_err(|e| Resource(format!("{e:?}")))?;
        let name = strings
            .entries()
            .get("LOCAL_GAME")
            .ok_or_else(|| Resource("missing LOCAL_GAME".into()))?;
        // The formal requests in E-0342 M both carry the local WorldEdit
        // identity. LOCAL_PLAYER is a localized fallback, not that identity.
        let creator = std::str::from_utf8(war3::mapload::loadchain_flow::TEST_PHASE_MARKER)
            .expect("ASCII WorldEdit marker");
        let mut player_name = [0; 16];
        put_cstr(&mut player_name, creator.as_bytes()).map_err(InvalidData)?;

        // Recover the install-relative path while preserving the caller's spelling.
        let absolute = |path: &Path| std::path::absolute(path).unwrap_or_else(|_| path.to_owned());
        let absolute_map = absolute(path);
        let absolute_root = absolute(root);
        let map_path = absolute_map.strip_prefix(&absolute_root).unwrap_or(path);
        let map_path = map_path
            .to_str()
            .ok_or_else(|| InvalidData("non-UTF-8 map path".into()))?
            .replace('/', "\\");
        let (entry, adv_flags) = match skirmish_options {
            // The Skirmish observer control is disabled. The 0x30 display
            // selector in the handoff is absent from the formal stat string.
            Some(options) => (LocalStartEntry::Skirmish, options & !0x30),
            None => (LocalStartEntry::LoadFile, 0x0200_8000),
        };
        let stats = build_map_stat_string_encoded(
            2,
            adv_flags,
            [width, height],
            hashes.rotate,
            &map_path,
            creator,
            Some(hashes.sha1),
        );
        let mut descriptor = [0; 0xb8];
        put_cstr(&mut descriptor[..0x20], name.as_bytes())
            .map_err(|e| InvalidData(format!("LOCAL_GAME: {e}")))?;
        put_cstr(&mut descriptor[0x30..0xb0], &stats)
            .map_err(|e| InvalidData(format!("statString: {e}")))?;
        descriptor[0xb0..0xb4].copy_from_slice(&PLAYER_CAPACITY.to_le_bytes());
        // E-0342 M/O: standard melee sets bit 3; fixed DotA keeps mode 1.
        let mode = if declared.custom_screen { 1u32 } else { 9u32 };
        descriptor[0xb4..].copy_from_slice(&mode.to_le_bytes());
        Ok(Self {
            entry,
            descriptor,
            player_name,
            slots,
            custom_screen: declared.custom_screen,
        })
    }

    pub(super) fn custom_screen(&self) -> bool {
        self.custom_screen
    }

    pub(super) fn local_player_slot(&self) -> i32 {
        self.slots.relay[LOCAL_RECORD_INDEX] as i32
    }

    pub(super) fn create(
        &self,
    ) -> Result<(LocalStartClient, LocalStartRouter, ChainRecord), StartError> {
        let result = StartError::Record;
        let id = LOOP_GAME_ID;
        // This in-process LOOP pair has one template, provider and allocated room.
        let template = LocalCreateTemplate {
            id,
            key: 0,
            provider_value: 0,
        };
        let mut client = LocalStartClient::new(self.entry, id);
        let mut router = LocalStartRouter::default();
        let inputs = LocalCreateInputs {
            player_capacity: PLAYER_CAPACITY,
            player_name: &self.player_name,
            player_data: &[0],
            descriptor: &self.descriptor,
        };
        let request = client
            .request_create(id, template.id, template.key, 0, &inputs)
            .and_then(wire)
            .ok_or_else(|| result("0x1d"))?;
        let reply = router
            .route_create_request(&request, Some(&template), [0; 16], |template| {
                Some(LocalCreateRoom {
                    id,
                    room_word: 0,
                    provider_value: template.provider_value,
                })
            })
            .and_then(wire)
            .ok_or_else(|| result("0x02"))?;
        let record = client
            .receive_create_packet(id, &reply, &inputs)
            .map_err(|_| result("0x10 encode"))?
            .ok_or_else(|| result("0x10"))?;
        Ok((client, router, record))
    }

    pub(super) fn start(
        mut self,
        driver: &mut FrameDriver<ClientHost>,
        submit_tick: u32,
        clear_glue: bool,
    ) -> Result<LocalMatchLoading, StartError> {
        let result = StartError::Record;
        let (mut client, mut router, record) = self.create()?;
        let id = LOOP_GAME_ID;
        driver.chain_mut().push_command_record(record);
        driver
            .act(|chain, host| chain.frame(host, 0))
            .map_err(|_| result("0x10 frame"))?;
        let pid = client
            .room()
            .ok_or_else(|| result("local player"))?
            .player_id;
        let session = &mut driver.chain_mut().world_mut().session;
        let local_slot = session.local_slot_0610;
        let session_record = session.record_mut(0).map_err(|_| result("session slot"))?;
        if session_record.state_0278 != state::JOINED || local_slot != SESSION_SLOT {
            return Err(result("0x10 join"));
        }

        if self.custom_screen {
            // E-0342 O: occupy the first declared user and retain its fixed fields.
            let slot = &mut self.slots.band.records[LOCAL_RECORD_INDEX];
            slot.player_id = pid;
            slot.download_percent = 100;
            slot.slot_status = 2;
        } else {
            if !self.slots.occupy_default_local_slot(LOCAL_RECORD_INDEX, pid, false) {
                return Err(result("local slot occupation"));
            }
            self.slots.computer_occupy_tail_arm();
        }
        let setup = encode_slot_record_band(
            &self.slots.band.records,
            submit_tick,
            self.slots.flags,
            self.slots.capacity,
        );
        if !session_record.submit_local_setup_band(setup) {
            return Err(result("0x10 setup submit"));
        }

        let request = client
            .request_countdown(
                self.entry.game_create_delivery_code(),
                1,
                local_slot,
                SESSION_SLOT,
            )
            .and_then(wire)
            .ok_or_else(|| result("0x20"))?;
        for reply in router.route_countdown(&request) {
            let record = wire(reply)
                .and_then(|reply| client.receive_countdown(id, &reply))
                .ok_or_else(|| result("0x0a/0x0b"))?;
            driver.chain_mut().push_command_record(record);
        }
        driver
            .act(|chain, host| chain.frame(host, 0))
            .map_err(|_| result("0x1b frame"))?;
        if driver.chain().world().session_gate_state() != state::STATE_3 {
            return Err(result("0x1b state"));
        }

        let player_slot = self.local_player_slot() as u8;
        let session_record = driver
            .chain_mut()
            .world_mut()
            .session
            .record_mut(0)
            .map_err(|_| result("setup slot"))?;
        if self.custom_screen {
            // E-0342 O: the joined fill index is replaced by the plain slot
            // at the local setup transition into state 3.
            session_record.net_slot_02dc = player_slot;
        }
        let setup = session_record
            .setup_band()
            .ok_or_else(|| result("setup read"))?;
        let band = decode_slot_record_band(setup).ok_or_else(|| result("setup decode"))?;
        let records = band.slots;
        let capacity = band.capacity;
        let net_slot = session_record.net_slot_02dc;
        if records.len() != self.slots.band.records.len()
            || capacity != self.slots.capacity
            || !validate_slot_records(&records, capacity)
        {
            return Err(result("setup validation"));
        }
        let slots: Vec<_> = self.slots.relay[..records.len()]
            .iter()
            .map(|&slot| slot as i32)
            .collect();
        driver.chain_mut().install_slot_record_band(SlotRecordBand {
            active_count: slots.len() as u8,
            capacity,
            band_count: records.len() as u32,
            player_lookup: [(pid, net_slot)].into(),
            records,
            slots,
        });
        let started = driver
            .act(|chain, host| chain.service_world_start_request(host, true, 0, 0))
            .ok_or_else(|| result("0x1b start request"))?;
        match started {
            Ok(_) => {}
            Err(ChainStartError::Live(war3::live_state::ChainLiveError::NotInGameMode {
                value: 0,
            })) if driver.chain().world().world_started() => {}
            Err(ChainStartError::Entry(error)) => return Err(StartError::Entry(error)),
            Err(_) => return Err(result("0x1b world start")),
        }
        let edge = client
            .into_loading()
            .ok_or_else(|| result("loading stage"))?;
        driver.host_mut().local_game_ready = LocalGameReady::Subscribed { clear_glue };
        Ok(LocalMatchLoading { router, edge, custom_screen: self.custom_screen })
    }
}

/// Feed the active local participant's outbox back into the frame driver.
/// The in-process transport uses the participant ID as its batch key.
pub(super) fn command_flush(chain: &WorldEntryChain) -> Option<OutboxFlushSpec> {
    if !chain.session().phase().is_in_game()
        || !matches!(
            chain.world().session_gate_state(),
            state::PLAYING | state::PAUSING | state::PAUSED
        )
    {
        return None;
    }
    let session = &chain.world().session;
    let net_slot = session.record(session.local_slot()?).ok()?.net_slot_02dc;
    let sender = session_player_sender(net_slot)?;
    let band = chain.slot_record_band()?;
    let pid = band
        .records
        .iter()
        .zip(&band.slots)
        .find_map(|(record, &slot)| {
            (slot == chain.script_local_player_slot()
                && record.slot_status == 2
                && record.is_computer == 0
                && !record.is_observer_slot()
                && record.player_id != 0
                && band.player_lookup.get(&record.player_id) == Some(&net_slot))
            .then_some(record.player_id)
        })?;
    Some(OutboxFlushSpec {
        frame: SUBCODE_TIME_SLOT,
        sender_key: pid,
        sender,
        pump_flag: true,
    })
}

fn put_cstr(target: &mut [u8], value: &[u8]) -> Result<(), String> {
    if value.is_empty() || value.len() >= target.len() || value.contains(&0) {
        return Err(format!(
            "invalid string of {} bytes (capacity {})",
            value.len(),
            target.len()
        ));
    }
    target[..value.len()].copy_from_slice(value);
    Ok(())
}

fn wire(packet: TcpW3gsPacket) -> Option<TcpW3gsPacket> {
    let bytes = packet.encode();
    let (op, payload, consumed) = try_split_frame(&bytes).ok()??;
    (consumed == bytes.len()).then_some(())?;
    TcpW3gsPacket::decode(op, &payload)
}

#[derive(Debug)]
pub(super) enum StartError {
    Entry(war3::world_entry::EntryStartError),
    Record(&'static str),
}

pub(super) struct LocalMatchLoading {
    router: LocalStartRouter,
    edge: LocalReadyEdge,
    pub(super) custom_screen: bool,
}

impl LocalMatchLoading {
    pub(super) fn headless_screen(&self, driver: &FrameDriver<ClientHost>) -> LoadingScreenRt {
        let mut loading = LoadingScreenRt::new(0.0);
        loading.loading_active = self.custom_screen;
        loading.bind_completion_slot(driver.chain().world().session.local_slot_0610);
        loading.pump_case1(0.0, 0, Case1FlapWalk::stable(self.custom_screen, false));
        loading
    }

    /// The synchronous entry has no visual assets. Its CLoading case 1 uses the
    /// non-custom block D, also used by the standard-map window.
    pub(super) fn synchronous_report(driver: &FrameDriver<ClientHost>) -> Option<i32> {
        let mut loading = LoadingScreenRt::new(0.0);
        loading.bind_completion_slot(driver.chain().world().session.local_slot_0610);
        loading.pump_case1(0.0, 0, Case1FlapWalk::stable(false, true));
        loading.take_completion_report()
    }

    pub(super) fn report(&mut self, driver: &mut FrameDriver<ClientHost>, slot: i32) -> bool {
        let chain = driver.chain_mut();
        let Some(packet) = chain
            .report_local_loading_complete(&mut self.edge, slot)
            .and_then(wire)
        else {
            return false;
        };
        let Some(receipt) = self.router.route_loaded(&packet).and_then(wire) else {
            return false;
        };
        let outcome = chain.receive_player_loaded(&mut self.edge, &receipt, |pid| {
            println!("LOCAL-PLAYER-LOADED slot={slot} pid={pid}");
        });
        outcome == Some(LocalReadyEdgeOutcome::Queued)
    }
}
