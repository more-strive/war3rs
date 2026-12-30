//! 世界入口链验收（E-0231 刀5·纯消费）：「主菜单 → 地图装载 → 世界初始化 →
//! GameTick」接缝的最小 headless 状态机测试。
//!
//! 证据（在库，零新取证）：
//! - E-0231 事实A（world_start 十三段）/事实D（时钟泵 25ms turn/5ms 子步）/
//!   事实F（CNetSession 状态机+开跑站 FUN_6f310900 走时门）/事实I①（CNetData
//!   ctor 速度 1/1 初值）+新沿留（开跑站触发源/时间戳源 FUN_6f14cd40/未决①
//!   世界模拟本体）；
//! - E-0212/E-0228（装载链与失败面；Booty Bay 真档语料）；
//! - E-0213 面②/③（暂停命令对/两域状态面）+E-0206/E-0104（Live 观测纪律）；
//! - E-0210/E-0219（出站缓冲/命令泵链语境）；
//! - E-0229（装载门位与 Play 请求形语境）。
//!
//! **边界声明**：本套件证明的是**工程接缝**（headless 状态机可推进）——地图
//! 数据可读、世界初始化可完成、GameTick 可推进、输入命令可入队、不可玩缺口
//! 在册恒假。不宣称真实对局/可玩：世界模拟本体=Pending、单位移动/寻路/战斗
//! 伤害/AI=Unsupported（world_events 登记单一源）；实体快照（world_entities
//! 放置面/war3map.doo）=静态审计对象（面六），本链不接入 tick。
//!
//! 语料门：war3.mpq（Booty Bay 真档链）缺失即 panic（基准必在）。

mod common;

#[path = "world_entry_e0231/local_ready_removal.rs"]
mod local_ready_removal;

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use war3::camstate;
use war3::entity_store::DooFamilyBands;
use war3::game_input::source::{InputOrigin, SourcedInput};
use war3::game_input::{InputEvent, KeyKind, PanReadings, ACTIVATE_GATE_OPEN};
use war3::game_session::{self, CommandResult, LoadPolicy, SessionCommand, StartOutcome};
use war3::glue::ingame::{Phase, PAUSE_EMIT, RESUME_EMIT};
use war3::netcmd::SendGateReadings;
use war3::netsession::{state, DESCRIPTOR_DWORDS};
use war3::objdb::{EffectChain, UnitObjDb};
use war3::tick_runtime::{JournalOp, WorldTickHost};
use war3::world_entry::{ChainPhase, EntryStartError, FrameBlocked, WorldEntryChain};
use war3::world_prelude::{DooOutcomeKind, ObjectSlotState};
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// war3.mpq 档内 (2)BootyBay.w3m 提取到临时盘（game_session_live 同法；序号
/// 唯一路径防并行互踩——dc90daa5 收口口径）。
fn booty_path(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("world_entry_booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

/// 装载完成的会话（Booty Bay；LoadSession 全链=接缝上游）。
fn loaded_session(tag: &str) -> game_session::GameSession {
    let tmp = booty_path(tag);
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    }
}

/// 入口链（2 槽、本机槽 1——跳过自适应支；同 world_runtime 测试基线）。
fn mk_chain(tag: &str) -> WorldEntryChain {
    WorldEntryChain::new(loaded_session(tag), NonZeroUsize::new(2).unwrap(), 1)
}

/// E-0344 事实 4/P5、E-0325 事实⑦：Booty Bay 本机槽 0、pid 1 的完成握手。
#[test]
fn local_ready_booty_bay_loading_report_and_receipt() {
    use war3::glue::w3gs::{try_split_frame, TcpW3gsPacket};
    use war3::world_entry::local_ready::{
        client_stage, LocalReadyEdge, LocalReadyEdgeOutcome, LocalReadyParticipant,
    };

    let mut chain = WorldEntryChain::new(
        loaded_session("local_ready"),
        NonZeroUsize::new(2).unwrap(),
        0,
    );
    let pid = 1;
    let player = LocalReadyParticipant::new(pid, false);
    let stage = client_stage::LOAD_READY_CHECK;
    let mut creating = LocalReadyEdge::before_local_report(4, Some(pid), [player]);
    let mut missing_local = LocalReadyEdge::before_local_report(stage, None, []);
    let mut empty = LocalReadyEdge::before_local_report(stage, Some(pid), []);
    let mut edge = LocalReadyEdge::before_local_report(stage, Some(pid), [player]);
    let ack_bytes = [0xf7, 0x08, 5, 0, pid];
    let (opcode, payload, consumed) = try_split_frame(&ack_bytes).unwrap().unwrap();
    assert_eq!(consumed, ack_bytes.len());
    let ack = TcpW3gsPacket::decode(opcode, &payload).unwrap();
    let unexpected = |_| panic!("rejected receipts must not notify observers");

    assert_eq!(chain.report_local_loading_complete(&mut creating, 0), None);
    assert_eq!(
        chain.consume_local_ready_edge(&mut creating),
        LocalReadyEdgeOutcome::Inactive { stage: 4 }
    );
    assert_eq!(
        chain.receive_player_loaded(&mut creating, &ack, unexpected),
        None
    );
    assert_eq!(
        chain.report_local_loading_complete(&mut missing_local, 0),
        None
    );
    assert_eq!(chain.report_local_loading_complete(&mut edge, 1), None);
    assert_eq!(
        chain.receive_player_loaded(&mut edge, &ack, unexpected),
        None
    );

    assert!(chain.report_local_loading_complete(&mut empty, 0).is_some());
    assert_eq!(
        chain.receive_player_loaded(&mut empty, &ack, unexpected),
        None
    );
    let report = chain.report_local_loading_complete(&mut edge, 0).unwrap();
    assert_eq!(report.encode(), [0xf7, 0x23, 4, 0]);
    assert_eq!(chain.report_local_loading_complete(&mut edge, 0), None);
    assert_eq!(
        chain.receive_player_loaded(&mut edge, &report, unexpected),
        None
    );
    assert_eq!(edge.participants(), [player]);
    assert!(chain.command_chain().is_empty());

    let mut notified = Vec::new();
    assert_eq!(
        chain.receive_player_loaded(&mut edge, &ack, |pid| notified.push(pid)),
        Some(LocalReadyEdgeOutcome::Queued)
    );
    assert_eq!(notified, [pid]);
    assert_eq!(edge.participants(), [LocalReadyParticipant::new(pid, true)]);
    assert_eq!(edge.stage_0130(), client_stage::ALL_LOADED_FIRED);
    assert_eq!(
        chain.receive_player_loaded(&mut edge, &ack, unexpected),
        None
    );
    assert_eq!(chain.report_local_loading_complete(&mut edge, 0), None);
    let records = chain.command_chain().records();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].frame, 0x1c);
    assert_eq!(records[0].data, [1, 0, 0, 0]);
    assert_eq!(records[0].slot, 0x1c);
    assert!(records[0].pump_flag);
    chain.frame(&mut FullHost::default(), 0).unwrap();
    let route = chain.chain_routes().last().unwrap();
    assert_eq!(route.slot, 0);
    assert_eq!(route.state_after, state::NONE);
}

/// E-0342 I/J/M，E-0344 P5。两条 142B 期望散列取自 Booty Bay 两路实录
/// 的活动 0x10 队首（1.520076s / 9.150357s）。输入只取构包所用字段。
#[test]
fn local_start_booty_bay_create_and_countdown_records() {
    use std::num::NonZeroU32;
    use war3::glue::w3gs::{try_split_frame, LocalCreateReply, TcpW3gsPacket};
    use war3::live_state::ChainLiveError;
    use war3::netcmd::chain::EVENT_FLAG_PARSED;
    use war3::world_entry::local_ready::{LocalReadyEdgeOutcome, LocalReadyParticipant};
    use war3::world_entry::local_start::{
        route_countdown_request, LocalCreateInputs, LocalCreateRoom, LocalCreateTemplate,
        LocalStartClient, LocalStartEntry, LocalStartRouter,
    };
    use war3::world_entry::{ChainRouteOutcome, ChainStartError};

    let game_id = NonZeroU32::new(1).unwrap();
    let unrelated_id = NonZeroU32::new(2).unwrap();
    let template = LocalCreateTemplate {
        id: NonZeroU32::new(3).unwrap(),
        key: 7,
        provider_value: 9,
    };
    let allocated_room = || LocalCreateRoom {
        id: NonZeroU32::new(4).unwrap(),
        room_word: 11,
        provider_value: template.provider_value,
    };
    let peer_addr = *b"0123456789abcdef";
    let through_wire = |packet: TcpW3gsPacket| {
        let wire = packet.encode();
        let (op, payload, consumed) = try_split_frame(&wire).unwrap().unwrap();
        assert_eq!(consumed, wire.len());
        TcpW3gsPacket::decode(op, &payload).unwrap()
    };
    let common_stats =
        b"\xa1\x01\xa9I\x01C\xbf\xed_Mkaqs]Cos\x8dqus])3)\xadCoouyCa\xbby/w3m\x01W\xa3osm\x65Eei\xd1u\x01\x01\x97\x07\xfdcUGG}\x17\xdf\xdf-3\x19\xe5\xa7\x09\xc5]9\x01\xe7M";
    let cases = [
        (
            LocalStartEntry::Skirmish,
            0x0e,
            b"\x01\x03I\x07\x01\x01",
            "cc8807dc68553dbfdc3ce0343a10fa35d02f466e35e3cd5ea0c7344ab191f24a",
            1,
        ),
        (
            LocalStartEntry::LoadFile,
            1,
            b"\x01\x03\x01\x81\x01\x03",
            "1d52e2724c5418b56da99ab7bdaf1430fce2be5414cd188e9f27f41bb0237d4b",
            2,
        ),
    ];
    for (entry, delivery_code, stat_prefix, expected_sha, router_initial_stage) in cases {
        let mut descriptor = [0; 0xb8];
        let game_name = "当地局域网内的游戏".as_bytes();
        descriptor[..game_name.len()].copy_from_slice(game_name);
        descriptor[0x30..0x36].copy_from_slice(stat_prefix);
        descriptor[0x36..0x36 + common_stats.len()].copy_from_slice(common_stats);
        descriptor[0xb0..0xb4].copy_from_slice(&12u32.to_le_bytes());
        descriptor[0xb4..].copy_from_slice(&9u32.to_le_bytes());
        let inputs = LocalCreateInputs {
            player_capacity: 12,
            player_name: b"WorldEdit\0\0\0\0\0\0\0",
            player_data: &[0],
            descriptor: &descriptor,
        };
        let mut client = LocalStartClient::new(entry, game_id);
        assert!(client.request_countdown(delivery_code, 1, 0, 0).is_none());
        assert!(client
            .request_create(unrelated_id, template.id, template.key, 0, &inputs)
            .is_none());
        let request = through_wire(
            client
                .request_create(game_id, template.id, template.key, 0, &inputs)
                .unwrap(),
        );
        let TcpW3gsPacket::LocalCreateRequest(request_fields) = &request else {
            panic!("expected local create request");
        };
        assert_eq!(request_fields.client_game_id, game_id.get());
        let mut router = LocalStartRouter::default();
        assert!(router
            .route_countdown(&TcpW3gsPacket::CountdownRequest(0))
            .is_empty());
        let mut wrong_key = request_fields.clone();
        wrong_key.template_key += 1;
        let rejected = TcpW3gsPacket::LocalCreateRejected;
        for (packet, found) in [
            (&request, None),
            (
                &TcpW3gsPacket::LocalCreateRequest(wrong_key),
                Some(&template),
            ),
        ] {
            assert_eq!(
                router.route_create_request(packet, found, peer_addr, |_| {
                    panic!("template must match before creating a room")
                }),
                Some(rejected.clone())
            );
        }
        assert_eq!(
            router.route_create_request(&request, Some(&template), peer_addr, |_| None),
            Some(rejected.clone())
        );
        assert_eq!(
            router.route_create_request(&request, Some(&template), peer_addr, |_| {
                Some(LocalCreateRoom {
                    provider_value: 0,
                    ..allocated_room()
                })
            }),
            Some(rejected.clone())
        );
        assert!(client
            .receive_create_packet(game_id, &through_wire(rejected), &inputs)
            .unwrap()
            .is_none());

        let reply_packet = through_wire(
            router
                .route_create_request(&request, Some(&template), peer_addr, |_| {
                    Some(allocated_room())
                })
                .unwrap(),
        );
        let TcpW3gsPacket::LocalCreateReply(reply) = reply_packet else {
            panic!("expected local create reply");
        };
        assert_eq!(reply.room_id, allocated_room().id.get());
        assert_eq!(reply.room_word, allocated_room().room_word);
        assert_eq!(reply.peer_addr, peer_addr);
        assert_eq!(reply.player_id, 1);
        assert!(router
            .route_create_request(&request, Some(&template), peer_addr, |_| {
                panic!("the flow already belongs to a room")
            })
            .is_none());
        for (flow_id, pid) in [(unrelated_id, 1), (game_id, 0), (game_id, 13)] {
            let packet = TcpW3gsPacket::LocalCreateReply(LocalCreateReply {
                player_id: pid,
                ..reply
            });
            assert!(client
                .receive_create_packet(flow_id, &packet, &inputs)
                .unwrap()
                .is_none());
            assert_eq!(client.room(), None);
        }
        let invalid = LocalCreateInputs {
            player_name: b"1234567890123456",
            ..inputs
        };
        assert!(client
            .receive_create_packet(game_id, &reply_packet, &invalid)
            .is_err());
        assert_eq!(client.room(), None);
        assert_eq!(client.stage(), 1);

        let create = client
            .receive_create_packet(game_id, &reply_packet, &inputs)
            .unwrap()
            .unwrap();
        assert_eq!(client.stage(), 4);
        assert_eq!(client.room(), Some(reply));
        assert!(client
            .receive_create_packet(game_id, &reply_packet, &inputs)
            .unwrap()
            .is_none());
        assert!(client
            .request_create(game_id, template.id, template.key, 0, &inputs)
            .is_none());
        assert_eq!(
            (create.frame, create.slot, create.pump_flag),
            (0x10, 0x10, true)
        );
        assert_eq!(create.data.len(), 142);
        let sha = common::sha256(&create.data)
            .map(|byte| format!("{byte:02x}"))
            .join("");
        assert_eq!(sha, expected_sha, "{entry:?} 活动 0x10 队首");

        let mut chain = WorldEntryChain::new(
            loaded_session("local_start"),
            NonZeroUsize::new(2).unwrap(),
            0,
        );
        let mut host = FullHost::default();
        for len in (0..create.data.len()).filter(|&len| len != 4) {
            let mut truncated = create.clone().with_event_flags(EVENT_FLAG_PARSED);
            truncated.data.truncate(len);
            chain.push_command_record(truncated);
        }
        let mut oversized_blob = create.clone();
        // kind(4) + pid(1) + "WorldEdit\0"(10)。
        oversized_blob.data[15] = 9;
        chain.push_command_record(oversized_blob);
        chain.frame(&mut host, 0).unwrap();
        assert_eq!(chain.chain_routes().len(), create.data.len());
        for route in chain.chain_routes() {
            assert!(matches!(
                route.outcome,
                ChainRouteOutcome::ParseError { .. }
            ));
            assert_eq!(route.state_after, state::NONE);
        }
        assert_eq!(chain.in_game_0610(), 0);

        // 完整记录仅按载荷尾旗选槽，外部显式诊断位不能覆盖。
        chain.push_command_record(create.clone().with_event_flags(EVENT_FLAG_PARSED));
        chain.frame(&mut host, 0).unwrap();
        assert_eq!(chain.world().session_gate_state(), state::JOINED);
        let record = chain.world().session.record(0).unwrap();
        assert_eq!(
            (record.joined_0288, record.flag_028c, record.net_slot_02dc),
            (1, 1, 0x80)
        );
        let stored_descriptor: Vec<u8> = record
            .descriptor_013c
            .iter()
            .flat_map(|word| word.to_le_bytes())
            .collect();
        assert_eq!(stored_descriptor, descriptor);
        assert_eq!(chain.world_start_requests(), 0);
        assert_eq!(chain.in_game_0610(), 0);
        assert_eq!(chain.world().session.local_slot_0610, 0);
        let event = chain.command_chain().event_journal().last().unwrap();
        assert_eq!(event.pump_slot, 0);
        assert_eq!(event.event_flags, 9);

        let mut flagged_create = create;
        let flag_offset = flagged_create.data.len() - 8;
        flagged_create.data[flag_offset + 1] |= 1;
        flagged_create.data[4] = 2;
        let mut flagged_chain = WorldEntryChain::new(
            loaded_session("local_start_flagged"),
            NonZeroUsize::new(2).unwrap(),
            0,
        );
        flagged_chain.push_command_record(flagged_create);
        flagged_chain.frame(&mut host, 0).unwrap();
        assert_eq!(flagged_chain.world().session_gate_state(), state::JOINED);
        assert_eq!(flagged_chain.in_game_0610(), 1);
        assert_eq!(flagged_chain.world().session.local_slot_0610, 1);
        assert_eq!(
            flagged_chain
                .world()
                .session
                .record(0)
                .unwrap()
                .net_slot_02dc,
            0x81
        );
        assert_eq!(client.request_countdown(delivery_code ^ 1, 1, 0, 0), None);
        assert_eq!(client.request_countdown(delivery_code, 2, 0, 0), None);
        assert_eq!(client.request_countdown(delivery_code, 1, 1, 0), None);
        let request = client
            .request_countdown(
                delivery_code,
                event.kind.unwrap(),
                i32::from(event.pump_slot),
                0,
            )
            .unwrap();
        let wire = request.encode();
        assert_eq!(wire, [0xf7, 0x20, 8, 0, 0, 0, 0, 0]);
        let (opcode, payload, size) = try_split_frame(&wire).unwrap().unwrap();
        assert_eq!(size, wire.len());
        assert_eq!(TcpW3gsPacket::decode(opcode, &payload[..3]), None);
        let request = TcpW3gsPacket::decode(opcode, &payload).unwrap();

        let mut router_stage = router_initial_stage;
        assert!(route_countdown_request(&mut router_stage, false, false, &request).is_empty());
        assert!(route_countdown_request(&mut router_stage, true, true, &request).is_empty());
        assert_eq!(router_stage, router_initial_stage);
        let replies = route_countdown_request(&mut router_stage, true, false, &request);
        let expected: &[_] = if router_initial_stage < 2 {
            &[TcpW3gsPacket::CountdownStart, TcpW3gsPacket::CountdownEnd]
        } else {
            &[TcpW3gsPacket::CountdownEnd]
        };
        assert_eq!(replies, expected);
        assert_eq!(router_stage, 3);
        assert!(route_countdown_request(&mut router_stage, true, false, &request).is_empty());
        assert!(router
            .route_loaded(&TcpW3gsPacket::GameLoadedSelf)
            .is_none());
        let replies = router.route_countdown(&request);
        assert_eq!(
            replies,
            [TcpW3gsPacket::CountdownStart, TcpW3gsPacket::CountdownEnd]
        );
        assert!(router.route_countdown(&request).is_empty());
        let replies = replies.into_iter().map(through_wire).collect::<Vec<_>>();
        for reply in &replies {
            assert!(client.receive_countdown(unrelated_id, reply).is_none());
            let record = client.receive_countdown(game_id, reply).unwrap();
            let (frame, stage) = if *reply == TcpW3gsPacket::CountdownStart {
                (0x1a, 5)
            } else {
                (0x1b, 6)
            };
            assert_eq!(client.stage(), stage);
            assert_eq!(
                (record.frame, record.slot, record.pump_flag),
                (frame, frame, true)
            );
            assert_eq!(record.data, [1, 0, 0, 0]);
            assert!(client.receive_countdown(game_id, reply).is_none());
            chain.push_command_record(record);
        }
        assert!(client.request_countdown(delivery_code, 1, 0, 0).is_none());
        chain.frame(&mut host, 25).unwrap();
        assert_eq!(chain.world().session_gate_state(), state::STATE_3);
        assert_eq!(chain.world_start_requests(), 1);
        assert_eq!(
            chain
                .service_world_start_request(&mut host, true, 0, 0)
                .unwrap()
                .unwrap_err(),
            ChainStartError::Live(ChainLiveError::NotInGameMode { value: 0 })
        );
        assert!(chain.world().world_started());

        let mut loading = client.into_loading().unwrap();
        assert_eq!(
            loading.participants(),
            [LocalReadyParticipant::new(1, false)]
        );
        let report = chain
            .report_local_loading_complete(&mut loading, 0)
            .unwrap();
        assert_eq!(report, TcpW3gsPacket::GameLoadedSelf);
        let report = through_wire(report);
        let receipt = through_wire(router.route_loaded(&report).unwrap());
        assert_eq!(
            receipt,
            TcpW3gsPacket::PlayerLoaded {
                slot: reply.player_id
            }
        );
        assert!(router.route_loaded(&report).is_none());
        assert_eq!(
            chain.receive_player_loaded(&mut loading, &receipt, |pid| assert_eq!(pid, 1),),
            Some(LocalReadyEdgeOutcome::Queued)
        );
        chain.frame(&mut host, 50).unwrap();
        assert_eq!(chain.world().session_gate_state(), state::PLAYING);
        chain.frame(&mut host, 75).unwrap();
        assert!(chain.ticks().clock.game_ms_1c70 > 0);
    }
}

/// 合并 host：worldstart 全门放行（rate=0 档）+ tick 宿主信用供给 25/可暂停。
#[derive(Default)]
struct FullHost {
    game_ticks_seen: usize,
    hud_frames: usize,
    /// 事实G 消费者门读数（CGameUI 在场/定时器门/二跳/批处理门）——默认关。
    consumer_gates: bool,
}

impl WorldStartHost for FullHost {
    fn world_init(&mut self) -> bool {
        true
    }
    fn gate_flag(&mut self) -> bool {
        true
    }
    fn session_switch_reset(&mut self) -> bool {
        true
    }
    fn gate_0x104(&mut self) -> bool {
        true
    }
    fn mapset_ready(&mut self) -> bool {
        true
    }
    fn jass_session(&mut self, _arg: u32, _extras_ok: bool) -> bool {
        true
    }
    fn rate_idx_param(&mut self) -> u32 {
        0 // 速率档 0：每 turn 3 子步（RATE_TABLE[0]=3）
    }
    fn probe_0210a0(&mut self) -> bool {
        true
    }
    fn cgameui_present(&mut self) -> bool {
        true
    }
    fn in_game_mode(&mut self) -> bool {
        true
    }
    fn gfx_adapter_ok(&mut self) -> bool {
        true
    }
    fn has_pending_result(&mut self) -> bool {
        false
    }
}

impl WorldTickHost for FullHost {
    fn can_pause(&mut self, _who: u8) -> bool {
        true
    }
    fn command_chain_step(&mut self) -> Option<i32> {
        Some(25) // 记录链信用 25ms/步（有限供给——枯竭断环形态可复现）
    }
    fn cgameui_present(&mut self) -> bool {
        self.consumer_gates
    }
    fn idle_second_hop_armed(&mut self) -> bool {
        self.consumer_gates
    }
    fn cgameui_258_zero(&mut self) -> bool {
        self.consumer_gates
    }
    fn timer_batch_gate_3c(&mut self) -> bool {
        self.consumer_gates
    }
    fn timer_gate_38(&mut self) -> bool {
        self.consumer_gates
    }
    fn command_pump(&mut self, _event: war3::worldclock::ClockEvent) {
        self.game_ticks_seen += 1;
    }
    fn hud_refresh(&mut self, cause: war3::tick_runtime::HudRefreshCause) {
        self.hud_frames += 1;
        let _ = cause;
    }
}

/// F3 开跑合法链：join→state3→playing（站体单一源；触发源已证=记录流 0x1c GameReady 类键 0x4009007f·显式注入纪律沿守）。
fn open_gate(chain: &mut WorldEntryChain, host: &mut FullHost) {
    let desc = [0u32; DESCRIPTOR_DWORDS];
    assert!(chain.net_join(host, 0, 1, true, &desc, 1, 7).unwrap());
    assert!(chain.net_event_state3(host, 0, 1).unwrap());
    assert!(chain.net_event_playing(host, 0, 1).unwrap());
    assert!(chain.world().clock_gate_open());
    assert_eq!(chain.world().session_gate_state(), state::PLAYING);
}

// ===== 面一：地图数据可读 + 链采纳 =====

/// 装载链产物（真档语料）数据面齐全：元数据/玩家/地形/脚本四读数 + 采纳后
/// ctor 速度初值 1/1（事实I①）+ 相位 WaitWorld。
#[test]
fn map_data_readable_and_chain_adopts_loaded_session() {
    let chain = mk_chain("adopt");
    let hud = chain.hud_snapshot();
    assert_eq!(hud.phase, Phase::WaitWorld);
    assert_eq!(hud.map_name, "Booty Bay", "HM3W 容器名在档");
    assert!(hud.player_count > 0, "w3i 玩家项非空");
    assert!(chain.session().terrain().is_some(), "w3e 地形可读");
    assert!(chain.session().script().is_some(), "war3map.j 在档");
    assert_eq!(chain.chain_phase(), ChainPhase::WaitWorld);
    // CNetData ctor 速度初值（事实I①；CRT 零初值校正）。
    assert_eq!(chain.world().clock.speed_num_22b4, 1);
    assert_eq!(chain.world().clock.speed_den_22b8, 1);
    // 未开任何接缝：世界编排未过终门、走时门关。
    assert!(!chain.world().world_started());
    assert!(!chain.world().clock_gate_open());
    // HUD 消费面=会话快照只读透传。
    assert_eq!(chain.hud_snapshot(), chain.session().hud_snapshot());
}

// ===== 面二：世界初始化可完成（接缝①） =====

/// begin_world 过终门=WorldInitialized；**glue 相位机不动**（两域分立）——
/// 相位史无 Live（Live 恒走 live_state 观测门）；失败面=六短路点透传。
#[test]
fn world_init_seam_completes_and_keeps_glue_phase_machine_separate() {
    let mut chain = mk_chain("init");
    let mut host = FullHost::default();
    chain
        .begin_world(&mut host, true, 0xaa, 0xbb)
        .expect("全门放行应过终门");
    assert!(chain.world().world_started());
    assert_eq!(chain.chain_phase(), ChainPhase::WorldInitialized);
    // 相位机分立断言：session 相位/相位史零 Live。
    assert_eq!(chain.session().phase(), Phase::WaitWorld);
    assert!(!chain.session().phase_history().contains(&Phase::Live));
    assert!(chain.session().live_entry().is_none());
    // 速率档施加（第 12 段 FUN_6f30f6e0；rate_param=0）。
    assert_eq!(chain.world().clock.rate_idx_22a8, 0);
    assert_eq!(chain.world().clock.rate_scale_22ac, 0.6); // |3|/5.0
                                                          // 成功写面（worldstart 尾体三旗+旗标位，经 world_runtime 单一源）。
    assert_eq!(chain.world().game.started_0324, 1);
    assert_ne!(chain.world().game.session.flags_0038 & 0x80000, 0);

    // 失败面：世界初始化本体返 0（第 6 段短路；已执行段状态写保留）。
    let mut chain2 = mk_chain("init_fail");
    struct WorldInitFail;
    impl WorldStartHost for WorldInitFail {
        fn world_init(&mut self) -> bool {
            false
        }
    }
    let mut fh = WorldInitFail;
    match chain2.begin_world(&mut fh, true, 0, 0) {
        Err(EntryStartError::Failed(war3::worldstart::WorldStartFailure::WorldInit)) => {}
        other => panic!("应 WorldInit 短路，得 {other:?}"),
    }
    assert_eq!(chain2.chain_phase(), ChainPhase::WaitWorld);
}

// ===== 面三：GameTick 可推进（接缝②③）+ Paused/Exited =====

/// 走时门开后 frame(ts) 推进 GameTick（5ms 子步×RATE_TABLE[0]=3/turn）、
/// 暂停站→turn 边界 PAUSED→恢复站回 Playing、退出链后帧拒绝。
#[test]
fn game_tick_advances_playing_pause_turn_boundary_exit() {
    let mut chain = mk_chain("tick");
    let mut host = FullHost::default();

    // 门关帧：走时门未开，时钟早退（HUD 通知照发=每帧契约）。
    let r0 = chain.frame(&mut host, 10).unwrap();
    assert!(!r0.gate_open);
    assert_eq!(r0.cause.game_ticks, 0);
    assert_eq!(host.hud_frames, 1);

    // 接缝①+②：初始化过终门后开跑站链开门。
    chain.begin_world(&mut host, true, 0, 0).unwrap();
    open_gate(&mut chain, &mut host);
    assert_eq!(chain.chain_phase(), ChainPhase::Playing);
    // 两域分立核心断言：世界态 Playing，glue 相位仍 WaitWorld（非 Live）。
    assert_eq!(chain.session().phase(), Phase::WaitWorld);

    // 帧 1（ts=30）：预算 30=1 turn，缓冲 25→0，3 子步 15ms。
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    let r1 = chain.frame(&mut host, 30).unwrap();
    assert!(r1.gate_open);
    assert_eq!(r1.cause.game_ticks, 3, "RATE_TABLE[0]×因子 1=3 子步/turn");
    assert_eq!(r1.cause.idle_tick, true);
    assert_eq!(r1.top_up_grants, 0, "缓冲足额无需补给");
    assert_eq!(chain.ticks().clock.game_ms_1c70, 15);
    assert_eq!(host.game_ticks_seen, 3, "命令泵链通知（E-0219 链钩）");
    // journal 可审计：GameTick 派发+命令泵帧逐边在档。
    assert!(
        chain
            .ticks()
            .journal()
            .iter()
            .filter(|e| matches!(
                e.op,
                JournalOp::EventDispatched { .. } | JournalOp::CommandPumpFrame { .. }
            ))
            .count()
            >= 6
    );

    // 暂停站→PAUSING（投影仍 Playing——turn 边界前时钟照走）。
    assert!(chain.pause_station(&mut host, 0, 1, true).unwrap());
    assert_eq!(chain.chain_phase(), ChainPhase::Playing);
    // 帧 2（ts=60）：PAUSING 臂照派子步，turn 尾 5→6（StateWriteTurnTail）。
    let r2 = chain.frame(&mut host, 60).unwrap();
    assert_eq!(
        r2.cause.game_ticks, 3,
        "暂停在 turn 边界生效（E-0231 勘正③）"
    );
    assert_eq!(r2.top_up_grants, 1, "缓冲枯竭后信用补给一步");
    assert_eq!(chain.chain_phase(), ChainPhase::Paused);
    assert!(chain
        .ticks()
        .journal()
        .iter()
        .any(|e| matches!(e.op, JournalOp::StateWriteTurnTail { from: 5, to: 6 })));

    // 恢复站回 Playing。
    assert!(chain.unpause_station(&mut host, 0).unwrap());
    assert_eq!(chain.chain_phase(), ChainPhase::Playing);

    // 退出链（glue 离场三段）→ Exited；接缝拒绝（世界随会话终结）。
    match chain.session_mut().submit(SessionCommand::ExitToMenu) {
        CommandResult::Exited(phases) => assert_eq!(
            phases,
            vec![Phase::Ending, Phase::ScoreScreen, Phase::BackToGlue]
        ),
        other => panic!("应 Exited，得 {other:?}"),
    }
    assert_eq!(chain.chain_phase(), ChainPhase::Exited);
    assert_eq!(chain.frame(&mut host, 90), Err(FrameBlocked::SessionExited));
    assert_eq!(
        chain.begin_world(&mut host, true, 0, 0),
        Err(EntryStartError::SessionExited)
    );
}

// ===== 面四：输入命令能进入队列（输入接缝） =====

/// Space 激活链（press→release→click）经总线进**三队列**：会话命令面（submit
/// 发射+泵记录）、出站缓冲镜像（netcmd 门+条目）、镜头暂存队列（pan 钳制）；
/// 发射三元组 canon 对合（camstate/ingame 单一源）。
#[test]
fn input_commands_enter_session_outbox_and_camera_queues() {
    let mut chain = mk_chain("input");
    let readings = SendGateReadings::OPEN;

    // 镜头平移 tick（本地相机操作面，非 CNetCommand）→ 暂存队列——
    // 先于暂停发射喂入（面四三门链：暂停后平移冻结=正确行为，冻结锚随后专测）。
    // R335 定谳：x/y=目标缓存读数直通（无载荷钳——钳语义在累加器 min 0.5f）。
    let pan = InputEvent::CameraPanTick {
        x: 3000.0,
        y: -6000.0,
        readings: PanReadings {
            pan_enabled: true,
            occupied_user: false,
            quickpos_ring_empty: false,
            obj84_getter_zero: false,
        },
    };
    let rec = chain.feed_input(SourcedInput::host(pan), &readings);
    match &rec.outcome {
        war3::game_input::Outcome::PanCommand(p) => {
            assert_eq!(p.y, -6000.0, "y 目标缓存读数直通（无载荷钳）");
            assert_eq!(
                p.acc1.to_bits(),
                war3::camstate::PAN_PERIOD.to_bits(),
                "首步累加器=0.03f"
            );
        }
        other => panic!("应 PanCommand，得 {other:?}"),
    }
    assert_eq!(chain.input_bus_mut().camera().pending().len(), 1);
    let drained = chain.input_bus_mut().camera().drain();
    assert_eq!(drained.len(), 1);
    assert!(chain.input_bus_mut().camera().pending().is_empty());

    // press=登记（KeyDown，无命令）。
    let rec = chain.feed_input(
        SourcedInput::win32_key(0x20, KeyKind::Press, ACTIVATE_GATE_OPEN),
        &readings,
    );
    assert!(matches!(
        rec.outcome,
        war3::game_input::Outcome::KeyDown { .. }
    ));
    // release=激活完成→切换钮→submit(Pause)（WaitWorld=对局相位，合法窗）。
    let rec = chain.feed_input(
        SourcedInput::win32_key(0x20, KeyKind::Release, ACTIVATE_GATE_OPEN),
        &readings,
    );
    match &rec.outcome {
        war3::game_input::Outcome::ToggleSubmitted {
            direction, result, ..
        } => {
            assert_eq!(*direction, war3::game_input::ToggleDirection::Pause);
            assert!(matches!(result, CommandResult::Emitted(e) if *e == PAUSE_EMIT));
        }
        other => panic!("应 ToggleSubmitted(Pause)，得 {other:?}"),
    }
    assert!(chain.session().lifecycle().paused());
    // 已暂停态平移=面四冻结锚（E-0213：暂停冻结平移 tick 全链门）。
    let frozen = chain.feed_input(
        SourcedInput::host(InputEvent::CameraPanTick {
            x: 10.0,
            y: 10.0,
            readings: PanReadings {
                pan_enabled: true,
                occupied_user: false,
                quickpos_ring_empty: false,
                obj84_getter_zero: false,
            },
        }),
        &readings,
    );
    assert!(matches!(
        frozen.outcome,
        war3::game_input::Outcome::PanFrozen(war3::game_input::PanFreeze::Paused)
    ));

    // 出站缓冲镜像：条目 1=Pause（码/发送核 canon 对合）。
    assert_eq!(chain.input_bus_mut().outbox().len(), 1);
    let e0 = &chain.input_bus_mut().outbox().entries()[0];
    assert_eq!(e0.code, camstate::CMD_PAUSE);
    assert_eq!(e0.send_core_va, camstate::pause_vtables::FN_SEND_PAUSE);
    assert_eq!(e0.origin, InputOrigin::Win32Ring.label());

    // 再一轮 press/release：旗已置→Unpause 支（配对语义）。
    chain.feed_input(
        SourcedInput::win32_key(0x20, KeyKind::Press, ACTIVATE_GATE_OPEN),
        &readings,
    );
    let rec = chain.feed_input(
        SourcedInput::win32_key(0x20, KeyKind::Release, ACTIVATE_GATE_OPEN),
        &readings,
    );
    match &rec.outcome {
        war3::game_input::Outcome::ToggleSubmitted {
            direction, result, ..
        } => {
            assert_eq!(*direction, war3::game_input::ToggleDirection::Unpause);
            assert!(matches!(result, CommandResult::Emitted(e) if *e == RESUME_EMIT));
        }
        other => panic!("应 ToggleSubmitted(Unpause)，得 {other:?}"),
    }
    // 会话发射记录+出站缓冲+总线 ledger 三面收口。
    assert_eq!(
        chain.session().lifecycle().pause_emits(),
        &[PAUSE_EMIT, RESUME_EMIT]
    );
    assert_eq!(chain.input_bus_mut().outbox().len(), 2);
    assert_eq!(
        chain.input_bus_mut().outbox().entries()[1].code,
        camstate::CMD_UNPAUSE
    );
    let ledger = chain.input_bus().ledger();
    assert_eq!(
        ledger.len(),
        6,
        "pan/press/release(暂停)/frozen/press/release(恢复) 各一行"
    );
    assert!(matches!(
        ledger[0],
        war3::game_input::BusLedgerRow::PanQueued { .. }
    ));
    assert!(matches!(
        ledger[2],
        war3::game_input::BusLedgerRow::OutboundEnqueued { .. }
    ));
    assert!(matches!(
        ledger[3],
        war3::game_input::BusLedgerRow::PanFrozenNoted { .. }
    ));
    assert!(matches!(
        ledger[5],
        war3::game_input::BusLedgerRow::OutboundEnqueued { .. }
    ));
}

// ===== 面五：不可玩审计 + 接缝序独立 =====

/// 可玩性审计=world_events 登记单一源聚合：Pending/Unsupported 在册恒不可玩；
/// 世界初始化与开跑站**先后序未证**——接缝不强制 world_start 先行（两事实独立
/// 透出，world_runtime 投影口径）。
#[test]
fn playability_audit_and_gate_independence() {
    let mut chain = mk_chain("audit");
    let mut host = FullHost::default();

    // 审计：登记档单一源（切片同一）+缺口在册+恒不可玩。
    let audit = chain.playability();
    assert_eq!(
        audit.game_tick_consumers,
        war3::world_events::consumers_for(war3::worldclock::key::GAME_TICK)
    );
    assert!(!audit.playable(), "世界模拟本体 Pending 即不可玩");
    assert!(!audit.missing_inputs.is_empty());
    // 即便全接缝走通，审计不翻真（推进满链后复验）。
    chain.begin_world(&mut host, true, 0, 0).unwrap();
    open_gate(&mut chain, &mut host);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    chain.frame(&mut host, 30).unwrap();
    assert!(!chain.playability().playable());

    // 接缝序独立：新链先开跑站（未 begin_world）——门开事实独立透出。
    let mut chain2 = mk_chain("indep");
    let mut host2 = FullHost::default();
    open_gate(&mut chain2, &mut host2);
    assert!(chain2.world().clock_gate_open());
    assert!(
        !chain2.world().world_started(),
        "门开≠终门过（序未证不声称）"
    );
    assert_eq!(
        chain2.chain_phase(),
        ChainPhase::WaitWorld,
        "投影=初始化优先口径"
    );
    // 补 begin_world 后投影到 Playing（门开在档）。
    chain2.begin_world(&mut host2, true, 0, 0).unwrap();
    assert_eq!(chain2.chain_phase(), ChainPhase::Playing);
}

// ===== 面六：对局前置快照（世界初始化前的静态审计面） =====

/// 库侧装配输入（对象库/族带——标准带依赖安装根语料，链本体不持有环境）。
fn open_db() -> UnitObjDb {
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    UnitObjDb::load(&mut chain).expect("单位/物品族装载")
}

fn open_families() -> DooFamilyBands {
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    DooFamilyBands::load(&mut chain).expect("族带装载")
}

/// Booty Bay 前置快照五面：地图/尺寸（w3e 单一源 193×97+引擎 w−1/h−1 口径）/
/// 镜头初值（默认表常量+pan 复位事实+未决清单）/实体快照（doo 头 v7/9/2011+
/// 全记录过两段门=族带普查 1411+600+0）/输入链盘点（w3e·j·doo 在档、对战图
/// 对象七槽全缺=事实A12 静默跳过）。
#[test]
fn prelude_snapshot_assembles_map_size_camera_entities() {
    let mut chain = mk_chain("prelude");
    assert!(chain.prelude().is_none(), "未装配=None");
    let db = open_db();
    let families = open_families();
    chain.assemble_prelude(&db, &families);
    let p = chain.prelude().expect("装配后可查询");

    // 地图快照。
    assert_eq!(p.map.map_name, "Booty Bay");
    assert_eq!(p.map.w3i_version, 18, "RoC 家族 w3i 版本");
    assert!(p.map.player_count > 0);
    assert_eq!(p.map.origin, game_session::LoadOrigin::LoadFile);
    // 地图尺寸来源=w3e 单一源（引擎存储口径=ctx+0xb4/0xb8 存 w−1/h−1）。
    let size = p.size.expect("Booty Bay w3e 在档");
    assert_eq!((size.w3e_version, size.width, size.height), (11, 193, 97));
    assert_eq!(size.engine_dims(), (192, 96));
    assert_eq!(size.tile_count(), 193 * 97);
    let terrain = chain.session().terrain().expect("w3e 摘要在档");
    assert_eq!(p.map.tileset_letter, Some(terrain.tileset_letter));
    assert_eq!(p.map.tileset_flag, Some(terrain.tileset_flag));
    // 镜头初值=来源审计（camstate 默认表单一源+复位事实+未决三面）。
    assert_eq!(
        p.camera.target_distance_steps,
        &camstate::default_camera::TARGET_DISTANCE_STEPS
    );
    assert_eq!(p.camera.aoa, 90.0);
    assert_eq!(p.camera.fov, 5000.0);
    assert_eq!(p.camera.fov_bits, 0x459c_4000);
    assert!(
        p.camera.pan_cleared_at_world_start,
        "段12 镜头复位（E-0231 事实A）"
    );
    assert_eq!(p.camera.pending.len(), 3, "档位/起始位置/边界施加三未决");
    // 实体快照：doo 头（v7/子格式 9/2011 条）+全记录两段门通过。
    assert_eq!(
        p.entities
            .doo_header
            .map(|h| (h.version, h.sub_format, h.count)),
        Some((7, 9, 2011))
    );
    assert_eq!(
        p.entities.placed, 2011,
        "族带普查 1411+600+0（e0229 注记六）"
    );
    assert!(p.entities.rejected.is_empty());
    assert_eq!(p.entities.store.len(), 2011);
    // 输入链盘点。
    assert!(p.inputs.w3e && p.inputs.script);
    assert_eq!(p.inputs.doo, DooOutcomeKind::Loaded);
    assert!(
        p.inputs
            .object_slots
            .iter()
            .all(|s| matches!(s.state, ObjectSlotState::Absent)),
        "对战图零对象档（E-0212 事实A12）"
    );
    assert_eq!(p.inputs.object_slots.len(), 7, "描述符表七槽");
}

/// DotA 前置快照：定义门双通道（266 条 D 族经 w3d 修改表命中——事实X-1 +4 键位）
/// +重保护图脚本缺档形态（E-0228 事实⑤：产品面放宽必需门，has_script 如实
/// false）+对象档 3/7 在档（w3a/w3b/w3d——装载序钉值）。
#[test]
fn prelude_dota_definition_gate_uses_map_object_channel() {
    let src = Path::new(CORPUS).join("../DotA v6.83d.w3x");
    let blob = std::fs::read(&src).unwrap_or_else(|e| panic!("DotA 语料读取失败: {e}"));
    use std::sync::atomic::{AtomicU32, Ordering};
    static DOTAS: AtomicU32 = AtomicU32::new(0);
    let tmp = std::env::temp_dir().join(format!(
        "world_entry_dota_prelude_{}.w3m",
        DOTAS.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let policy = LoadPolicy {
        base_files: &["war3map.w3i", "war3map.w3e"],
    };
    let out = game_session::LoadSession::new(&tmp, policy).run();
    let _ = std::fs::remove_file(&tmp);
    let session = match out {
        StartOutcome::Started(s) => s,
        other => panic!("DotA 宽松必需门应成功入会话，得 {other:?}"),
    };
    let mut chain = WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
    let db = open_db();
    let families = open_families();
    chain.assemble_prelude(&db, &families);
    let p = chain.prelude().expect("装配后可查询");

    assert_eq!(p.map.map_name, "DotA v6.83d");
    assert!(!p.map.has_script, "重保护图无 war3map.j（E-0228 事实⑤）");
    let size = p.size.expect("DotA w3e 在档");
    assert_eq!((size.width, size.height), (129, 129));
    assert_eq!(
        p.entities
            .doo_header
            .map(|h| (h.version, h.sub_format, h.count)),
        Some((7, 11, 5198))
    );
    assert_eq!(p.entities.placed, 5198);
    assert!(
        p.entities.rejected.is_empty(),
        "266 条 D 族经 w3d 地图对象档通道命中（族带普查 3871+1061+266）"
    );
    let loaded: Vec<_> = p
        .inputs
        .object_slots
        .iter()
        .filter(|s| matches!(s.state, ObjectSlotState::Loaded { .. }))
        .map(|s| s.ext)
        .collect();
    assert_eq!(loaded, [".w3a", ".w3b", ".w3d"], "对象档 3/7（描述符表序）");
}

/// 前置快照不改变不可玩审计（任务红线：实体快照≠可操作单位）：is_operational_units
/// 恒假+行为四项 Unsupported（world_events 单一源）+装配/推进后 playability 缺口
/// 照在（快照不消除 MISSING_INPUTS，也不翻任何 Pending/Unsupported）。
#[test]
fn prelude_entities_are_static_audit_not_operational_units() {
    let mut chain = mk_chain("static");
    let db = open_db();
    let families = open_families();
    let p = chain.assemble_prelude(&db, &families);
    assert!(p.entities.placed > 0);
    assert!(
        !p.entities.is_operational_units(),
        "快照红线：恒非可操作单位"
    );
    // 单位行为面登记（E-0250 消费刀 2026-11-17：movement/pathing 升 Pending；
    // combat/ai 仍 Unsupported；快照红线不随登记翻态）。
    assert_eq!(
        p.behavior.movement,
        war3::world_events::ConsumerStatus::Pending
    );
    assert_eq!(
        p.behavior.pathing,
        war3::world_events::ConsumerStatus::Pending
    );
    assert_eq!(
        p.behavior.combat,
        war3::world_events::ConsumerStatus::Unsupported
    );
    assert_eq!(
        p.behavior.ai,
        war3::world_events::ConsumerStatus::Unsupported
    );
    assert_eq!(
        p.entities.placement_pending_fields.len(),
        5,
        "raw 未决清单随快照透出"
    );

    // 快照后接缝照常：推进满链，playability 缺口不因快照消减、实体仓只读不变。
    let placed_before = chain.prelude().unwrap().entities.placed;
    let mut host = FullHost::default();
    chain.begin_world(&mut host, true, 0, 0).unwrap();
    open_gate(&mut chain, &mut host);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    chain.frame(&mut host, 30).unwrap();
    assert_eq!(
        chain.prelude().unwrap().entities.placed,
        placed_before,
        "实体仓=静态审计对象，推进不触碰"
    );
    assert!(!chain.playability().playable());
    assert_eq!(
        chain.playability().status_of("world-simulation-body"),
        Some(war3::world_events::ConsumerStatus::Pending)
    );
    assert_eq!(
        chain.playability().missing_inputs.len(),
        9,
        "MISSING_INPUTS 原样（刀8 后=9 缺口）"
    );
}

// ===== 刀8：链级收口面（别名桥持久源+消费者生命周期） =====

fn has_op(chain: &WorldEntryChain, f: impl Fn(&JournalOp) -> bool) -> bool {
    chain.ticks().journal().iter().any(|e| f(&e.op))
}

/// 暂停旗标层（FUN_6f30eb20 形，链级翻转）：持久源=world.clock——翻转后跨帧
/// 冻结预算累加（E-0213 面二：+0x22bc 只阻断累加）、GAME_STATE 不动（旗标层
/// 与状态机两层分立，E-0231 勘正③）、再翻恢复；事件派发/命令泵链**不自动
/// 翻旗标**（观察者→暂停站链未证红线的同族口径：链上零自动写方）。
#[test]
fn pause_flag_surface_is_durable_and_layer_separate() {
    let mut chain = mk_chain("pflag");
    let mut host = FullHost::default();
    chain.begin_world(&mut host, true, 0, 0).unwrap();
    open_gate(&mut chain, &mut host);
    assert_eq!(chain.pause_flag(), 0);

    // 红线：事件派发（含命令泵链通知）不自动翻旗标。
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    let r1 = chain.frame(&mut host, 30).unwrap();
    assert_eq!(r1.cause.game_ticks, 3);
    assert_eq!(chain.pause_flag(), 0, "派发/fire 不自动驱动旗标层");

    // 链级翻转：journal 落档+持久源生效。
    chain.flip_pause_flag();
    assert_eq!(chain.pause_flag(), 1);
    assert!(has_op(&chain, |op| matches!(
        op,
        JournalOp::PauseFlagFlip {
            before: 0,
            after: 1
        }
    )));

    // 跨帧持久：暂停门只阻断累加（预算冻结）；GAME_STATE/投影不受旗标影响。
    let budget_at_flip = chain.world().clock.budget_2250;
    let _ = chain.frame(&mut host, 60).unwrap();
    assert_eq!(chain.pause_flag(), 1, "跨帧持久（草稿被入口对齐不回退）");
    assert_eq!(
        chain.world().clock.budget_2250,
        budget_at_flip,
        "累加被阻断（+0x22bc 层）"
    );
    assert_eq!(
        chain.world().session_gate_state(),
        state::PLAYING,
        "旗标层≠状态机层"
    );
    assert_eq!(chain.chain_phase(), ChainPhase::Playing);

    // 再翻恢复：累加继续（预算过 25 → turn 消耗 → 3 子步）。
    chain.flip_pause_flag();
    assert_eq!(chain.pause_flag(), 0);
    assert!(has_op(&chain, |op| matches!(
        op,
        JournalOp::PauseFlagFlip {
            before: 1,
            after: 0
        }
    )));
    let r3 = chain.frame(&mut host, 85).unwrap();
    assert_eq!(r3.cause.game_ticks, 3, "恢复累加→turn 消耗");
    // 双副本一致（持久源与帧内草稿对齐——边界 7 纪律的可观测面）。
    assert_eq!(chain.ticks().clock.paused_22bc, chain.pause_flag());
}

/// 三键 handler 注册/注销生命周期（FUN_6f3551a0 站，链级面）：注册→三事件
/// 进下游（HandlerChain/TimerDomainTap/IdleDownstream/AsyncDownstream 落
/// 档）；注销→零新下游边；**事件入记录链（EventDispatched）不依赖注册**
/// （引擎侧派发=FUN_6f30ada0 公共入口，与 handler 注册面分立——事实G）；
/// 脚本挂点登记/journal 清理同收口；GAME_STATE 全程不动。
#[test]
fn tick_handler_lifecycle_chain_surface() {
    let mut chain = mk_chain("hlc");
    let mut host = FullHost {
        consumer_gates: true,
        ..FullHost::default()
    };
    chain.begin_world(&mut host, true, 0, 0).unwrap();
    open_gate(&mut chain, &mut host);

    // 未注册：GameTick 派发照发（EventDispatched）但零 handler 链边。
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    let _ = chain.frame(&mut host, 30).unwrap();
    assert!(has_op(&chain, |op| matches!(
        op,
        JournalOp::EventDispatched { .. }
    )));
    assert!(!has_op(&chain, |op| matches!(
        op,
        JournalOp::HandlerChain { .. }
    )));
    assert_eq!(
        chain
            .ticks()
            .consumers
            .handler_for(war3::worldclock::key::GAME_TICK),
        None
    );

    // 注册站（FUN_6f3551a0）：journal+三键 handler 表（tick_consumers 单一源）。
    chain.register_tick_handlers();
    assert_eq!(
        chain
            .ticks()
            .consumers
            .handler_for(war3::worldclock::key::GAME_TICK),
        Some(war3::tick_consumers::va::FN_HANDLER_GAME_TICK)
    );
    assert!(has_op(&chain, |op| matches!(
        op,
        JournalOp::HandlersRegistered {
            station_va: 0x6f3551a0
        }
    )));

    // turn 帧（delta 25）：GameTick 下游=HandlerChain+TimerDomainTap（门开）。
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    let _ = chain.frame(&mut host, 55).unwrap();
    assert!(has_op(&chain, |op| matches!(
        op,
        JournalOp::HandlerChain {
            key: 0x40090092,
            ..
        }
    )));
    assert!(has_op(&chain, |op| matches!(
        op,
        JournalOp::TimerDomainTap { gate_open: true }
    )));
    // 空闲事件（Idle/AsyncIdle 与 GameTick 同帧照发——刀5 实测口径）：idle
    // 下游=闲置累加器域（门读数开 → IdleDownstream/AsyncDownstream 落档）。
    assert!(has_op(&chain, |op| matches!(
        op,
        JournalOp::IdleDownstream { .. }
    )));
    assert!(has_op(&chain, |op| matches!(
        op,
        JournalOp::AsyncDownstream { .. }
    )));

    // 注销站（同站 ECX==0 支）：下游零新边；EventDispatched 照发。
    chain.unregister_tick_handlers();
    assert!(has_op(&chain, |op| matches!(
        op,
        JournalOp::HandlersUnregistered {
            station_va: 0x6f3551a0
        }
    )));
    let mark = chain.ticks().journal().len();
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    let _ = chain.frame(&mut host, 85).unwrap(); // delta 25 → turn 帧
    let tail = &chain.ticks().journal()[mark..];
    assert!(
        tail.iter()
            .any(|e| matches!(e.op, JournalOp::EventDispatched { .. })),
        "记录链派发=公共入口，不依赖注册"
    );
    for absent in [
        JournalOp::HandlerChain {
            handler_va: 0,
            key: 0,
        },
        JournalOp::TimerDomainTap { gate_open: true },
    ] {
        assert!(
            !tail
                .iter()
                .any(|e| std::mem::discriminant(&e.op) == std::mem::discriminant(&absent)),
            "注销后零下游边：{:?}",
            absent
        );
    }
    assert!(!tail
        .iter()
        .any(|e| matches!(e.op, JournalOp::IdleDownstream { .. })));
    assert!(!tail
        .iter()
        .any(|e| matches!(e.op, JournalOp::AsyncDownstream { .. })));

    // 红线：下游消费全程不动 GAME_STATE（fire→站链未证——恒显式注入）。
    assert_eq!(chain.world().session_gate_state(), state::PLAYING);

    // 脚本挂点登记+journal 清理（收口面；清理不动注册态/挂点）。
    chain.set_script_hook(war3::tick_runtime::JASS_SESSION_HOOK);
    assert_eq!(
        chain.ticks().script_hook,
        Some(war3::tick_runtime::JASS_SESSION_HOOK)
    );
    let len = chain.ticks().journal().len();
    assert!(len > 0);
    chain.clear_tick_journal();
    assert_eq!(chain.ticks().journal().len(), 0);
    assert!(
        !chain.ticks().consumers.handlers_registered,
        "清理不动注册态"
    );
    assert_eq!(
        chain.ticks().script_hook,
        Some(war3::tick_runtime::JASS_SESSION_HOOK),
        "清理不动挂点登记"
    );
}
