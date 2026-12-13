//! 局域网传输宿主·客机会话（`impl ClientSession` 分文件承载，2026-12-11 自 `lan_net.rs` 外移；
//! 私有方法统一升 `pub(super)`＝原「lan_net 内私有」等价可见域）。

use super::*;

impl ClientSession {
    pub(super) fn players(&self) -> Vec<u8> {
        self.slots
            .iter()
            .filter(|s| s.slot_status == 2 && s.is_computer == 0 && s.player_id != 0)
            .map(|s| s.player_id)
            .collect()
    }

    pub(super) fn send_pkt(&mut self, data: &[u8]) {
        let _ = self.stream.write_all(data);
    }

    pub(super) fn map_offset(&self) -> u32 {
        self.ingame
            .map_record
            .as_ref()
            .map(|r| r.received.len() as u32)
            .unwrap_or(0)
    }

    /// `0x42` 上报（state 恒 1：持图者 offset==total，需求方 offset<total；勘正③）。
    pub(super) fn reply_map_size(&mut self, state: u8, offset: u32) {
        let pkt = TcpW3gsPacket::MapSize {
            size_flag: state,
            map_size: offset,
        }
        .encode();
        self.send_pkt(&pkt);
    }

    /// `0x3D MAPCHECK` 到达：登记下载记录并回 `0x42`（C9；勘正③ state 恒 1）。
    pub(super) fn on_map_check(&mut self, map_path: String, file_size: u32, crc32: u32) {
        if self.ingame.map_record.is_none() {
            self.ingame.map_record = Some(MapDownload {
                file_idx: 1,
                map_path,
                total: file_size,
                crc32,
                state: 1,
                donor: 0,
                received: Vec::new(),
            });
        }
        if self.ingame.local_map {
            // 本地持图：作为供者，offset 报满档
            self.reply_map_size(1, file_size);
        } else {
            let offset = self.map_offset();
            self.reply_map_size(1, offset);
        }
    }

    /// `0x3F STARTDOWNLOAD`（需求方）：记录门 `state==1` → 4（事实⑧）。
    pub(super) fn on_download_start(&mut self, file_idx: u32) {
        if let Some(r) = self.ingame.map_record.as_mut() {
            if r.state == 1 && r.file_idx == file_idx {
                r.state = 4;
            }
        }
    }

    /// `0x3E STARTUPLOAD`（供者）：记录门 `state==1` → 2 + 记目标与起点（事实⑧）。
    pub(super) fn on_upload_start(&mut self, file_idx: u32, slot: u8, offset: u32) {
        let gate_ok = self
            .ingame
            .map_record
            .as_ref()
            .map(|r| r.state == 1)
            .unwrap_or(false);
        if !gate_ok {
            return;
        }
        let Some(bytes) = self.ingame.local_map_bytes.as_ref() else {
            return;
        };
        let total = bytes.len() as u32;
        let start = offset.min(total);
        if let Some(r) = self.ingame.map_record.as_mut() {
            r.state = 2;
        }
        self.ingame.upload = Some(ClientUpload {
            file_idx,
            target: slot,
            total,
            sent: start,
            acked_end: start,
        });
        self.pump_upload();
    }

    /// 供者分片泵（首波 8 片窗口，C9）。
    pub(super) fn pump_upload(&mut self) {
        let Some(mut up) = self.ingame.upload.take() else {
            return;
        };
        let my_pid = self.my_pid;
        if let Some(bytes) = self.ingame.local_map_bytes.as_ref() {
            let window = u32::from(MAP_FIRST_WAVE_CHUNKS) * MAP_CHUNK_MAX as u32;
            let mut out = Vec::new();
            while up.sent < up.total && up.sent < up.acked_end.saturating_add(window) {
                let len = map_chunk_len(up.total - up.sent) as usize;
                let start = up.sent as usize;
                let chunk = &bytes[start..start + len];
                out.push(
                    TcpW3gsPacket::MapPart {
                        src: my_pid,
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
                self.send_pkt(&pkt);
            }
        }
        self.ingame.upload = Some(up);
    }

    /// `0x43 MAPPART`（需求方收片）：严格顺序 + 单片 CRC + 全档 CRC 收口（事实⑧）。
    pub(super) fn on_map_part(
        &mut self,
        src: u8,
        dst: u8,
        file_idx: u32,
        crc: u32,
        data: Vec<u8>,
        events: &mut Vec<LanIngameEvent>,
    ) {
        if dst != self.my_pid || data.len() > MAP_CHUNK_MAX {
            return;
        }
        let Some(r) = self.ingame.map_record.as_ref() else {
            return;
        };
        if r.file_idx != file_idx || r.state != 4 || r.received.len() as u32 >= r.total {
            return;
        }
        if crc32_ieee(&data) != crc {
            let nok = TcpW3gsPacket::MapPartNotOk {
                src: self.my_pid,
                dst: src,
                file_idx,
            }
            .encode();
            self.send_pkt(&nok);
            return;
        }
        let r = self.ingame.map_record.as_mut().unwrap();
        r.received.extend_from_slice(&data);
        r.donor = src;
        let offset = r.received.len() as u32;
        if offset < r.total {
            self.reply_map_size(1, offset);
            // 分片 ACK（路由器侧靠 offset 推进在途窗口）
            let ack = TcpW3gsPacket::MapPartAck {
                src: self.my_pid,
                dst: src,
                file_idx,
                offset,
            }
            .encode();
            self.send_pkt(&ack);
            return;
        }
        // 全档收齐：CRC32 对拍
        let ok = {
            let r = self.ingame.map_record.as_ref().unwrap();
            crc32_ieee(&r.received) == r.crc32
        };
        if !ok {
            let r = self.ingame.map_record.as_mut().unwrap();
            r.received.clear();
            r.state = 1;
            self.reply_map_size(1, 0);
            return;
        }
        let landed = self.land_map();
        if let Some(r) = self.ingame.map_record.as_mut() {
            r.state = 5;
        }
        self.reply_map_size(
            5,
            self.ingame
                .map_record
                .as_ref()
                .map(|r| r.total)
                .unwrap_or(0),
        );
        let ack = TcpW3gsPacket::MapPartAck {
            src: self.my_pid,
            dst: src,
            file_idx,
            offset,
        }
        .encode();
        self.send_pkt(&ack);
        if let Some(path) = landed {
            events.push(LanIngameEvent::MapDownloadComplete { path });
        }
    }

    /// 落盘 `Maps\Download\<basename>`；返回落盘路径。
    pub(super) fn land_map(&self) -> Option<String> {
        let dir = self.ingame.download_dir.as_ref()?;
        let r = self.ingame.map_record.as_ref()?;
        let base = r
            .map_path
            .rsplit(['\\', '/'])
            .next()
            .filter(|s| !s.is_empty())
            .unwrap_or("downloaded.w3m");
        let target = dir.join("Maps").join("Download").join(base);
        if let Some(parent) = target.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(&target, &r.received).ok()?;
        Some(target.display().to_string())
    }

    /// `0x44`（供者收 ACK）：推进窗口；发完收齐 → 记录回 `state 1`（事实⑧）。
    pub(super) fn on_upload_ack(&mut self, src: u8, offset: u32) {
        let mut done = false;
        if let Some(up) = self.ingame.upload.as_mut() {
            if up.target == src && offset <= up.total {
                up.acked_end = up.acked_end.max(offset);
                done = up.sent >= up.total && up.acked_end >= up.total;
            }
        }
        if done {
            self.ingame.upload = None;
            if let Some(r) = self.ingame.map_record.as_mut() {
                r.state = 1;
            }
            self.reply_map_size(
                1,
                self.ingame
                    .local_map_bytes
                    .as_ref()
                    .map(|b| b.len() as u32)
                    .unwrap_or(0),
            );
        } else {
            self.pump_upload();
        }
    }

    /// `0x45`（供者收 NOT OK）：放弃上传，记录回 `state 1` 并重报（事实⑧）。
    pub(super) fn on_upload_notok(&mut self) {
        self.ingame.upload = None;
        if let Some(r) = self.ingame.map_record.as_mut() {
            r.state = 1;
        }
        self.reply_map_size(
            1,
            self.ingame
                .local_map_bytes
                .as_ref()
                .map(|b| b.len() as u32)
                .unwrap_or(0),
        );
    }

    /// `0x08` 到达：记装载位；全员齐 → 客机 state 6→7（事实⑦）。
    pub(super) fn on_loaded(&mut self, slot: u8, ingame: &mut Vec<LanIngameEvent>) {
        self.ingame.loaded_slots.insert(slot);
        if self.ingame.state < 6 {
            return;
        }
        let players = self.players();
        if players.is_empty() {
            return;
        }
        if players.iter().all(|p| self.ingame.loaded_slots.contains(p)) && self.ingame.state < 7 {
            self.ingame.state = 7;
            ingame.push(LanIngameEvent::InGameReady {
                my_pid: self.my_pid,
            });
        }
    }

    /// state 6 且图就绪（本地持图或下载完成）→ 上行 `0x23 GAMELOADED_SELF`。
    pub(super) fn try_send_loaded(&mut self) {
        if self.ingame.state != 6 || self.ingame.sent_loaded {
            return;
        }
        let map_ready = self.ingame.local_map
            || self
                .ingame
                .map_record
                .as_ref()
                .map(|r| r.state == 5)
                .unwrap_or(false);
        if !map_ready {
            return;
        }
        let pkt = TcpW3gsPacket::GameLoadedSelf.encode();
        self.send_pkt(&pkt);
        self.ingame.sent_loaded = true;
    }

    /// 回合帧（`0x0C` 空 / `0x48` pending）：日志窗 + 去重 + EMA + `0x27` ACK（C10）。
    pub(super) fn on_turn(&mut self, data: Option<&[u8]>, ingame: &mut Vec<LanIngameEvent>) {
        if self.ingame.state < 6 {
            return;
        }
        let now = Instant::now();
        let len = data.map(|d| d.len() as u16).unwrap_or(0);
        // ACK 条目按 4N 均分解码（`0x6f870250` 产品面），日志头恒 8B（不足补零）
        let mut head: Vec<u8> = data
            .map(|d| d[..d.len().min(8)].to_vec())
            .unwrap_or_default();
        head.resize(8, 0);
        let tick = self.ingame.turn.counter.wrapping_add(1) as u16;
        if let Some(back) = self.ingame.turn.journal.back() {
            if back.tick == tick && back.len == len && back.head == head {
                return; // 同 tick 前 4N 去重
            }
        }
        self.ingame.turn.counter += 1;
        if let Some(back) = self.ingame.turn.journal.back() {
            let delta = now.duration_since(back.at).as_millis() as u64;
            self.ingame.turn.ema_latency_ms = (self.ingame.turn.ema_latency_ms * 7 + delta) / 8;
        }
        self.ingame.turn.journal.push_back(JournalEntry {
            tick,
            len,
            head: head.clone(),
            at: now,
        });
        while self.ingame.turn.journal.len() > TURN_JOURNAL_SLOTS {
            self.ingame.turn.journal.pop_front();
        }
        if data.is_none() {
            self.ingame.turn.empty_count += 1;
        } else {
            self.ingame.turn.settle = self.ingame.turn.empty_count;
        }
        let entries: Vec<AckEntry> = self
            .ingame
            .turn
            .journal
            .iter()
            .take(ACK_MAX_GROUPS)
            .map(|e| AckEntry {
                tick: e.tick,
                data: e.head.clone(),
            })
            .collect();
        let ack = TcpW3gsPacket::Ack { entries }.encode();
        self.send_pkt(&ack);
        if let Some(d) = data {
            if let Some(records) = split_turn_records(d) {
                if !records.is_empty() {
                    ingame.push(LanIngameEvent::TurnReceived {
                        turn: tick,
                        records,
                    });
                }
            }
        }
    }

    /// 上行动作批泵（C10/C12）：`batch_wait_ms(n)` 限速，载荷=排队命令流串接。
    /// 引擎对合＝E-0341 增补 EV11 事实E11-⑥ `FUN_6f85c2d0` 体级闭（门
    /// `[*([this+0x148])+0x3c]!=0∧[this+0x210]!=0`→逐节点 delay→截止窗
    /// 延展原语 `FUN_6f845120(0,&delay)`→turn 发送臂 `FUN_6f863da0`；
    /// `n`=队列字节数语义 join；泵门旗安装域已闭＝EV12-③ pump 臂装载原语
    /// `FUN_6f164620` impl `6f165a10` 写 `[host+0x3c]` @0x6f165a42＝写读
    /// 对合（泵门读的旗即本原语装的值）；泵门旗域第三面＝EV13-④ cb1 族门
    /// 臂 `FUN_6f85f570` B 支 `[[node+0x148]+0x3c]==门 u32`（`39 48 3c`
    /// @0x6f85f644＝E12-③ 写读对合同域第三面，非零委托 `FUN_6f862d90`）；
    /// 精确商域已闭＝EV12-⑥
    /// delay(v)=max(0xc8, floor(0.8·v)) 全式闭——产品面零改）。
    pub(super) fn flush_actions(&mut self) {
        if self.ingame.state < 7 || self.ingame.pending_actions.is_empty() {
            return;
        }
        let now = Instant::now();
        let mut payload = Vec::new();
        for a in &self.ingame.pending_actions {
            payload.extend_from_slice(a);
        }
        let wait = u64::from(batch_wait_ms(payload.len() as u32));
        if let Some(last) = self.ingame.last_action_send {
            if (now.duration_since(last).as_millis() as u64) < wait {
                return;
            }
        }
        let my_pid = self.my_pid;
        let dsts: Vec<u8> = self
            .players()
            .into_iter()
            .filter(|p| *p != my_pid)
            .collect();
        let body = encode_action_body(&dsts, my_pid, self.ingame.turn.counter as u32, &payload);
        let pkt = TcpW3gsPacket::Action { body }.encode();
        self.send_pkt(&pkt);
        self.ingame.pending_actions.clear();
        self.ingame.last_action_send = Some(now);
    }

    /// 对局内定时面：装载上报 + 动作泵 + 保活 `0x29`（C10/C11）。
    pub(super) fn ingame_tick(&mut self) {
        self.try_send_loaded();
        self.flush_actions();
        let now = Instant::now();
        let interval = u64::from(keepalive_interval_ms(self.ingame.state));
        let due = match self.ingame.last_ping {
            None => true,
            Some(t) => now.duration_since(t).as_millis() as u64 >= interval,
        };
        if due {
            let pkt = TcpW3gsPacket::PingToRouter.encode();
            self.send_pkt(&pkt);
            self.ingame.last_ping = Some(now);
        }
    }

    /// 返回 `false` 表示连接已断开需清理。
    pub(super) fn poll(
        &mut self,
        events: &mut Vec<LanNetEvent>,
        ingame: &mut Vec<LanIngameEvent>,
    ) -> bool {
        let mut tmp = [0u8; 2048];
        let mut eof = false;
        loop {
            match self.stream.read(&mut tmp) {
                Ok(0) => {
                    eof = true;
                    break;
                }
                Ok(n) => self.rx_buf.extend_from_slice(&tmp[..n]),
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(_) => {
                    eof = true;
                    break;
                }
            }
        }
        loop {
            match try_split_frame(&self.rx_buf) {
                Ok(Some((op, payload, consumed))) => {
                    self.rx_buf.drain(..consumed);
                    let Some(pkt) = TcpW3gsPacket::decode(op, &payload) else {
                        continue;
                    };
                    match pkt {
                        TcpW3gsPacket::PingFromHost(v) => {
                            let pong = TcpW3gsPacket::PongToHost(v).encode();
                            let _ = self.stream.write_all(&pong);
                        }
                        TcpW3gsPacket::RejectJoin(reason) => {
                            let key = if reason == REJECT_JOIN_FULL {
                                "ERROR_ID_GAMEFULL"
                            } else {
                                "NETERROR_COULDNOTCONNECT"
                            };
                            events.push(LanNetEvent::JoinRejected { error_key: key });
                            return false;
                        }
                        TcpW3gsPacket::SlotInfoJoin {
                            slot_data,
                            player_id,
                            ..
                        } => {
                            if let Some((slots, _, _)) = decode_slot_data(&slot_data) {
                                self.slots = slots;
                            }
                            self.my_pid = player_id;
                            self.joined = true;
                            events.push(LanNetEvent::JoinedLobby {
                                my_pid: player_id,
                                slots: self.slots.clone(),
                                player_names: self.player_names.clone(),
                                game_name: self.game_name.clone(),
                                map_path: self.map_path.clone(),
                                speed: self.speed,
                            });
                        }
                        TcpW3gsPacket::PlayerInfo {
                            player_id,
                            player_name,
                            ..
                        } => {
                            self.player_names.insert(player_id, player_name);
                            if self.joined {
                                events.push(LanNetEvent::SlotsUpdated {
                                    slots: self.slots.clone(),
                                    player_names: self.player_names.clone(),
                                });
                            }
                        }
                        TcpW3gsPacket::PlayerLeft { player_id, .. } => {
                            self.player_names.remove(&player_id);
                            if player_id == 1 {
                                events.push(LanNetEvent::HostDisconnected);
                                return false;
                            }
                            if self.joined {
                                events.push(LanNetEvent::SlotsUpdated {
                                    slots: self.slots.clone(),
                                    player_names: self.player_names.clone(),
                                });
                            }
                        }
                        TcpW3gsPacket::SlotInfo { slot_data } => {
                            if let Some((slots, _, _)) = decode_slot_data(&slot_data) {
                                self.slots = slots;
                                if self.joined {
                                    events.push(LanNetEvent::SlotsUpdated {
                                        slots: self.slots.clone(),
                                        player_names: self.player_names.clone(),
                                    });
                                }
                            }
                        }
                        TcpW3gsPacket::MapCheck {
                            map_path,
                            file_size,
                            crc32,
                            ..
                        } => {
                            self.on_map_check(map_path, file_size, crc32);
                        }
                        TcpW3gsPacket::Chat { from_pid, .. } => {
                            if let Some(text) = pkt.lobby_chat_text() {
                                let from_name = self
                                    .player_names
                                    .get(&from_pid)
                                    .cloned()
                                    .unwrap_or_else(|| format!("Player{from_pid}"));
                                events.push(LanNetEvent::ChatReceived {
                                    from_pid,
                                    from_name,
                                    text,
                                });
                            }
                        }
                        // ── C12 屏 11 Start → 对局内交接 ──
                        TcpW3gsPacket::CountdownStart => {
                            if self.ingame.state < 5 {
                                self.ingame.state = 5;
                            }
                            events.push(LanNetEvent::GameStarting);
                        }
                        TcpW3gsPacket::CountdownEnd => {
                            if self.ingame.state < 6 {
                                self.ingame.state = 6;
                            }
                            self.try_send_loaded();
                        }
                        // ── C9 地图传输族 ──
                        TcpW3gsPacket::DownloadStart { file_idx, .. } => {
                            self.on_download_start(file_idx);
                        }
                        TcpW3gsPacket::UploadStart {
                            file_idx,
                            slot,
                            offset,
                        } => {
                            self.on_upload_start(file_idx, slot, offset);
                        }
                        TcpW3gsPacket::MapPart {
                            src,
                            dst,
                            file_idx,
                            crc32,
                            data,
                        } => {
                            self.on_map_part(src, dst, file_idx, crc32, data, ingame);
                        }
                        TcpW3gsPacket::MapPartAck { src, offset, .. } => {
                            self.on_upload_ack(src, offset);
                        }
                        TcpW3gsPacket::MapPartNotOk { .. } => {
                            self.on_upload_notok();
                        }
                        // ── C10/C12 回合与装载 ──
                        TcpW3gsPacket::PlayerLoaded { slot } => {
                            self.on_loaded(slot, ingame);
                        }
                        TcpW3gsPacket::TurnEmpty { .. } => {
                            self.on_turn(None, ingame);
                        }
                        TcpW3gsPacket::TurnPending { data, .. } => {
                            self.on_turn(Some(&data), ingame);
                        }
                        TcpW3gsPacket::GameLoadedSelf => {}
                        // ── C11 掉线/踢出 ──
                        TcpW3gsPacket::Kick => {
                            ingame.push(LanIngameEvent::Kicked { reason: None });
                            return false;
                        }
                        TcpW3gsPacket::InGameReason(r) => {
                            ingame.push(LanIngameEvent::LeaveReason(r));
                        }
                        _ => {}
                    }
                }
                Ok(None) => break,
                Err(_) => {
                    eof = true;
                    break;
                }
            }
        }
        if eof {
            if self.joined {
                events.push(LanNetEvent::HostDisconnected);
            } else {
                events.push(LanNetEvent::JoinRejected {
                    error_key: "NETERROR_COULDNOTCONNECT",
                });
            }
            return false;
        }
        self.ingame_tick();
        true
    }
}
