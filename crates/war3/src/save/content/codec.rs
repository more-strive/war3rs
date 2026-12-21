//! 存档内容层·内容编解码与 adler32/zlib 存储流（2026-12-11 自 `content.rs` 外移）。

use super::*;

/// 存档线 Pending 清单（未证不实现不冒充；逐条锚证据未决号）。
pub const SAVEGAME_PENDING: &[&str] = &[
    ".w3z 档名/目录命名未证（语料缺——E-0119 未决④/E-0206）；已证路径族=\
     Save\\Profile%d 空位搜索+Campaigns.w3p（E-0160 事实④）",
    "期望输出长=调用方供给（槽 12 param_2 avail_out 语义）；档内自描述长度\
     域未证——E-0119 未决⑤",
    "内容分段帧（section 计数/次序）=模型层；原版内容域帧未开档（E-0119 未\
     决⑤：档级头/魔数未证，不发明）",
    "块头双校验被哈希域已定案（E-0092 增补结论②：crc1=块头 8B〔+4 槽清零参\
     与〕+crc2=载荷〔len=[src+0xC]〕·fold16 在调用方）——写侧行为面仍承载 \
     crc32(载荷) 双槽，真域计算勘正待后续写码刀",
    "压缩泵本体未实现（E-0081 公开源码域转写归后续刀）——写侧=RFC1950 \
     stored 块（zlib 合法 level 0 输出）；读侧走真解码器",
    "载荷 >0xFFFF 读侧不可自档恢复（E-0119 未决③：kind=载荷长低 16 位）\
     ——写侧按 ≤0xFFFF 分块",
    "引擎实体序列化面未证（E-0229 G-1 .wgc 288B 记录族≠存档面）——实体面\
     =装载审计摘要承载，恢复侧不回写",
    "玩家 gold/lumber 等资源域未证——玩家状态面=会话记录九域 raw",
    "JASS Instance 逐名存/恢复面=形状级（E-0211 FUN_6f7f0690 只锚不展开）\
     ——脚本全局/串堆不入档，恢复后脚本域=重新装载产物",
    "触发器写方枚举序/档内身份编码未证——句柄=模型身份标签；未注册触发器\
     不入捕获面",
    "blight 域面（E-0278 增补 JGAP-EV §Q5 七字段序；R160 增补（BLIGHT-EV2）\
     写/读序全同＝枚举序定谳＋ref 走查捕获源序）序列化环已闭（写/读转录在库\
     blight_domain_save_write/read）——活效果对象产品捕获面未建模，未入五面\
     模型帧",
];

// ---------------------------------------------------------------------------
// encode / decode（模型帧固定序；严格 EOF）
// ---------------------------------------------------------------------------

/// 内容编码（写原语序固定；[`prim_va`] 语义）。
pub fn encode_savegame(c: &SavegameContent) -> Vec<u8> {
    let mut w = WireWriter::new();
    // map 面。
    w.write_cstring(&c.map.map_name);
    w.write_dword(c.map.w3i_version);
    w.write_dword(c.map.declared_player_slots);
    w.write_byte(u8::from(c.map.session_paused));
    // clock 面（dword 域经 dword 原语、float 域经 float 原语）。
    let k = &c.clock;
    w.write_dword(k.state_0278 as u32);
    w.write_dword(k.sub_state_0614 as u32);
    w.write_dword(k.paused_22bc as u32);
    w.write_dword(k.first_frame_2248 as u32);
    w.write_dword(k.prev_ts_224c as u32);
    w.write_dword(k.budget_2250 as u32);
    w.write_float(k.speed_22b0);
    w.write_dword(k.speed_num_22b4 as u32);
    w.write_dword(k.speed_den_22b8 as u32);
    w.write_dword(k.adaptive_2258 as u32);
    w.write_dword(k.adapt_a_225c as u32);
    w.write_dword(k.cmd_buffer_0284 as u32);
    w.write_dword(k.rate_idx_22a8 as u32);
    w.write_float(k.rate_scale_22ac);
    w.write_dword(k.game_ms_1c70 as u32);
    w.write_dword(k.sub_counter_22c0);
    w.write_dword(k.dispatch_mode_1c6c as u32);
    w.write_dword(k.busy_a_02ec);
    w.write_dword(k.busy_b_02f4 as u32);
    for &b in &k.busy_counters {
        w.write_dword(b as u32);
    }
    // slots 面（头=槽计数+本机槽别名域单一源）。
    w.write_dword(c.slots.len() as u32);
    w.write_dword(c.local_slot_0610 as u32);
    for s in &c.slots {
        w.write_dword(s.state_0278 as u32);
        w.write_dword(s.prev_state_027c as u32);
        w.write_dword(s.cmd_buffer_0284 as u32);
        w.write_dword(s.joined_0288 as u32);
        w.write_dword(s.flag_028c as u32);
        w.write_byte(s.net_slot_02dc);
        w.write_byte(s.pauser_02dd);
        w.write_dword(s.save_budget_02e0 as u32);
        w.write_dword(s.resume_after_save_02e4 as u32);
        w.write_dword(s.descriptor_013c.len() as u32);
        for &d in &s.descriptor_013c {
            w.write_dword(d);
        }
    }
    // entities 面（审计摘要）。
    w.write_byte(u8::from(c.entities.doo_present));
    w.write_dword(c.entities.placed);
    w.write_dword(c.entities.rejected);
    w.write_dword(c.entities.anomalies);
    // timers 面（族计数门=4——E-0231 事实J）。
    w.write_dword(c.timers.families.len() as u32);
    for f in &c.timers.families {
        w.write_float(f.now_040);
        w.write_dword(f.tick_count_044);
        // 差分供给暂态（产品自建观测面——byte 存在旗+float）。
        w.write_byte(u8::from(f.last_refresh_048.is_some()));
        if let Some(v) = f.last_refresh_048 {
            w.write_float(v);
        }
        w.write_dword(f.nodes.len() as u32);
        for n in &f.nodes {
            w.write_float(n.due_04);
            w.write_dword(n.flags_010);
            w.write_word(n.enabled_012);
            w.write_dword(n.seq_014);
            w.write_dword(n.callback_kind);
            w.write_float(n.period);
            // 分层钟链态（byte 旗+word×2+float——TIMER-EV2 ⑥产品链状态）。
            w.write_byte(u8::from(n.tier.is_some()));
            if let Some(t) = n.tier {
                w.write_word(t.base_014);
                w.write_word(t.remaining_016);
                w.write_float(t.mod_018);
                w.write_byte(u8::from(t.armed_bit4));
            }
        }
    }
    w.write_dword(c.timers.free_list_count);
    w.write_dword(c.timers.fires);
    // triggers 面（六字段序=TRIGGER_SAVE_FIELDS）。
    w.write_dword(c.triggers.len() as u32);
    for t in &c.triggers {
        w.write_dword(t.handle as u32);
        for &f in &t.fields {
            w.write_dword(f);
        }
    }
    w.into_bytes()
}

/// 内容解码（严格 EOF；族计数门；wire→面）。
pub fn decode_savegame(data: &[u8]) -> Result<SavegameContent, ContentError> {
    let mut r = WireReader::new(data);
    // map 面。
    let map_name = r.read_cstring()?;
    let w3i_version = r.read_dword()?;
    let declared_player_slots = r.read_dword()?;
    let session_paused = r.read_byte()? != 0;
    // clock 面。
    let dword = |r: &mut WireReader| -> Result<i32, ContentError> { Ok(r.read_dword()? as i32) };
    let state_0278 = dword(&mut r)?;
    let sub_state_0614 = dword(&mut r)?;
    let paused_22bc = dword(&mut r)?;
    let first_frame_2248 = dword(&mut r)?;
    let prev_ts_224c = dword(&mut r)?;
    let budget_2250 = dword(&mut r)?;
    let speed_22b0 = r.read_float()?;
    let speed_num_22b4 = dword(&mut r)?;
    let speed_den_22b8 = dword(&mut r)?;
    let adaptive_2258 = dword(&mut r)?;
    let adapt_a_225c = dword(&mut r)?;
    let cmd_buffer_0284 = dword(&mut r)?;
    let rate_idx_22a8 = dword(&mut r)?;
    let rate_scale_22ac = r.read_float()?;
    let game_ms_1c70 = dword(&mut r)?;
    let sub_counter_22c0 = r.read_dword()?;
    let dispatch_mode_1c6c = dword(&mut r)?;
    let busy_a_02ec = r.read_dword()?;
    let busy_b_02f4 = dword(&mut r)?;
    let mut busy_counters = [0i32; 5];
    for b in &mut busy_counters {
        *b = dword(&mut r)?;
    }
    // slots 面。
    let slot_count = r.read_dword()? as usize;
    let local_slot_0610 = dword(&mut r)?;
    let mut slots = Vec::with_capacity(slot_count);
    for _ in 0..slot_count {
        let state_0278 = dword(&mut r)?;
        let prev_state_027c = dword(&mut r)?;
        let cmd_buffer_0284 = dword(&mut r)?;
        let joined_0288 = dword(&mut r)?;
        let flag_028c = dword(&mut r)?;
        let net_slot_02dc = r.read_byte()?;
        let pauser_02dd = r.read_byte()?;
        let save_budget_02e0 = dword(&mut r)?;
        let resume_after_save_02e4 = dword(&mut r)?;
        let desc_len = r.read_dword()? as usize;
        let mut descriptor_013c = Vec::with_capacity(desc_len);
        for _ in 0..desc_len {
            descriptor_013c.push(r.read_dword()?);
        }
        slots.push(SlotRecordFace {
            state_0278,
            prev_state_027c,
            cmd_buffer_0284,
            joined_0288,
            flag_028c,
            net_slot_02dc,
            pauser_02dd,
            save_budget_02e0,
            resume_after_save_02e4,
            descriptor_013c,
        });
    }
    // entities 面。
    let doo_present = r.read_byte()? != 0;
    let placed = r.read_dword()?;
    let rejected = r.read_dword()?;
    let anomalies = r.read_dword()?;
    // timers 面。
    let family_count = r.read_dword()?;
    if family_count != 4 {
        return Err(ContentError::FamilyCount { got: family_count });
    }
    let mut families = Vec::with_capacity(4);
    for _ in 0..4 {
        let now_040 = r.read_float()?;
        let tick_count_044 = r.read_dword()?;
        // 差分供给暂态（byte 存在旗+float）。
        let last_refresh_048 = if r.read_byte()? != 0 {
            Some(r.read_float()?)
        } else {
            None
        };
        let node_count = r.read_dword()? as usize;
        let mut nodes = Vec::with_capacity(node_count);
        for _ in 0..node_count {
            let due_04 = r.read_float()?;
            let flags_010 = r.read_dword()?;
            let enabled_012 = r.read_word()?;
            let seq_014 = r.read_dword()?;
            let callback_kind = r.read_dword()?;
            if callback_kind > 2 {
                return Err(ContentError::TimerCallbackKind { got: callback_kind });
            }
            let period = r.read_float()?;
            // 分层钟链态（byte 旗+word×2+float）。
            let tier = if r.read_byte()? != 0 {
                Some(TimerTierFace {
                    base_014: r.read_word()?,
                    remaining_016: r.read_word()?,
                    mod_018: r.read_float()?,
                    armed_bit4: r.read_byte()? != 0,
                })
            } else {
                None
            };
            nodes.push(TimerNodeFace {
                due_04,
                flags_010,
                enabled_012,
                seq_014,
                callback_kind,
                period,
                tier,
            });
        }
        families.push(TimerFamilyFace {
            now_040,
            tick_count_044,
            nodes,
            last_refresh_048,
        });
    }
    let free_list_count = r.read_dword()?;
    let fires = r.read_dword()?;
    // triggers 面。
    let trigger_count = r.read_dword()? as usize;
    let mut triggers = Vec::with_capacity(trigger_count);
    for _ in 0..trigger_count {
        let handle = r.read_dword()? as i32;
        let mut fields = [0u32; 6];
        for f in &mut fields {
            *f = r.read_dword()?;
        }
        triggers.push(TriggerSaveFace { handle, fields });
    }
    r.finish()?;
    Ok(SavegameContent {
        map: MapSessionFace {
            map_name,
            w3i_version,
            declared_player_slots,
            session_paused,
        },
        clock: ClockFace {
            state_0278,
            sub_state_0614,
            paused_22bc,
            first_frame_2248,
            prev_ts_224c,
            budget_2250,
            speed_22b0,
            speed_num_22b4,
            speed_den_22b8,
            adaptive_2258,
            adapt_a_225c,
            cmd_buffer_0284,
            rate_idx_22a8,
            rate_scale_22ac,
            game_ms_1c70,
            sub_counter_22c0,
            dispatch_mode_1c6c,
            busy_a_02ec,
            busy_b_02f4,
            busy_counters,
        },
        slots,
        local_slot_0610,
        entities: EntityAuditFace {
            doo_present,
            placed,
            rejected,
            anomalies,
        },
        timers: TimerDomainFace {
            families,
            free_list_count,
            fires,
        },
        triggers,
    })
}

// ---------------------------------------------------------------------------
// 压缩泵替身：RFC1950 stored 流（E-0081 边界——codec 本体转写归后续刀）
// ---------------------------------------------------------------------------

/// RFC1950 adler32（模 65521 两和；与 `mpq::inflate` 私有实现经回环互证——
/// 读侧真解码器=oracle）。
pub fn adler32(data: &[u8]) -> u32 {
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &x in data {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

/// zlib level 0（stored）流编码：2B 头（CM=8/CINFO=7、FLEVEL=0、FCHECK 合法）
/// + RFC1951 BTYPE=00 分片块（≤65535B/块，final 位置尾）+ adler32 BE 尾。
///
/// **压缩泵替身**：deflate codec 本体未实现（E-0081 公开源码域）；stored 块
/// =zlib 1.1.4 合法输出位形（level 0），原版读会话（inflateInit2_ wbits≤15）
/// 可展开——回环经真解码器验证。
pub fn zlib_store_stream(data: &[u8], block_size: usize) -> Vec<u8> {
    let block_size = block_size.clamp(1, 65535);
    let mut z = Vec::with_capacity(data.len() + data.len() / block_size * 5 + 11);
    z.extend_from_slice(&[0x78, 0x01]); // 0x7801 % 31 == 0（FCHECK 合法）
    let mut chunks = data.chunks(block_size).peekable();
    if data.is_empty() {
        // 空载荷=单个 final 空 stored 块（LEN=0）。
        z.extend_from_slice(&[0x01, 0x00, 0x00, 0xff, 0xff]);
    }
    while let Some(chunk) = chunks.next() {
        let final_bit = if chunks.peek().is_some() { 0u8 } else { 1u8 };
        let len = chunk.len() as u16;
        z.push(final_bit); // BFINAL/BTYPE=00
        z.extend_from_slice(&len.to_le_bytes());
        z.extend_from_slice(&(!len).to_le_bytes());
        z.extend_from_slice(chunk);
    }
    z.extend_from_slice(&adler32(data).to_be_bytes());
    z
}
