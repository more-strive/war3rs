use super::*;

#[test]
fn frame_roundtrip_header_and_length() {
    let pkt = frame_packet(OP_SEARCHGAME, &[1, 2, 3]);
    assert_eq!(&pkt[..4], &[0xF7, OP_SEARCHGAME, 7, 0]);
    let (op, payload, consumed) = try_split_frame(&pkt).unwrap().unwrap();
    assert_eq!(op, OP_SEARCHGAME);
    assert_eq!(payload, vec![1, 2, 3]);
    assert_eq!(consumed, pkt.len());
    assert!(try_split_frame(&pkt[..3]).unwrap().is_none());
    assert!(try_split_frame(&[0x00, 1, 2, 3]).is_err());
}

#[test]
fn local_create_frames_match_e0342_layout() {
    let request = TcpW3gsPacket::LocalCreateRequest(
        LocalCreateRequest::new(
            0x04030201,
            0x08070605,
            0x0c0b0a09,
            0x100f0e0d,
            b"WorldEdit\xff12345",
            b"12345678",
        )
        .unwrap(),
    );
    let reply = TcpW3gsPacket::LocalCreateReply(LocalCreateReply {
        room_id: 0x04030201,
        room_word: 0x08070605,
        player_id: 1,
        peer_addr: *b"0123456789abcdef",
    });
    for (packet, wire) in [
        (
            request,
            &b"\xf7\x1d\x2d\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10WorldEdit\xff12345\0\x0812345678"[..],
        ),
        (
            reply,
            &b"\xf7\x02\x1d\x00\x01\x02\x03\x04\x05\x06\x07\x08\x010123456789abcdef"[..],
        ),
        (TcpW3gsPacket::LocalCreateRejected, &b"\xf7\x03\x04\x00"[..]),
    ] {
        assert_eq!(packet.encode(), wire);
        let (op, mut payload, size) = try_split_frame(wire).unwrap().unwrap();
        assert_eq!(size, wire.len());
        assert_eq!(TcpW3gsPacket::decode(op, &payload), Some(packet));
        for len in 0..payload.len() {
            assert_eq!(TcpW3gsPacket::decode(op, &payload[..len]), None);
        }
        payload.push(0xff);
        assert_eq!(TcpW3gsPacket::decode(op, &payload), None);
    }

    let mut long_name = [1; 16].to_vec();
    long_name.extend_from_slice(b"1234567890123456\0\0");
    assert_eq!(
        TcpW3gsPacket::decode(OP_LOCAL_CREATE_REQUEST, &long_name),
        None
    );
    let mut long_data = [1; 16].to_vec();
    long_data.extend_from_slice(b"Player\0\x09123456789");
    assert_eq!(
        TcpW3gsPacket::decode(OP_LOCAL_CREATE_REQUEST, &long_data),
        None
    );
    assert!(LocalCreateRequest::new(1, 2, 3, 4, b"Name\0suffix", &[]).is_none());
}

#[test]
fn udp_packets_roundtrip() {
    let cases = [
        UdpW3gsPacket::SearchGame {
            product: PRODUCT_W3XP,
            version: VERSION_127,
            host_counter: 7,
        },
        UdpW3gsPacket::CreateGame {
            product: PRODUCT_W3XP,
            version: VERSION_127,
            host_counter: 9,
        },
        UdpW3gsPacket::RefreshGame {
            host_counter: 9,
            players_current: 2,
            slots_open: 6,
        },
        UdpW3gsPacket::DecreateGame { host_counter: 9 },
    ];
    for c in cases {
        let bytes = c.encode();
        assert_eq!(&bytes[..1], &[W3GS_MAGIC]);
        assert_eq!(UdpW3gsPacket::decode(&bytes).as_ref(), Some(&c));
    }
}

#[test]
fn gameinfo_roundtrip_with_statstring() {
    let stat = build_stat_string_encoded(
        2,
        0x1234,
        128,
        128,
        0xAB_CD_EF_01,
        "Maps\\(2)BootyBay.w3m",
        "Thrall",
    );
    let pkt = UdpW3gsPacket::GameInfo {
        product: PRODUCT_W3XP,
        version: VERSION_127,
        host_counter: 42,
        entry_key: 99,
        game_name: "Thrall's Game".to_string(),
        stat_encoded: stat,
        slots_total: 8,
        game_type: 1,
        players_current: 1,
        slots_open: 7,
        uptime: 12,
        host_port: 6112,
    };
    let bytes = pkt.encode();
    let back = UdpW3gsPacket::decode(&bytes).unwrap();
    let UdpW3gsPacket::GameInfo {
        game_name,
        stat_encoded,
        slots_total,
        game_type,
        players_current,
        host_port,
        ..
    } = back
    else {
        panic!("wrong variant");
    };
    assert_eq!(game_name, "Thrall's Game");
    assert_eq!(slots_total, 8);
    assert_eq!(players_current, 1);
    assert_eq!(host_port, 6112);
    // game_type 是外层 GAMEINFO 字段（stat+0xa0 的唯一来源，E-0331 Q10b），不进 statString。
    assert_eq!(game_type, 1);
    let s = parse_stat_string_encoded(&stat_encoded).unwrap();
    assert_eq!(s.speed, 2);
    assert_eq!(s.adv_flags, 0x1234);
    assert_eq!(s.map_width, 128);
    assert_eq!(s.map_height, 128);
    assert_eq!(s.map_crc, 0xAB_CD_EF_01);
    assert_eq!(s.map_path, "Maps\\(2)BootyBay.w3m");
    assert_eq!(s.creator, "Thrall");
    assert_eq!(s.map_sha1, None);
}

/// E-0331 增补 Q10 证据向量（`evidence/summaries/e0331-mapinfo-layout-stmts.txt` §Q10；
/// 编码字面量经独立 Python 实现机械对拍钉死，非编码器自证）。
#[test]
fn stat_string_q10_layout_vectors_e0331() {
    // 向量 A：速度 1（NORMAL）× 默认旗标 0x648 共存——speed 与 adv_flags 分立，无位剥离。
    let enc = build_stat_string_encoded(1, 0x648, 128, 128, 0, "a", "T");
    assert_eq!(
        enc,
        vec![
            // chunk1: plain [01,48,06,00,00,80,00] → mask=0x03（bit1: 01 奇）
            0x03, 0x01, 0x49, 0x07, 0x01, 0x01, 0x81, 0x01,
            // chunk2: plain [80,00,00,00,00,00,61] → mask=0x81（bit7: 61 奇）
            0x81, 0x81, 0x01, 0x01, 0x01, 0x01, 0x01, 0x61,
            // chunk3: plain [00,54,00,00] → mask=0x01
            0x01, 0x01, 0x55, 0x01, 0x01,
        ]
    );
    let s = parse_stat_string_encoded(&enc).unwrap();
    assert_eq!(s.speed, 1);
    assert_eq!(s.adv_flags, 0x648);
    assert_eq!(s.map_width, 128);
    assert_eq!(s.map_height, 128);
    assert_eq!(s.map_crc, 0);
    assert_eq!(s.map_path, "a");
    assert_eq!(s.creator, "T");
    assert_eq!(s.map_sha1, None);
    // 默认旗标 0x648 ⇒ SetFlags 隐藏整板（E-0331 Q6 门在 NORMAL 速度局可达）。
    assert_eq!(
        crate::glue::lansession::advopt_display::set_flags_text_keys(s.adv_flags),
        None
    );

    // 向量 B：非默认旗标与速度独立——speed=2、flags=0x40（TeamsTogether）。
    let enc_b = build_stat_string_encoded(2, 0x40, 64, 96, 0xDEAD_BEEF, "p.w3x", "host");
    let s = parse_stat_string_encoded(&enc_b).unwrap();
    assert_eq!(s.speed, 2);
    assert_eq!(s.adv_flags, 0x40);
    assert_eq!(s.map_width, 64);
    assert_eq!(s.map_height, 96);
    assert_eq!(s.map_crc, 0xDEAD_BEEF);
    let keys = crate::glue::lansession::advopt_display::set_flags_text_keys(0x40).unwrap();
    assert_eq!(keys[1], "YES", "TeamsTogetherValue");
    assert_eq!(keys[0], "NO", "LockTeamsValue");

    // 向量 C：speed > 2 ⇒ 解码整块失败（Q10 解码体校验 `<=2`）。
    let mut bad = build_stat_string_encoded(1, 0x648, 128, 128, 0, "a", "T");
    let mut plain = decode_stat_string(&bad);
    plain[0] = 7;
    bad = encode_stat_string(&plain);
    assert!(parse_stat_string_encoded(&bad).is_none());

    // 向量 D：截断/尾形边界。
    // ① 缺尾 1B（creator 的 NUL 即终）⇒ None。
    let mut plain = decode_stat_string(&build_stat_string_encoded(1, 0x648, 0, 0, 0, "a", "T"));
    let n = plain.len();
    plain.truncate(n - 1);
    assert!(parse_stat_string_encoded(&encode_stat_string(&plain)).is_none());
    // ② 尾多 1B（既非 20B SHA-1 也非恰尽）⇒ None。
    let mut plain = decode_stat_string(&build_stat_string_encoded(1, 0x648, 0, 0, 0, "a", "T"));
    plain.push(0x55);
    assert!(parse_stat_string_encoded(&encode_stat_string(&plain)).is_none());
    // ③ 恰余 20B ⇒ SHA-1 读入 `stat+0x40..0x54`。
    let mut plain = decode_stat_string(&build_stat_string_encoded(1, 0x648, 0, 0, 0, "a", "T"));
    plain.extend_from_slice(&[0x11u8; 20]);
    let s = parse_stat_string_encoded(&encode_stat_string(&plain)).unwrap();
    assert_eq!(s.map_sha1, Some([0x11u8; 20]));
    // ④ map_path cap 0x36：80 字节内容截到 53 字节；creator cap 0x10：16 字节截到 15。
    let long_path = format!("{}.w3x", "m".repeat(80));
    let s = parse_stat_string_encoded(&build_stat_string_encoded(
        1,
        0x648,
        0,
        0,
        0,
        &long_path,
        "0123456789ABCDEF",
    ))
    .unwrap();
    assert_eq!(s.map_path.len(), STATSTR_MAP_PATH_CAP - 1);
    assert_eq!(s.creator.len(), STATSTR_CREATOR_CAP - 1);

    // 向量 E：game_type（外层 GAMEINFO）与 statString adv_flags 无关——同一 statString 配
    // 两个 game_type 值，stat 解码结果不变；0x200 存档局位只在外层字段。
    let stat = build_stat_string_encoded(1, 0x648, 128, 128, 0, "a.w3x", "h");
    for game_type in [1u32, 0x201, 0x2FF] {
        let pkt = UdpW3gsPacket::GameInfo {
            product: PRODUCT_W3XP,
            version: VERSION_127,
            host_counter: 1,
            entry_key: 1,
            game_name: "g".to_string(),
            stat_encoded: stat.clone(),
            slots_total: 4,
            game_type,
            players_current: 1,
            slots_open: 3,
            uptime: 0,
            host_port: 6112,
        };
        let back = UdpW3gsPacket::decode(&pkt.encode()).unwrap();
        let UdpW3gsPacket::GameInfo {
            game_type: gt,
            stat_encoded,
            ..
        } = back
        else {
            panic!("wrong variant");
        };
        assert_eq!(gt, game_type, "game_type 透传");
        let s = parse_stat_string_encoded(&stat_encoded).unwrap();
        assert_eq!(s.adv_flags, 0x648, "game_type 不影响 statString 布局");
        assert_eq!(s.speed, 1);
    }
}

#[test]
fn stat_string_mask_encoding_roundtrip() {
    // 偶数字节 +1 且掩码位清 0；奇数字节原样且掩码位置 1（每 7 字节一组前置掩码）。
    let raw: Vec<u8> = (0u8..=13).collect();
    let enc = encode_stat_string(&raw);
    assert_eq!(enc.len(), 2 * (1 + 7)); // 2 组
    assert_eq!(decode_stat_string(&enc), raw);
}

#[test]
fn tcp_packets_roundtrip() {
    let slot_data = encode_slot_data(
        &[
            SlotRecord9B {
                player_id: 1,
                download_percent: 100,
                slot_status: 2,
                is_computer: 0,
                team: 0,
                color: 0,
                race: 0x20,
                ai_difficulty: 1,
                handicap: 100,
            },
            SlotRecord9B {
                player_id: 0,
                download_percent: 255,
                slot_status: 0,
                is_computer: 0,
                team: 0,
                color: 1,
                race: 0x20,
                ai_difficulty: 1,
                handicap: 100,
            },
        ],
        0x1234_5678,
        3,
    );
    let cases = [
        TcpW3gsPacket::PingFromHost(0xDEAD_BEEF),
        TcpW3gsPacket::PongToHost(0xDEAD_BEEF),
        TcpW3gsPacket::RejectJoin(REJECT_JOIN_FULL),
        TcpW3gsPacket::PlayerLeft {
            player_id: 3,
            reason: 7,
        },
        TcpW3gsPacket::CountdownStart,
        TcpW3gsPacket::CountdownEnd,
        TcpW3gsPacket::LeaveGame(7),
        TcpW3gsPacket::ReqJoin {
            host_counter: 1,
            entry_key: 2,
            listen_port: 6112,
            peer_key: 3,
            player_name: "Jaina".to_string(),
        },
        TcpW3gsPacket::SlotInfoJoin {
            slot_data: slot_data.clone(),
            player_id: 2,
            external_addr: encode_sockaddr_v4(Ipv4Addr::LOCALHOST, 6112),
        },
        TcpW3gsPacket::SlotInfo { slot_data },
        TcpW3gsPacket::lobby_chat(true, vec![0xFF], 1, "gl hf"),
        TcpW3gsPacket::lobby_chat(false, vec![1], 2, "你 好"),
        TcpW3gsPacket::MapCheck {
            map_path: "Maps\\(2)BootyBay.w3m".to_string(),
            file_size: 100,
            crc32: 7,
            xoro: 8,
            sha1: [9u8; 20],
        },
        TcpW3gsPacket::MapSize {
            size_flag: 1,
            map_size: 100,
        },
    ];
    for c in cases {
        let bytes = c.encode();
        let (op, payload, consumed) = try_split_frame(&bytes).unwrap().unwrap();
        assert_eq!(consumed, bytes.len());
        let back = TcpW3gsPacket::decode(op, &payload).unwrap();
        assert_eq!(back, c);
    }
    // 聊天文本提取
    let chat = TcpW3gsPacket::lobby_chat(true, vec![0xFF], 1, "hello");
    assert_eq!(chat.lobby_chat_text().as_deref(), Some("hello"));
}

#[test]
fn slot_data_roundtrip() {
    let slots = vec![SlotRecord9B {
        player_id: 5,
        download_percent: 100,
        slot_status: 2,
        is_computer: 0,
        team: 1,
        color: 4,
        race: 1,
        ai_difficulty: 2,
        handicap: 80,
    }];
    let enc = encode_slot_data(&slots, 77, 3);
    let (back, seed, layout) = decode_slot_data(&enc).unwrap();
    assert_eq!(back, slots);
    assert_eq!(seed, 77);
    assert_eq!(layout, 3);
}

#[test]
fn slot_band_capacity_follows_the_layout_byte() {
    let records = [
        SlotRecord9B::decode([1, 100, 2, 0, 0, 0, 1, 1, 100]),
        SlotRecord9B::decode([0, 255, 0, 0, 1, 1, 32, 1, 100]),
    ];
    let mut encoded = encode_slot_record_band(&records, 0x1234_5678, 3, 1);
    assert_eq!(encoded.len(), 25);
    assert_eq!(&encoded[19..], &[0x78, 0x56, 0x34, 0x12, 3, 1]);
    assert!(decode_slot_record_band(&encoded[..24]).is_none());

    encoded.extend_from_slice(&[250, 251]);
    let band = decode_slot_record_band(&encoded).unwrap();
    assert_eq!(band.slots, records);
    assert_eq!(band.seed, 0x1234_5678);
    assert_eq!(band.layout_style, 3);
    assert_eq!(band.capacity, 1);
    assert_eq!(
        decode_slot_data(&encoded),
        Some((records.to_vec(), 0x1234_5678, 3))
    );
}

#[test]
fn sockaddr_v4_is_16_bytes_af_inet() {
    let b = encode_sockaddr_v4(Ipv4Addr::new(192, 168, 1, 5), 6112);
    assert_eq!(b.len(), 16);
    assert_eq!(u16::from_le_bytes([b[0], b[1]]), 2);
    assert_eq!(u16::from_be_bytes([b[2], b[3]]), 6112);
    assert_eq!(&b[4..8], &[192, 168, 1, 5]);
}

// ── 增补二 C9–C12（E-0325 摘要锚：CRC32 表/向量、批量等待、MAPSIZE、gap）──

#[test]
fn crc32_table_identity_and_vectors() {
    // emu E1 四向量（Game.dll 真核 `0x6f841200` 对拍）
    assert_eq!(crc32_ieee(b"123456789"), 0xCBF4_3926);
    assert_eq!(crc32_ieee(b"W3GS-in-game"), 0xC09A_2C25);
    let seq: Vec<u8> = (0u8..32).collect();
    assert_eq!(crc32_ieee(&seq), 0x9126_7E8A);
    assert_eq!(
        crc32_ieee(&[0xDE, 0xAD, 0xBE, 0xEF, 0x01, 0x02, 0x03, 0x04, 0x05]),
        0x1DF5_8F1B
    );
    // 表恒等（static 摘要 P1）
    assert_eq!(CRC32_TABLE[0], 0x0000_0000);
    assert_eq!(CRC32_TABLE[1], 0x7707_3096);
    assert_eq!(CRC32_TABLE[2], 0xEE0E_612C);
    assert_eq!(CRC32_TABLE[255], 0x2D02_EF8D);
    assert_eq!(crc16_of(b"123456789"), 0x3926);
}

#[test]
fn batch_wait_ms_matches_emu_e4() {
    assert_eq!(batch_wait_ms(0), 200);
    assert_eq!(batch_wait_ms(1), 200);
    assert_eq!(batch_wait_ms(64), 200);
    assert_eq!(batch_wait_ms(200), 200);
    assert_eq!(batch_wait_ms(1000), 800);
    assert_eq!(batch_wait_ms(2000), 1600);
    assert_eq!(batch_wait_ms(0xFFFF_FFFF), 3_435_973);
}

#[test]
fn map_progress_byte_matches_emu_e3() {
    assert_eq!(map_progress_byte(0, 300, 1000), Some(0xFF));
    assert_eq!(map_progress_byte(5, 300, 1000), Some(0xFE));
    assert_eq!(map_progress_byte(3, 300, 1000), Some(30));
    assert_eq!(map_progress_byte(3, 0, 1000), Some(0));
    assert_eq!(map_progress_byte(3, 0, 0), None);
    assert_eq!(map_progress_byte(3, 1000, 1000), Some(100));
    assert_eq!(map_progress_byte(2, 2, 3), Some(66));
}

#[test]
fn turn_gap_matches_emu_e2() {
    assert_eq!(turn_gap_ms(10_000, 9_990, 3), 10);
    assert_eq!(turn_gap_ms(10_000, 0, 3), 3);
    assert_eq!(turn_gap_ms(10_000, 9_000, 3), 12);
    assert_eq!(turn_gap_ms(10_000, 9_999, 3), 1);
    assert_eq!(turn_gap_ms(0, 0, 3), 3);
    assert_eq!(keepalive_interval_ms(7), 30_000);
    assert_eq!(keepalive_interval_ms(6), 10_000);
    assert_eq!(keepalive_interval_ms(3), 30_000);
    assert_eq!(lag_accumulate(44_000, 3_000), LAG_ACCUM_CAP_MS);
    assert_eq!(map_chunk_len(2_000), MAP_CHUNK_MAX as u32);
    assert_eq!(map_chunk_len(100), 100);
}

#[test]
fn ingame_packets_roundtrip() {
    let body = encode_action_body(&[1, 2], 3, 0x1122_3344, b"\x10\x01\x02");
    let cases = vec![
        TcpW3gsPacket::PlayerLoaded { slot: 2 },
        TcpW3gsPacket::Kick,
        TcpW3gsPacket::InGameReason(7),
        TcpW3gsPacket::GameLoadedSelf,
        TcpW3gsPacket::Action { body: body.clone() },
        TcpW3gsPacket::Ack {
            entries: vec![
                AckEntry {
                    tick: 5,
                    data: vec![1, 2, 3, 4],
                },
                AckEntry {
                    tick: 6,
                    data: vec![5, 6, 7, 8],
                },
            ],
        },
        TcpW3gsPacket::TurnEmpty { gap: 12 },
        TcpW3gsPacket::TurnPending {
            gap: 0,
            data: vec![0xAA; 40],
        },
        TcpW3gsPacket::PingToRouter,
        TcpW3gsPacket::RouterPing(9),
        TcpW3gsPacket::UploadStart {
            file_idx: 1,
            slot: 2,
            offset: 1442,
        },
        TcpW3gsPacket::DownloadStart {
            file_idx: 1,
            slot: 2,
        },
        TcpW3gsPacket::MapCheckEcho {
            map_path: "Maps\\x.w3m".to_string(),
            file_size: 4096,
            crc32: 0xDEAD_BEEF,
            xoro: 0,
            sha1: [3u8; 20],
        },
        TcpW3gsPacket::MapPart {
            src: 1,
            dst: 2,
            file_idx: 1,
            crc32: crc32_ieee(b"chunk"),
            data: b"chunk".to_vec(),
        },
        TcpW3gsPacket::MapPartAck {
            src: 2,
            dst: 1,
            file_idx: 1,
            offset: 1442,
        },
        TcpW3gsPacket::MapPartNotOk {
            src: 2,
            dst: 1,
            file_idx: 1,
        },
    ];
    for c in cases {
        let bytes = c.encode();
        let (op, payload, consumed) = try_split_frame(&bytes).unwrap().unwrap();
        assert_eq!(consumed, bytes.len());
        assert_eq!(TcpW3gsPacket::decode(op, &payload), Some(c));
    }
    // 空体 0x26 = 4B 帧；回合帧长度锚（E2/E5 真字节勘正）
    let empty = TcpW3gsPacket::Action { body: Vec::new() }.encode();
    assert_eq!(empty.len(), 4);
    let p = TcpW3gsPacket::TurnPending {
        gap: 0,
        data: vec![1; 30],
    }
    .encode();
    assert_eq!(p.len(), 8 + 30);
    assert_eq!(u16::from_le_bytes([p[2], p[3]]) as usize, 8 + 30);
    let e = TcpW3gsPacket::TurnEmpty { gap: 4 }.encode();
    assert_eq!(e.len(), 6);
}

#[test]
fn turn_records_split_roundtrip() {
    let b1 = encode_action_body(&[1], 2, 77, &[0x10, 9, 8, 7, 0, 0, 0, 0]);
    let b2 = encode_action_body(&[1], 3, 78, &[0x11, 1, 0, 0, 0, 0, 0, 0]);
    let mut data = Vec::new();
    for (sender, body) in [(2u8, &b1), (3u8, &b2)] {
        data.push(sender);
        data.extend_from_slice(&(body.len() as u16).to_le_bytes());
        data.extend_from_slice(body);
    }
    let recs = split_turn_records(&data).expect("split");
    assert_eq!(recs.len(), 2);
    assert_eq!(recs[0].sender, 2);
    assert_eq!(recs[0].tick, 77);
    assert_eq!(recs[0].cmd_stream, vec![0x10, 9, 8, 7, 0, 0, 0, 0]);
    assert_eq!(recs[1].sender, 3);
    assert_eq!(recs[1].tick, 78);
    // 越界拒
    assert!(split_pump_batches(&[1, 5, 0, 0]).is_none());
}
