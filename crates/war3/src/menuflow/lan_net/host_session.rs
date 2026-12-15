//! 局域网传输宿主·房主会话（`impl HostSession` 分文件承载，2026-12-11 自 `lan_net.rs` 外移；
//! 私有方法统一升 `pub(super)`＝原「lan_net 内私有」等价可见域）。

use super::*;

impl HostSession {
    pub(super) fn players_current(&self) -> u32 {
        self.slots
            .iter()
            .filter(|s| s.slot_status == 2 && s.is_computer == 0)
            .count()
            .max(1) as u32
    }

    pub(super) fn slots_open(&self) -> u32 {
        self.slots.iter().filter(|s| s.slot_status == 0).count() as u32
    }

    pub(super) fn build_game_info_packet(&self) -> Vec<u8> {
        // E-0331 增补 Q10：speed 与 adv_flags 是 statString 明文的两个分立字段，无位折叠。
        // 地图尺寸/CRC 暂为占位（真值供给面沿 `0x3D MAPCHECK` 的 `map_bytes` 通道；任务记录未决⑦）。
        let stat = build_stat_string_encoded(
            self.speed,
            self.adv_flags,
            128,
            128,
            0,
            &self.map_path,
            &self.host_name,
        );
        UdpW3gsPacket::GameInfo {
            product: PRODUCT_W3XP,
            version: VERSION_127,
            host_counter: self.host_counter,
            entry_key: self.entry_key,
            game_name: self.game_name.clone(),
            stat_encoded: stat,
            slots_total: self.slots.len().max(1) as u32,
            // game_type 值域未证（任务记录未决⑥）：创常图暂取 1；存档局 bit 0x200 的完整构成待证。
            game_type: 1,
            players_current: self.players_current(),
            slots_open: self.slots_open(),
            uptime: self.started_at.elapsed().as_secs() as u32,
            host_port: self.listen_port,
        }
        .encode()
    }

    pub(super) fn send_udp_broadcast(&self, pkt: &[u8]) {
        if let Some(udp) = &self.udp {
            let _ = udp.send_to(
                pkt,
                SocketAddrV4::new(Ipv4Addr::BROADCAST, self.udp_broadcast_port),
            );
            let _ = udp.send_to(
                pkt,
                SocketAddrV4::new(Ipv4Addr::LOCALHOST, self.udp_broadcast_port),
            );
        }
    }

    pub(super) fn broadcast_create_and_info(&self) {
        let create = UdpW3gsPacket::CreateGame {
            product: PRODUCT_W3XP,
            version: VERSION_127,
            host_counter: self.host_counter,
        }
        .encode();
        self.send_udp_broadcast(&create);
        let info = self.build_game_info_packet();
        self.send_udp_broadcast(&info);
    }

    pub(super) fn broadcast_refresh(&self) {
        let pkt = UdpW3gsPacket::RefreshGame {
            host_counter: self.host_counter,
            players_current: self.players_current(),
            slots_open: self.slots_open(),
        }
        .encode();
        self.send_udp_broadcast(&pkt);
    }

    pub(super) fn broadcast_decreate(&self) {
        let pkt = UdpW3gsPacket::DecreateGame {
            host_counter: self.host_counter,
        }
        .encode();
        self.send_udp_broadcast(&pkt);
    }

    pub(super) fn send_to_all_peers(&mut self, data: &[u8]) {
        for p in &mut self.peers {
            if p.player_id.is_some() {
                let _ = p.stream.write_all(data);
            }
        }
    }

    pub(super) fn broadcast_slotinfo(&mut self) {
        let sd = encode_slot_data(&self.slots, self.random_seed, 3);
        let pkt = TcpW3gsPacket::SlotInfo { slot_data: sd }.encode();
        self.send_to_all_peers(&pkt);
    }

    /// 在场玩家 pid（占用槽且非电脑）。
    pub(super) fn players(&self) -> Vec<u8> {
        self.slots
            .iter()
            .filter(|s| s.slot_status == 2 && s.is_computer == 0 && s.player_id != 0)
            .map(|s| s.player_id)
            .collect()
    }

    pub(super) fn send_to_pid(&mut self, pid: u8, data: &[u8]) {
        for p in &mut self.peers {
            if p.player_id == Some(pid) {
                let _ = p.stream.write_all(data);
            }
        }
    }

    pub(super) fn forward_to_pid(&mut self, pid: u8, data: &[u8]) {
        if pid != 1 {
            self.send_to_pid(pid, data);
        }
    }

    /// 释放玩家槽位与对局内簿记（踢人/掉线共用）。
    pub(super) fn release_player(&mut self, pid: u8) {
        self.player_names.remove(&pid);
        if let Some(s) = self.slots.iter_mut().find(|s| s.player_id == pid) {
            s.player_id = 0;
            s.download_percent = 255;
            s.slot_status = 0;
            s.is_computer = 0;
        }
        self.ingame.ack.remove(&pid);
        self.ingame.transfers.remove(&pid);
        self.ingame.loaded.remove(&pid);
    }

    /// `0x42` 到达：更新传输槽记录并尝试调度（C9）。
    pub(super) fn on_map_state(&mut self, pid: u8, state: u8, offset: u32) {
        let total = self
            .ingame
            .map_bytes
            .as_ref()
            .map(|b| b.len() as u32)
            .unwrap_or(0);
        let entry = self.ingame.transfers.entry(pid).or_insert(PeerTransfer {
            state: 0,
            offset: 0,
            total,
        });
        entry.total = total;
        entry.state = state;
        entry.offset = offset;
        if self.ingame.router_state >= 3 {
            self.try_schedule_map();
        }
    }

    /// 下载调度器（事实⑧ `0x6f86efb0` 产品面）：需求方 `state==1 ∧ offset<total`，
    /// 供者优先房主本地文件，否则 `state==1 ∧ offset==total` 的客机。
    pub(super) fn try_schedule_map(&mut self) {
        if self.ingame.upload.is_some() {
            return;
        }
        let host_total = self.ingame.map_bytes.as_ref().map(|b| b.len() as u32);
        let requester = self
            .ingame
            .transfers
            .iter()
            .find(|(_, t)| t.state == 1 && t.total > 0 && t.offset < t.total)
            .map(|(&pid, _)| pid);
        let Some(requester) = requester else { return };
        if let Some(total) = host_total.filter(|t| *t > 0) {
            // 房主直供：0x3F 给请求者 + 首波分片
            let pkt = TcpW3gsPacket::DownloadStart {
                file_idx: 1,
                slot: 1,
            }
            .encode();
            self.send_to_pid(requester, &pkt);
            if let Some(t) = self.ingame.transfers.get_mut(&requester) {
                t.state = 4;
            }
            self.ingame.upload = Some(HostUpload {
                target: requester,
                file_idx: 1,
                total,
                sent: 0,
                acked_end: 0,
            });
            self.host_pump_upload();
            return;
        }
        // 客机间：挑一个持图客机作供者
        let donor = self
            .ingame
            .transfers
            .iter()
            .find(|(&pid, t)| {
                pid != requester && t.state == 1 && t.total > 0 && t.offset >= t.total
            })
            .map(|(&pid, _)| pid);
        let Some(donor) = donor else { return };
        let up = TcpW3gsPacket::UploadStart {
            file_idx: 1,
            slot: requester,
            offset: 0,
        }
        .encode();
        self.send_to_pid(donor, &up);
        let down = TcpW3gsPacket::DownloadStart {
            file_idx: 1,
            slot: donor,
        }
        .encode();
        self.send_to_pid(requester, &down);
        if let Some(t) = self.ingame.transfers.get_mut(&donor) {
            t.state = 2;
        }
        if let Some(t) = self.ingame.transfers.get_mut(&requester) {
            t.state = 4;
        }
    }

    /// 房主直供分片泵：在途窗口 = 首波 8 片（事实⑧）。
    pub(super) fn host_pump_upload(&mut self) {
        let Some(mut up) = self.ingame.upload.take() else {
            return;
        };
        if let Some(bytes) = self.ingame.map_bytes.as_ref() {
            let window = u32::from(MAP_FIRST_WAVE_CHUNKS) * MAP_CHUNK_MAX as u32;
            let mut out = Vec::new();
            while up.sent < up.total && up.sent < up.acked_end.saturating_add(window) {
                let len = map_chunk_len(up.total - up.sent) as usize;
                let start = up.sent as usize;
                let chunk = &bytes[start..start + len];
                out.push(
                    TcpW3gsPacket::MapPart {
                        src: 1,
                        dst: up.target,
                        file_idx: up.file_idx,
                        crc32: crc32_ieee(chunk),
                        data: chunk.to_vec(),
                    }
                    .encode(),
                );
                up.sent += len as u32;
            }
            for pkt in out {
                self.send_to_pid(up.target, &pkt);
            }
        }
        self.ingame.upload = Some(up);
    }

    /// `0x44` 回执（dst==1）：推进在途窗口；全档发完且收齐 → 槽记录 offset=total。
    pub(super) fn on_host_upload_ack(&mut self, src: u8, offset: u32) {
        if let Some(up) = self.ingame.upload.as_mut() {
            if up.target == src {
                up.acked_end = up.acked_end.max(offset);
            }
        }
        self.host_pump_upload();
        let done = self
            .ingame
            .upload
            .as_ref()
            .map(|u| u.sent >= u.total && u.acked_end >= u.total)
            .unwrap_or(false);
        if done {
            if let Some(up) = self.ingame.upload.take() {
                if let Some(t) = self.ingame.transfers.get_mut(&up.target) {
                    t.offset = t.total;
                    t.state = 5;
                }
            }
        }
    }

    /// `0x23` 到达（门 `router_state==3` + 玩家记录 bit0 未置，事实⑦）。
    pub(super) fn on_client_loaded(&mut self, pid: u8, ingame: &mut Vec<LanIngameEvent>) {
        if self.ingame.router_state != 3 {
            return;
        }
        if !self.ingame.loaded.insert(pid) {
            return;
        }
        let pkt = TcpW3gsPacket::PlayerLoaded { slot: pid }.encode();
        self.send_to_all_peers(&pkt);
        self.check_all_loaded(ingame);
    }

    /// 全员装载检查（事实⑦ `0x6f86dc10`）：全齐 → `Router_EnterPlaying` state=6。
    pub(super) fn check_all_loaded(&mut self, ingame: &mut Vec<LanIngameEvent>) {
        let players = self.players();
        if players.is_empty() {
            return;
        }
        if players.iter().all(|p| self.ingame.loaded.contains(p)) {
            self.ingame.router_state = 6;
            self.ingame.last_turn_at = None;
            self.ingame.last_gap_ms = 0;
            self.ingame.inflight = None;
            self.ingame.inflight_since_ms = None;
            self.ingame.lag_timeout_fired = false;
            ingame.push(LanIngameEvent::InGameReady { my_pid: 1 });
        }
    }

    /// `0x27` ACK（事实⑨）：lag 累计 cap + 到齐归并。
    pub(super) fn on_client_ack(
        &mut self,
        pid: u8,
        entries: &[AckEntry],
        ingame: &mut Vec<LanIngameEvent>,
    ) {
        let now_ms = self.started_at.elapsed().as_millis() as u64;
        let a = self.ingame.ack.entry(pid).or_insert(PeerAck {
            acked_upto: 0,
            last_progress_ms: now_ms,
            lag_ms: 0,
        });
        let delta = now_ms.saturating_sub(a.last_progress_ms) as u32;
        a.lag_ms = lag_accumulate(a.lag_ms, delta);
        a.last_progress_ms = now_ms;
        for e in entries.iter().take(ACK_MAX_GROUPS) {
            a.acked_upto = a.acked_upto.max(u64::from(e.tick));
        }
        self.try_merge_turn(ingame);
    }

    pub(super) fn try_merge_turn(&mut self, ingame: &mut Vec<LanIngameEvent>) {
        let Some(inf_turn) = self.ingame.inflight.as_ref().map(|i| i.turn) else {
            return;
        };
        let players = self.players();
        if players.is_empty() {
            return;
        }
        // 房主自身（pid 1）无 ACK 面：只等客机到齐
        let ready = players.iter().filter(|p| **p != 1).all(|p| {
            self.ingame
                .ack
                .get(p)
                .map(|a| a.acked_upto >= inf_turn)
                .unwrap_or(false)
        });
        if !ready {
            return;
        }
        if let Some(inf) = self.ingame.inflight.take() {
            self.ingame.inflight_since_ms = None;
            if !inf.records.is_empty() {
                ingame.push(LanIngameEvent::TurnMerged {
                    turn: inf.turn,
                    records: inf.records,
                });
            }
        }
    }

    /// 回合下发节拍（事实⑨ `0x6f874a10` 产品面）：单在途 + 全 ACK 归并；
    /// pending → `0x48`（gap=0）；空 → `0x0C`（gap 算式）；lag 硬超时事件。
    pub(super) fn host_turn_tick(&mut self, now: Instant, ingame: &mut Vec<LanIngameEvent>) {
        if self.ingame.router_state != 6 {
            return;
        }
        if self.peers.iter().all(|p| p.player_id.is_none()) {
            return;
        }
        let now_ms = now.duration_since(self.started_at).as_millis() as u64;
        if let Some(since) = self.ingame.inflight_since_ms {
            if now_ms.saturating_sub(since) >= LAG_HARD_TIMEOUT_MS && !self.ingame.lag_timeout_fired
            {
                self.ingame.lag_timeout_fired = true;
                ingame.push(LanIngameEvent::LagTimeout);
            }
        }
        self.try_merge_turn(ingame);
        if self.ingame.inflight.is_some() {
            return;
        }
        let due = match self.ingame.last_turn_at {
            None => true,
            Some(t) => now.duration_since(t).as_millis() as u64 >= TURN_TICK_INTERVAL_MS,
        };
        if !due {
            return;
        }
        let is_pending = !self.ingame.pending.is_empty();
        let (data, records) = if is_pending {
            (
                std::mem::take(&mut self.ingame.pending),
                std::mem::take(&mut self.ingame.pending_records),
            )
        } else {
            (Vec::new(), Vec::new())
        };
        let gap = if is_pending {
            0
        } else {
            turn_gap_ms(now_ms, self.ingame.last_gap_ms, self.ingame.latency_ms)
        };
        let pkt = if is_pending {
            TcpW3gsPacket::TurnPending { gap, data }
        } else {
            TcpW3gsPacket::TurnEmpty { gap }
        }
        .encode();
        self.ingame.turn_no += 1;
        if !is_pending {
            self.ingame.last_gap_ms = now_ms;
        }
        self.ingame.inflight = Some(SentTurn {
            turn: self.ingame.turn_no,
            records,
        });
        self.ingame.inflight_since_ms = Some(now_ms);
        self.ingame.last_turn_at = Some(now);
        self.send_to_all_peers(&pkt);
    }

    /// 保活看门（事实⑩ `0x6f875f30` 间隔表）：超时客机剔除。
    pub(super) fn host_watchdog(&mut self, now: Instant) {
        let interval = u64::from(keepalive_interval_ms(self.ingame.router_state));
        let mut dead = Vec::new();
        for (i, p) in self.peers.iter().enumerate() {
            if p.player_id.is_some() && now.duration_since(p.last_rx).as_millis() as u64 > interval
            {
                dead.push(i);
            }
        }
        for i in dead.into_iter().rev() {
            let p = self.peers.remove(i);
            if let Some(pid) = p.player_id {
                self.release_player(pid);
            }
        }
    }

    pub(super) fn poll(&mut self, events: &mut Vec<LanNetEvent>, ingame: &mut Vec<LanIngameEvent>) {
        // 1. 回应 UDP 找房 `0x2F SEARCHGAME` + 每 5s 刷新广播 `0x32`
        if let Some(udp) = &self.udp {
            let mut buf = [0u8; 4096];
            let mut reply_targets = Vec::new();
            while let Ok((n, src)) = udp.recv_from(&mut buf) {
                if let Some(UdpW3gsPacket::SearchGame { .. }) = UdpW3gsPacket::decode(&buf[..n]) {
                    reply_targets.push(src);
                }
            }
            if !reply_targets.is_empty() {
                let info = self.build_game_info_packet();
                for dst in reply_targets {
                    let _ = udp.send_to(&info, dst);
                }
            }
        }
        let now = Instant::now();
        if now.duration_since(self.last_refresh) >= Duration::from_millis(W3GS_ADVERTISE_REFRESH_MS)
        {
            self.broadcast_refresh();
            let info = self.build_game_info_packet();
            self.send_udp_broadcast(&info);
            self.last_refresh = now;
        }
        // 2. 接受新 TCP 连接
        while let Ok((stream, _)) = self.listener.accept() {
            let _ = stream.set_nodelay(true);
            let _ = stream.set_nonblocking(true);
            self.peers.push(PeerConn {
                stream,
                rx_buf: Vec::new(),
                player_id: None,
                player_name: String::new(),
                last_rx: Instant::now(),
            });
        }
        // 3. 读取并处理所有客机数据包
        let mut dead = Vec::new();
        let mut packets = Vec::new();
        let mut tmp = [0u8; 2048];
        for (idx, p) in self.peers.iter_mut().enumerate() {
            loop {
                match p.stream.read(&mut tmp) {
                    Ok(0) => {
                        dead.push(idx);
                        break;
                    }
                    Ok(n) => {
                        p.rx_buf.extend_from_slice(&tmp[..n]);
                        p.last_rx = Instant::now();
                    }
                    Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                    Err(_) => {
                        dead.push(idx);
                        break;
                    }
                }
            }
            loop {
                match try_split_frame(&p.rx_buf) {
                    Ok(Some((op, payload, consumed))) => {
                        p.rx_buf.drain(..consumed);
                        if let Some(pkt) = TcpW3gsPacket::decode(op, &payload) {
                            packets.push((idx, pkt));
                        }
                    }
                    Ok(None) => break,
                    Err(_) => {
                        dead.push(idx);
                        break;
                    }
                }
            }
        }
        for (idx, pkt) in packets {
            if dead.contains(&idx) {
                continue;
            }
            match pkt {
                TcpW3gsPacket::ReqJoin { player_name, .. } => {
                    let open_idx = self.slots.iter().position(|s| s.slot_status == 0);
                    let Some(slot_i) = open_idx else {
                        let rej = TcpW3gsPacket::RejectJoin(REJECT_JOIN_FULL).encode();
                        let _ = self.peers[idx].stream.write_all(&rej);
                        dead.push(idx);
                        continue;
                    };
                    let pid = self.next_pid;
                    self.next_pid = self.next_pid.saturating_add(1);
                    let pname = if player_name.trim().is_empty() {
                        format!("Player{pid}")
                    } else {
                        player_name
                    };
                    self.slots[slot_i].player_id = pid;
                    self.slots[slot_i].download_percent = 100;
                    self.slots[slot_i].slot_status = 2;
                    self.slots[slot_i].is_computer = 0;
                    self.player_names.insert(pid, pname.clone());
                    self.peers[idx].player_id = Some(pid);
                    self.peers[idx].player_name = pname.clone();

                    // 发送 SLOTINFOJOIN + 全员 PLAYERINFO + MAPCHECK 给新客机
                    let sd = encode_slot_data(&self.slots, self.random_seed, 3);
                    let join_ack = TcpW3gsPacket::SlotInfoJoin {
                        slot_data: sd,
                        player_id: pid,
                        external_addr: encode_sockaddr_v4(Ipv4Addr::LOCALHOST, self.listen_port),
                    }
                    .encode();
                    let _ = self.peers[idx].stream.write_all(&join_ack);
                    for (&other_pid, other_name) in &self.player_names {
                        if other_pid != pid {
                            let pi = TcpW3gsPacket::PlayerInfo {
                                counter: self.host_counter,
                                player_id: other_pid,
                                player_name: other_name.clone(),
                            }
                            .encode();
                            let _ = self.peers[idx].stream.write_all(&pi);
                        }
                    }
                    let (map_size, map_crc) = match &self.ingame.map_bytes {
                        Some(b) => (b.len() as u32, crc32_ieee(b)),
                        None => (0, 0),
                    };
                    let mc = TcpW3gsPacket::MapCheck {
                        map_path: self.map_path.clone(),
                        file_size: map_size,
                        crc32: map_crc,
                        xoro: 0,
                        sha1: [0u8; 20],
                    }
                    .encode();
                    let _ = self.peers[idx].stream.write_all(&mc);

                    // 广播新玩家 PLAYERINFO 与最新 SLOTINFO 给其他在场客机
                    let new_pi = TcpW3gsPacket::PlayerInfo {
                        counter: self.host_counter,
                        player_id: pid,
                        player_name: pname,
                    }
                    .encode();
                    for (j, peer) in self.peers.iter_mut().enumerate() {
                        if j != idx && peer.player_id.is_some() {
                            let _ = peer.stream.write_all(&new_pi);
                        }
                    }
                    self.broadcast_slotinfo();
                    self.broadcast_refresh();
                    events.push(LanNetEvent::SlotsUpdated {
                        slots: self.slots.clone(),
                        player_names: self.player_names.clone(),
                    });
                }
                TcpW3gsPacket::Chat {
                    to_pids,
                    flag,
                    extra,
                    ..
                } => {
                    let Some(from_pid) = self.peers[idx].player_id else {
                        continue;
                    };
                    match flag {
                        CHAT_FLAG_LOBBY => {
                            let end = extra.iter().position(|&b| b == 0).unwrap_or(extra.len());
                            let text = String::from_utf8_lossy(&extra[..end]).into_owned();
                            let from_name = self
                                .player_names
                                .get(&from_pid)
                                .cloned()
                                .unwrap_or_else(|| format!("Player{from_pid}"));
                            // 改写为 0x0F 转发给在场客机
                            let fwd = TcpW3gsPacket::Chat {
                                from_host: true,
                                to_pids: if to_pids.is_empty() {
                                    vec![0xFF]
                                } else {
                                    to_pids
                                },
                                from_pid,
                                flag,
                                extra,
                            }
                            .encode();
                            for (j, peer) in self.peers.iter_mut().enumerate() {
                                if j != idx && peer.player_id.is_some() {
                                    let _ = peer.stream.write_all(&fwd);
                                }
                            }
                            events.push(LanNetEvent::ChatReceived {
                                from_pid,
                                from_name,
                                text,
                            });
                        }
                        CHAT_FLAG_RACE_CHANGE
                        | CHAT_FLAG_TEAM_CHANGE
                        | CHAT_FLAG_COLOR_CHANGE
                        | CHAT_FLAG_HANDICAP_CHANGE => {
                            let slot_idx = self.slots.iter().position(|s| s.player_id == from_pid);
                            if let (Some(&val), Some(slot_idx)) = (extra.first(), slot_idx) {
                                if flag == CHAT_FLAG_TEAM_CHANGE {
                                    // E-0321 增补 Q3 队伍申请链（FUN_6f286670 零桥定谳）：房主侧
                                    // 申请应用与本地选队同原语——自定义势力＝槽位重派（槽数守恒），
                                    // 标准势力＝rec[4] 直写；整笔拒绝（无目标槽等）＝零变化。
                                    let fixed: Vec<bool> = self
                                        .slots
                                        .iter()
                                        .map(|s| self.custom_forces && s.is_computer != 0)
                                        .collect();
                                    if !crate::glue::teamsetup::apply_team_change(
                                        &mut self.slots,
                                        slot_idx,
                                        val,
                                        self.custom_forces,
                                        self.custom_forces,
                                        &fixed,
                                    ) {
                                        // 原版整笔拒绝＝静默零变化（无广播无事件）。
                                        continue;
                                    }
                                } else if let Some(slot) =
                                    self.slots.iter_mut().find(|s| s.player_id == from_pid)
                                {
                                    match flag {
                                        CHAT_FLAG_RACE_CHANGE => slot.race = val,
                                        CHAT_FLAG_COLOR_CHANGE => slot.color = val,
                                        CHAT_FLAG_HANDICAP_CHANGE => slot.handicap = val,
                                        _ => {}
                                    }
                                }
                                self.broadcast_slotinfo();
                                events.push(LanNetEvent::SlotsUpdated {
                                    slots: self.slots.clone(),
                                    player_names: self.player_names.clone(),
                                });
                            }
                        }
                        _ => {}
                    }
                }
                TcpW3gsPacket::LeaveGame(reason) => {
                    // C11：`0x21` → 记录 reason，发 `0x1B` 给该客机 + `0x06` relay 给其余人
                    if let Some(pid) = self.peers[idx].player_id {
                        let kick = TcpW3gsPacket::Kick.encode();
                        let _ = self.peers[idx].stream.write_all(&kick);
                        if let Some(name) = self.player_names.get(&pid).cloned() {
                            let pi = TcpW3gsPacket::PlayerInfo {
                                counter: self.host_counter,
                                player_id: pid,
                                player_name: name,
                            }
                            .encode();
                            for (j, p) in self.peers.iter_mut().enumerate() {
                                if j != idx && p.player_id.is_some() {
                                    let _ = p.stream.write_all(&pi);
                                }
                            }
                        }
                        self.ingame.ack.remove(&pid);
                        self.ingame.transfers.remove(&pid);
                        self.ingame.loaded.remove(&pid);
                    }
                    let _ = reason;
                    dead.push(idx);
                }
                // ── C9 地图分片传输 ──
                TcpW3gsPacket::MapSize {
                    size_flag,
                    map_size,
                } => {
                    if let Some(pid) = self.peers[idx].player_id {
                        self.on_map_state(pid, size_flag, map_size);
                    }
                }
                TcpW3gsPacket::MapPart {
                    src,
                    dst,
                    file_idx,
                    crc32,
                    data,
                } => {
                    let fwd = TcpW3gsPacket::MapPart {
                        src,
                        dst,
                        file_idx,
                        crc32,
                        data,
                    }
                    .encode();
                    self.forward_to_pid(dst, &fwd);
                }
                TcpW3gsPacket::MapPartAck {
                    src,
                    dst,
                    file_idx,
                    offset,
                } => {
                    if dst == 1 {
                        self.on_host_upload_ack(src, offset);
                    } else {
                        let fwd = TcpW3gsPacket::MapPartAck {
                            src,
                            dst,
                            file_idx,
                            offset,
                        }
                        .encode();
                        self.forward_to_pid(dst, &fwd);
                    }
                }
                TcpW3gsPacket::MapPartNotOk { src, dst, file_idx } => {
                    if dst == 1 {
                        // 房主供片被否：弃上传、记录回可调度态，等需求方重报
                        if let Some(up) = self.ingame.upload.take() {
                            if let Some(t) = self.ingame.transfers.get_mut(&up.target) {
                                t.offset = 0;
                                t.state = 1;
                            }
                        }
                    } else {
                        let fwd = TcpW3gsPacket::MapPartNotOk { src, dst, file_idx }.encode();
                        self.forward_to_pid(dst, &fwd);
                    }
                }
                // ── C12 就绪链 ──
                TcpW3gsPacket::GameLoadedSelf => {
                    if let Some(pid) = self.peers[idx].player_id {
                        self.on_client_loaded(pid, ingame);
                    }
                }
                // ── C10 锁步 ──
                TcpW3gsPacket::Action { body } => {
                    if let Some(pid) = self.peers[idx].player_id {
                        if body.len() <= ACTION_MAX_DATA {
                            self.ingame.pending.push(pid);
                            self.ingame
                                .pending
                                .extend_from_slice(&(body.len() as u16).to_le_bytes());
                            self.ingame.pending.extend_from_slice(&body);
                            if let Some((_dsts, _src, tick, payload)) =
                                crate::glue::w3gs::decode_action_body(&body)
                            {
                                self.ingame.pending_records.push(TurnActionRecord {
                                    sender: pid,
                                    tick,
                                    cmd_stream: payload.to_vec(),
                                });
                            }
                        }
                    }
                }
                TcpW3gsPacket::Ack { entries } => {
                    if let Some(pid) = self.peers[idx].player_id {
                        self.on_client_ack(pid, &entries, ingame);
                    }
                }
                // ── C11 保活 ping 对 ──
                TcpW3gsPacket::PingToRouter => {
                    if let Some(pid) = self.peers[idx].player_id {
                        let _ = pid;
                        let counter = self.peers[idx].last_rx.elapsed().as_secs() as u8;
                        let pong = TcpW3gsPacket::RouterPing(counter).encode();
                        let _ = self.peers[idx].stream.write_all(&pong);
                        self.ingame.ping_counter = self.ingame.ping_counter.wrapping_add(1);
                    }
                }
                _ => {}
            }
        }
        // 4. 清理断线/离开的客机并释放槽位
        dead.sort_unstable();
        dead.dedup();
        let mut left_pids = Vec::new();
        for idx in dead.into_iter().rev() {
            let p = self.peers.remove(idx);
            if let Some(pid) = p.player_id {
                left_pids.push(pid);
            }
        }
        if !left_pids.is_empty() {
            for pid in left_pids {
                self.release_player(pid);
                // 对局启动后退场由 0x1B/0x0B 通道承担，0x07 只用于大厅面
                if self.ingame.router_state < 6 {
                    let pkt = TcpW3gsPacket::PlayerLeft {
                        player_id: pid,
                        reason: 7,
                    }
                    .encode();
                    self.send_to_all_peers(&pkt);
                }
            }
            self.broadcast_slotinfo();
            self.broadcast_refresh();
            events.push(LanNetEvent::SlotsUpdated {
                slots: self.slots.clone(),
                player_names: self.player_names.clone(),
            });
        }
        let now = Instant::now();
        self.host_watchdog(now);
        self.host_turn_tick(now, ingame);
    }
}
