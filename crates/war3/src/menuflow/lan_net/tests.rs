//! 局域网传输回环单测（2026-12-11 第三轮拆分班自根文件外移；`use super::*` 语义不变）。

use super::*;
use crate::glue::w3gs::W3GS_DEFAULT_PORT;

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

/// 回环端口取空闲偶对（房主/发现），避免并发测试端口冲突。
fn free_udp_ports() -> (u16, u16) {
    for _ in 0..64 {
        let pa = bind_udp_nonblocking(0)
            .ok()
            .and_then(|s| s.local_addr().ok())
            .map(|a| a.port());
        let pb = bind_udp_nonblocking(0)
            .ok()
            .and_then(|s| s.local_addr().ok())
            .map(|a| a.port());
        if let (Some(pa), Some(pb)) = (pa, pb) {
            if pa != pb {
                return (pa, pb);
            }
        }
    }
    panic!("no free port pair");
}

#[test]
fn host_advertise_and_client_discover_join_chat_over_loopback() {
    let (host_udp_port, discovery_port) = free_udp_ports();

    // 房主实例：监听 + 广播广告（speed=1 NORMAL × 默认旗标 0x648 共存＝Q10 向量 A 过线形态）。
    let mut host = LanNetworkHost::new_with_port(discovery_port);
    let tcp_port = host
        .start_host(
            W3GS_DEFAULT_PORT,
            "Thrall's Game".to_string(),
            "Thrall".to_string(),
            "Maps\\(2)BootyBay.w3m".to_string(),
            1,
            0x648,
            sample_slots(4),
            false,
        )
        .expect("host bind");
    assert!(host.is_hosting());
    let _ = host_udp_port; // 回环探测口仅供双口分离；实绑端口以 hosting_udp_port 在场为准
    assert!(host.hosting_udp_port().is_some());

    // 客机实例：发现（UDP 广播/单播回环）→ 收到 GAMEINFO。
    let mut client = LanNetworkHost::new_with_port(discovery_port);
    assert!(client.start_discovery());
    let mut games = Vec::new();
    for _ in 0..400 {
        host.poll();
        for ev in client.poll() {
            if let LanNetEvent::GamesUpdated(g) = ev {
                games = g;
            }
        }
        if !games.is_empty() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(games.len(), 1, "回环应发现 1 个房");
    let g = &games[0];
    assert_eq!(g.game_name, "Thrall's Game");
    assert_eq!(g.host_name, "Thrall");
    assert_eq!(g.map_path, "Maps\\(2)BootyBay.w3m");
    assert_eq!(g.speed, 1);
    assert_eq!(
        g.adv_flags, 0x648,
        "默认旗标在 NORMAL 速度局原样过线（Q10）"
    );
    assert_eq!(g.game_type, 1);
    assert!(g.stat_decoded);
    assert_eq!(g.slots_total, 4);
    assert_eq!(g.players_current, 1);
    assert_eq!(g.host_port, tcp_port);

    // 客机点加入：TCP 连接 + REQJOIN → 收 SLOTINFOJOIN。
    client.start_join(g, "Jaina").expect("client connect");
    let mut joined = None;
    for _ in 0..300 {
        host.poll();
        for ev in client.poll() {
            if let LanNetEvent::JoinedLobby { my_pid, slots, .. } = ev {
                joined = Some((my_pid, slots));
            }
        }
        if joined.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let (my_pid, slots) = joined.expect("client should join lobby");
    assert_eq!(my_pid, 2);
    assert_eq!(slots.len(), 4);
    let jaina_slot = slots.iter().find(|s| s.player_id == 2).expect("Jaina slot");
    assert_eq!(jaina_slot.slot_status, 2);
    assert_eq!(jaina_slot.player_id, 2);
    assert_eq!(jaina_slot.download_percent, 100);

    // 大厅聊天：客机 → 房主 → 全员转发；房主本地收到。
    client.send_lobby_chat("gl hf");
    let mut got_chat = None;
    for _ in 0..300 {
        for ev in host.poll() {
            if let LanNetEvent::ChatReceived { text, .. } = ev {
                got_chat = Some(text);
            }
        }
        client.poll();
        if got_chat.is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(got_chat.as_deref(), Some("gl hf"));

    // 客机请求换种族 → 房主槽位带同步回来。
    client.client_request_race(1); // Human
    let mut race_synced = false;
    for _ in 0..300 {
        host.poll();
        for ev in client.poll() {
            if let LanNetEvent::SlotsUpdated { slots, .. } = ev {
                if slots.iter().any(|s| s.player_id == 2 && s.race == 1) {
                    race_synced = true;
                }
            }
        }
        if race_synced {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(race_synced, "种族请求应经房主广播同步");

    // 房主开始游戏 → 客机收到 GameStarting；广告撤下。
    host.host_start_game();
    let mut started = false;
    for _ in 0..300 {
        host.poll();
        for ev in client.poll() {
            if matches!(ev, LanNetEvent::GameStarting) {
                started = true;
            }
        }
        if started {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(started, "开始游戏应广播到客机");

    // 清理：房主 stop 发 PLAYERLEFT；客机应收到 HostDisconnected。
    host.stop();
    let mut disconnected = false;
    for _ in 0..300 {
        for ev in client.poll() {
            if matches!(ev, LanNetEvent::HostDisconnected) {
                disconnected = true;
            }
        }
        if disconnected {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(disconnected, "房主退出应通知客机");
    assert!(!host.is_hosting());
    assert!(!client.is_client());
}

#[test]
fn host_decreate_removes_game_from_discovery() {
    let (_host_udp_port, discovery_port) = free_udp_ports();
    // 客户端先占发现端口（真实双开局形态：任一实例先绑发现口，后到房主 UDP 顺延；
    // 房主广播目标端口恒为 discovery_port，客户端即可收到全部广告）。
    let mut client = LanNetworkHost::new_with_port(discovery_port);
    assert!(client.start_discovery());
    let mut host = LanNetworkHost::new_with_port(discovery_port);
    host.start_host(
        W3GS_DEFAULT_PORT,
        "Temp".to_string(),
        "Host".to_string(),
        "Maps\\x.w3m".to_string(),
        1,
        0,
        sample_slots(2),
        false,
    )
    .expect("host bind");
    assert!(host.hosting_udp_port().is_some());

    let mut count = 0usize;
    for _ in 0..400 {
        host.poll();
        for ev in client.poll() {
            if let LanNetEvent::GamesUpdated(g) = ev {
                count = g.len();
            }
        }
        if count > 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(count, 1);

    // 房主取消建房 → 客机 0x33 后房间消失。
    host.stop();
    for _ in 0..400 {
        for ev in client.poll() {
            if let LanNetEvent::GamesUpdated(g) = ev {
                count = g.len();
            }
        }
        if count == 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(count, 0, "取消建房后客户端列表应清空");
}

/// E-0331 增补 Q10 验收 6：非默认旗标过线——房主 `(speed=0, adv_flags=0x608)` 广告，
/// 客机发现表读到原值（旧「速度折进低 2 位」读法会得到 `0x60A`）；速度与旗标独立可同时非默认。
#[test]
fn statstring_speed_and_adv_flags_independent_over_loopback() {
    let (_host_udp_port, discovery_port) = free_udp_ports();
    let non_default = crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS & !0x40; // 0x608：TeamsTogether 关
    let mut host = LanNetworkHost::new_with_port(discovery_port);
    host.start_host(
        W3GS_DEFAULT_PORT,
        "Adv Game".to_string(),
        "Host".to_string(),
        "Maps\\x.w3x".to_string(),
        0, // SLOW
        non_default,
        sample_slots(2),
        false,
    )
    .expect("host bind");

    let mut client = LanNetworkHost::new_with_port(discovery_port);
    assert!(client.start_discovery());
    let mut games = Vec::new();
    for _ in 0..400 {
        host.poll();
        for ev in client.poll() {
            if let LanNetEvent::GamesUpdated(g) = ev {
                games = g;
            }
        }
        if !games.is_empty() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(games.len(), 1);
    let g = &games[0];
    assert_eq!(g.speed, 0, "速度独立字段");
    assert_eq!(g.adv_flags, non_default, "非默认旗标原样过线（Q10）");
    assert_ne!(g.adv_flags, crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS);
    assert!(g.stat_decoded);
    // 非默认旗标 ⇒ SetFlags 显示支可达（E-0331 Q6）。
    assert!(crate::glue::lansession::advopt_display::set_flags_text_keys(g.adv_flags).is_some());
}
