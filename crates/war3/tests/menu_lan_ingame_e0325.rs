//! E-0325 增补二（W3GS 对局内锁步/地图传输/掉线）真字节与双实例回环验收。
//!
//! 覆盖 LAN-INGAME-W 纯消费契约 C9–C12：
//! - t1：双摘要 SHA-256 锚（static `b9c1b224…` 52/52、emu `fad696a2…` 6/6）＋ Game.dll 哈希门；
//! - t2：emu E1–E5 窗口向量全对拍（CRC32 表/内核、回合 gap、Mapsize 进度、批量等待、0x26 长度）；
//! - t3：对局内帧字节布局锚（0x0C 六字节帧、0x48 len=8+data、0x43 片上限、ACK 上限、保活表）；
//! - t4：双实例真 TCP 回环 e2e：缺图分片下载→落盘 0x42/0x23/0x08 就绪→多回合
//!   `0x26/0x0C/0x48/0x27` 锁步推演→`0x1B` 踢出。

mod common;

use std::collections::BTreeSet;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use common::sha256;
use war3::glue::teamsetup::SlotRecord9B;
use war3::glue::w3gs::{
    batch_wait_ms, crc16_of, crc32_ieee, encode_action_body, keepalive_interval_ms, lag_accumulate,
    map_chunk_len, map_progress_byte, send26_len, split_turn_records, turn_gap_ms, TcpW3gsPacket,
    TurnActionRecord, ACK_MAX_GROUPS, CRC32_TABLE, LAG_ACCUM_CAP_MS, MAP_CHUNK_MAX,
    MAP_FIRST_WAVE_CHUNKS, TURN_JOURNAL_SLOTS, W3GS_DEFAULT_PORT,
};
use war3::menuflow::lan_net::{DiscoveredLanGame, LanIngameEvent, LanNetworkHost};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const SUMMARY_STATIC_SHA256: &str =
    "b9c1b224146523f389c95ef7c61a938ad37e6f6f2c44a2b5eeb4231d64197819";
const SUMMARY_EMU_SHA256: &str = "fad696a28147cc1fc0e3a4b2ee15ebfbc494706624795cca5a51db306f32c6f1";

/// 摘要锚字节取 git blob（`git show HEAD:`）而非工作树副本：本机
/// `core.autocrlf=true` 时 pull 重检出的工作树副本会被 smudge 成 CRLF、
/// 哈希随之漂移（2026-12-03 实证：blob 与锚一致而工作树副本差）；
/// 共享文档口径＝「从 `git show HEAD:path` 出发」。
fn summary_blob(rel: &str) -> Vec<u8> {
    let out = std::process::Command::new("git")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .args(["show", &format!("HEAD:{rel}")])
        .output()
        .expect("git show 摘要 blob");
    assert!(out.status.success(), "git show HEAD:{rel} 失败");
    out.stdout
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

#[test]
fn t1_dual_summary_sha256_anchors_and_game_dll_gate() {
    let stat = summary_blob("evidence/summaries/e0325-w3gs-ingame-static.txt");
    assert_eq!(hex(&sha256(&stat)), SUMMARY_STATIC_SHA256);
    let text = String::from_utf8_lossy(&stat);
    assert!(text.contains("Assertions: 52/52 PASS"), "static 52/52");
    assert!(text.contains("H0-game-dll-sha256"));
    assert!(text.contains("P4-send-0x26-shape"));
    assert!(text.contains("P4-send-0x27-shape"));

    let emu = summary_blob("evidence/summaries/e0325-w3gs-ingame-emu.txt");
    assert_eq!(hex(&sha256(&emu)), SUMMARY_EMU_SHA256);
    let etext = String::from_utf8_lossy(&emu);
    assert!(etext.contains("Assertions: 6/6 PASS"), "emu 6/6");
    for tag in ["E1-", "E2-", "E3-", "E4-", "E5-"] {
        assert!(etext.contains(tag), "emu 缺窗口 {tag}");
    }

    let dll = Path::new(CORPUS).join("Game.dll");
    if !dll.is_file() {
        println!("SKIP Game.dll gate: corpus missing");
        return;
    }
    let raw = std::fs::read(&dll).expect("read Game.dll");
    assert_eq!(hex(&sha256(&raw)), GAME_DLL_SHA256);
}

#[test]
fn t2_emu_windows_e1_to_e5_real_bytes() {
    // E1：CRC-32 IEEE 内核与表（基址 0x6f841200 / 表 0x6fa66bd8）。
    let asc = b"123456789";
    assert_eq!(crc32_ieee(asc), 0xCBF4_3926);
    assert_eq!(crc32_ieee(b"W3GS-in-game"), 0xC09A_2C25);
    let ramp: Vec<u8> = (0u8..=31).collect();
    assert_eq!(crc32_ieee(&ramp), 0x9126_7E8A);
    assert_eq!(
        crc32_ieee(&[0xDE, 0xAD, 0xBE, 0xEF, 1, 2, 3, 4, 5]),
        0x1DF5_8F1B
    );
    assert_eq!(CRC32_TABLE[0], 0x0000_0000);
    assert_eq!(CRC32_TABLE[1], 0x7707_3096);
    assert_eq!(CRC32_TABLE[2], 0xEE0E_612C);
    assert_eq!(CRC32_TABLE[255], 0x2D02_EF8D);
    // crc16 = 低 16 位
    assert_eq!(crc16_of(b"W3GS-in-game"), 0x2C25);

    // E2：回合 gap 窗口（仅 0x0C 支，latency=3）。
    assert_eq!(turn_gap_ms(10_000, 9_990, 3), 10);
    assert_eq!(turn_gap_ms(10_000, 0, 3), 3);
    assert_eq!(turn_gap_ms(10_000, 9_000, 3), 12);
    assert_eq!(turn_gap_ms(10_000, 9_999, 3), 1);

    // E3：Mapsize 进度字节窗口（prev/flag 语义：total==0 不出字节）。
    assert_eq!(map_progress_byte(0, 300, 1000), Some(255));
    assert_eq!(map_progress_byte(5, 300, 1000), Some(254));
    assert_eq!(map_progress_byte(3, 300, 1000), Some(30));
    assert_eq!(map_progress_byte(3, 0, 1000), Some(0));
    assert_eq!(map_progress_byte(3, 0, 0), None);
    assert_eq!(map_progress_byte(3, 1000, 1000), Some(100));
    assert_eq!(map_progress_byte(2, 2, 3), Some(66));

    // E4：批量等待窗口（0x6f85c2f6）。
    assert_eq!(batch_wait_ms(0), 200);
    assert_eq!(batch_wait_ms(1), 200);
    assert_eq!(batch_wait_ms(64), 200);
    assert_eq!(batch_wait_ms(200), 200);
    assert_eq!(batch_wait_ms(1000), 800);
    assert_eq!(batch_wait_ms(2000), 1600);
    assert_eq!(batch_wait_ms(u32::MAX), 3_435_973);

    // E5：0x26 总长窗口（0x6f8639fa）len = 6 + count + plen。
    assert_eq!(send26_len(0, 0), 6);
    assert_eq!(send26_len(1, 10), 17);
    assert_eq!(send26_len(3, 255), 264);
    assert_eq!(send26_len(12, 512), 530);
    assert_eq!(send26_len(16, 1023), 1045);
    // 实呼 plen = 8 + payload：编码体长与窗口一致。
    for (count, payload) in [(0usize, 0usize), (1, 10), (3, 255), (12, 512), (16, 1023)] {
        let dsts: Vec<u8> = (0..count).map(|i| i as u8).collect();
        let data = vec![0xABu8; payload];
        let body = encode_action_body(&dsts, 9, 0x1122_3344, &data);
        let frame = TcpW3gsPacket::Action { body }.encode();
        // 帧长 = 窗口值（plen = crc4 + tick4 + payload）
        let want = send26_len(count as u8, (8 + payload) as u16) as usize;
        assert_eq!(frame.len(), want, "count={count} payload={payload}");
        if !frame.is_empty() {
            let len_field = u16::from_le_bytes([frame[2], frame[3]]) as usize;
            assert_eq!(len_field, frame.len());
        }
    }
}

#[test]
fn t3_ingame_frame_layout_anchors() {
    // 0x0C 空回合 = 6B 帧 [F7][0C][06 00][gap]。
    let e = TcpW3gsPacket::TurnEmpty { gap: 5 }.encode();
    assert_eq!(e, vec![0xF7, 0x0C, 0x06, 0x00, 0x05, 0x00]);

    // 0x48 回合：len=总长=8+data，[gap][crc16][data]。
    let data = vec![0x5Au8; 30];
    let p = TcpW3gsPacket::TurnPending {
        gap: 0,
        data: data.clone(),
    }
    .encode();
    assert_eq!(p.len(), 8 + data.len());
    assert_eq!(u16::from_le_bytes([p[2], p[3]]) as usize, p.len());

    // 0x43 分片上限 0x5A2（编码截断/解码拒绝超限）。
    let over = vec![1u8; MAP_CHUNK_MAX + 10];
    let part = TcpW3gsPacket::MapPart {
        src: 1,
        dst: 2,
        file_idx: 1,
        crc32: 0,
        data: over,
    }
    .encode();
    // 全帧 = 4 头 + 1+1+4+4+2+0x5A2
    assert_eq!(part.len(), 4 + 12 + MAP_CHUNK_MAX);
    assert_eq!(map_chunk_len(5000), 0x5A2);
    assert_eq!(map_chunk_len(674), 674);

    // 0x27 ACK 组上限 0x60；保活表；lag cap。
    assert_eq!(ACK_MAX_GROUPS, 0x60);
    assert_eq!(TURN_JOURNAL_SLOTS, 0x40);
    assert_eq!(MAP_FIRST_WAVE_CHUNKS, 8);
    assert_eq!(keepalive_interval_ms(7), 30_000);
    assert_eq!(keepalive_interval_ms(6), 10_000);
    assert_eq!(keepalive_interval_ms(0), 30_000);
    assert_eq!(lag_accumulate(44_000, 2_000), LAG_ACCUM_CAP_MS);
    assert_eq!(lag_accumulate(1_000, 500), 1_500);
}

fn sample_slots(n: usize) -> Vec<SlotRecord9B> {
    (0..n)
        .map(|i| SlotRecord9B {
            player_id: if i == 0 { 1 } else { 0 },
            download_percent: if i == 0 { 100 } else { 255 },
            slot_status: if i == 0 { 2 } else { 0 },
            is_computer: 0,
            team: (i % 2) as u8,
            color: i as u8,
            race: 0x20,
            ai_difficulty: 1,
            handicap: 100,
        })
        .collect()
}

fn free_udp_port() -> u16 {
    let s = std::net::UdpSocket::bind(("127.0.0.1", 0)).expect("bind udp 0");
    s.local_addr().unwrap().port()
}

fn free_tcp_port() -> u16 {
    let l = TcpListener::bind(("127.0.0.1", 0)).expect("bind tcp 0");
    l.local_addr().unwrap().port()
}

struct Pumped {
    joined: bool,
    games: Vec<DiscoveredLanGame>,
    ingame: Vec<LanIngameEvent>,
}

fn pump(host: &mut LanNetworkHost, client: &mut LanNetworkHost, out: &mut Pumped) {
    host.poll();
    for ev in client.poll() {
        if let war3::menuflow::lan_net::LanNetEvent::JoinedLobby { .. } = ev {
            out.joined = true;
        }
        if let war3::menuflow::lan_net::LanNetEvent::GamesUpdated(g) = ev {
            out.games = g;
        }
    }
    out.ingame.extend(client.take_ingame_events());
    out.ingame.extend(host.take_ingame_events());
}

fn drive_until<F: FnMut(&Pumped) -> bool>(
    host: &mut LanNetworkHost,
    client: &mut LanNetworkHost,
    out: &mut Pumped,
    tries: usize,
    mut done: F,
) -> bool {
    for _ in 0..tries {
        pump(host, client, out);
        if done(out) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

fn has_ready(out: &Pumped, pid: u8) -> bool {
    out.ingame
        .iter()
        .any(|e| matches!(e, LanIngameEvent::InGameReady { my_pid } if *my_pid == pid))
}

#[test]
fn t4_dual_instance_download_ready_lockstep_and_kick() {
    let discovery_port = free_udp_port();
    let tcp_port = free_tcp_port();
    let map: Vec<u8> = (0..5000u32)
        .map(|i| (i.wrapping_mul(7) & 0xFF) as u8)
        .collect();
    let map_path = "Maps\\Download\\e0325_ingame.w3m";
    let download_root: PathBuf = std::env::temp_dir().join(format!(
        "war3rs_e0325_ingame_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .subsec_nanos()
    ));

    let mut host = LanNetworkHost::new_with_port(discovery_port);
    let bound = host
        .start_host(
            tcp_port,
            "E0325 InGame".to_string(),
            "Host".to_string(),
            map_path.to_string(),
            2,
            0,
            sample_slots(4),
            false, // custom_forces：标准队伍样本（E-0321 消费注记六）
        )
        .expect("host bind");
    assert!(bound > 0);
    host.host_supply_map(map.clone());

    let mut client = LanNetworkHost::new_with_port(discovery_port);
    assert!(client.start_discovery());

    let mut out = Pumped {
        joined: false,
        games: Vec::new(),
        ingame: Vec::new(),
    };
    assert!(
        drive_until(&mut host, &mut client, &mut out, 600, |p| !p
            .games
            .is_empty()),
        "回环应发现房"
    );
    let game = out.games[0].clone();
    assert_eq!(game.host_port, bound);
    client.start_join(&game, "Guest").expect("join connect");
    assert!(
        drive_until(&mut host, &mut client, &mut out, 600, |p| p.joined),
        "客机应进大厅"
    );

    // 缺图态：登记落盘根，等房主 0x3D→客机 0x42 记账。
    client.client_set_local_map(false, None, Some(download_root.clone()));
    for _ in 0..20 {
        pump(&mut host, &mut client, &mut out);
        std::thread::sleep(Duration::from_millis(5));
    }

    // 屏 11 Start：0x0A/0x0B → 0x3E/0x3F/0x43… → 0x23/0x08 → 就绪。
    host.host_start_game();
    let ok = drive_until(&mut host, &mut client, &mut out, 800, |p| {
        has_ready(p, 1)
            && has_ready(p, 2)
            && p.ingame
                .iter()
                .any(|e| matches!(e, LanIngameEvent::MapDownloadComplete { .. }))
    });
    assert!(ok, "应完成缺图下载→全员就绪；events={:?}", out.ingame);
    assert_eq!(host.host_router_state(), Some(6));
    assert_eq!(client.client_ingame_state(), Some(7));

    let landed = download_root
        .join("Maps")
        .join("Download")
        .join("e0325_ingame.w3m");
    let bytes = std::fs::read(&landed).expect("落盘 Maps\\Download");
    assert_eq!(bytes, map);
    let dls: Vec<&String> = out
        .ingame
        .iter()
        .filter_map(|e| match e {
            LanIngameEvent::MapDownloadComplete { path } => Some(path),
            _ => None,
        })
        .collect();
    assert_eq!(dls.len(), 1);
    assert!(dls[0].ends_with("e0325_ingame.w3m"));

    // 锁步：客机 0x26 上游 → 房主回合 0x48 下发 → 客机解泵批次 + 0x27 ACK → 房主归并。
    assert!(client.client_send_action(b"\x2A\x01\x02\x03\x04"));
    let ok = drive_until(&mut host, &mut client, &mut out, 600, |p| {
        let recv = p.ingame.iter().any(|e| {
            matches!(e, LanIngameEvent::TurnReceived { records, .. }
                if records.iter().any(|r| r.sender == 2 && r.cmd_stream == b"\x2A\x01\x02\x03\x04"))
        });
        let merged = p.ingame.iter().any(|e| {
            matches!(e, LanIngameEvent::TurnMerged { records, .. }
                if records.iter().any(|r| r.sender == 2 && r.cmd_stream == b"\x2A\x01\x02\x03\x04"))
        });
        recv && merged
    });
    assert!(ok, "锁步回合应收发合流；events={:?}", out.ingame);

    // 掉线/踢出：房主 0x1B → 客机 Kicked 并断开。
    host.host_kick_player(2);
    let ok = drive_until(&mut host, &mut client, &mut out, 300, |p| {
        p.ingame
            .iter()
            .any(|e| matches!(e, LanIngameEvent::Kicked { .. }))
    });
    assert!(ok, "客机应收到 0x1B 踢出；events={:?}", out.ingame);
    assert!(!client.is_client());
    assert!(host.is_hosting());

    let _ = std::fs::remove_dir_all(&download_root);
}

#[test]
fn t5_turn_split_contract_boundary() {
    // C12 命令泵边界：`[sender u8][len u16][0x26 body]` → TurnActionRecord。
    let body = encode_action_body(&[1], 2, 99, b"\x10\x09\x08\x07");
    let mut stream = Vec::new();
    stream.push(2u8);
    stream.extend_from_slice(&(body.len() as u16).to_le_bytes());
    stream.extend_from_slice(&body);
    let recs: Vec<TurnActionRecord> = split_turn_records(&stream).expect("split");
    assert_eq!(recs.len(), 1);
    assert_eq!(recs[0].sender, 2);
    assert_eq!(recs[0].tick, 99);
    assert_eq!(recs[0].cmd_stream, b"\x10\x09\x08\x07");

    // 非法截断流不出记录。
    assert!(split_turn_records(&[2, 0xFF, 0x00, 0x01]).is_none());

    // W3GS_DEFAULT_PORT 锚（UDP 6112 / TCP 6112 共用常量）。
    assert_eq!(W3GS_DEFAULT_PORT, 6112);
    // 去重键集规模上限与日志窗一致。
    let ticks: BTreeSet<u16> = (0..TURN_JOURNAL_SLOTS as u16).collect();
    assert_eq!(ticks.len(), 64);
    let _ = Instant::now();
}
