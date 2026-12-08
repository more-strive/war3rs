//! P2 存档恢复刀面 消费验收（2026-11-16）：save 内容层（写读原语+五面 wire
//! 模型+模型帧）× 容器层既有件（WriteSession 块流/read_save_archive zlib 展开）
//! × world_state 捕获/恢复 × **写入→读取→状态比较→继续推进**（Booty Bay
//! 真档 A/B 双链锁步）。
//!
//! 证据（在库，零新取证）：E-0067/76/80/81/82/92/119（容器层整链——既有产品
//! 件）；E-0210（写读原语对十枚 VA+Save/SaveDone 发送体）；E-0211 增补C/M⑤
//! （触发器存档六字段=槽 18 FUN_6f27bc30 体级）；E-0231 事实D/F/J/K（时钟域/
//! 会话记录九域/Timer 节点·族布局/Timer native 执行链）+tick_exec 班执行域；
//! E-0213 面③（玩家表 stride 0x304 域）；E-0160 事实④（存档路径族）。
//!
//! 语料门：war3.mpq（Booty Bay 真档链）缺失即 panic（基准必在）。
//! 未证面沿留（不猜不冒充）：见 `war3::save::SAVEGAME_PENDING`。

#![allow(dead_code)]

#[path = "../src/script_runtime/compiler.rs"]
mod compiler;

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use compiler::{compile_unit, CompileOptions, SourceFile};
use war3::game_session::{self, LoadPolicy, StartOutcome};
use war3::netsession::DESCRIPTOR_DWORDS;
use war3::save::{
    self, read_save_archive, ChunkHeader, ContentError, SaveReadError, SavegameError,
    SessionSeqCounter, WriteSessionError, CHUNK_MAX_PAYLOAD, PROFILE_SLOT_SEARCH_LIMIT,
    TRIGGER_FIELD_NOTES, TRIGGER_SAVE_FIELDS,
};
use war3::script_runtime::boot::RunOutcome;
use war3::script_runtime::trigger_host::TrigObj;
use war3::tick_runtime::WorldTickHost;
use war3::world_entry::WorldEntryChain;
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

// ===========================================================================
// 纯 wire 面：原语/六字段序/合成回环/失败面/路径族
// ===========================================================================

#[test]
fn wire_primitives_roundtrip_and_truncation() {
    let mut w = save::WireWriter::new();
    w.write_byte(0xAB);
    w.write_word(0x1234);
    w.write_dword(0xDEAD_BEEF);
    w.write_float(1.5f32);
    w.write_float(f32::from_bits(0x459C_4000)); // 5000.0（camstate FOV 位形）
    w.write_cstring(b"Booty Bay");
    let bytes = w.into_bytes();
    // LE/IEEE 逐字节。
    assert_eq!(
        &bytes[..8],
        &[0xAB, 0x34, 0x12, 0xEF, 0xBE, 0xAD, 0xDE, 0x00]
    );
    let mut r = save::WireReader::new(&bytes);
    assert_eq!(r.read_byte().unwrap(), 0xAB);
    assert_eq!(r.read_word().unwrap(), 0x1234);
    assert_eq!(r.read_dword().unwrap(), 0xDEAD_BEEF);
    assert_eq!(r.read_float().unwrap(), 1.5);
    assert_eq!(r.read_float().unwrap(), 5000.0);
    assert_eq!(r.read_cstring().unwrap(), b"Booty Bay".to_vec());
    r.finish().unwrap();
    // 截断面（stream_ensure 语义结构化）。
    for cut in 1..bytes.len() {
        let mut rr = save::WireReader::new(&bytes[..cut]);
        let outcome = (|| -> Result<(), ContentError> {
            let _ = rr.read_byte()?;
            let _ = rr.read_word()?;
            let _ = rr.read_dword()?;
            let _ = rr.read_float()?;
            let _ = rr.read_float()?;
            let _ = rr.read_cstring()?;
            rr.finish()
        })();
        assert!(
            matches!(
                outcome,
                Err(ContentError::Truncated { .. }) | Err(ContentError::UnterminatedString { .. })
            ),
            "切 {cut} 应结构化截断，得 {outcome:?}"
        );
    }
    // 残余字节=严格 EOF。
    let mut rt = save::WireReader::new(&[0x01, 0x02]);
    assert_eq!(rt.read_byte().unwrap(), 0x01);
    assert_eq!(
        rt.finish(),
        Err(ContentError::Trailing { count: 1 }),
        "残余一字节应拒绝"
    );
}

#[test]
fn trigger_face_is_six_dwords_in_slot18_order() {
    // E-0211 增补C 槽 18=FUN_6f27bc30：FUN_6f04e1d0 写 dword×6
    // {+0x20/+0x58/+0x5c/+0x60/+0x74/+0x78}——体级字段序。
    assert_eq!(TRIGGER_SAVE_FIELDS, [0x20, 0x58, 0x5c, 0x60, 0x74, 0x78]);
    assert_eq!(TRIGGER_FIELD_NOTES.len(), 6);
    assert!(TRIGGER_FIELD_NOTES[5].contains("raw"), "+0x78 语义未证注记");
    let content = save::SavegameContent {
        triggers: vec![save::TriggerSaveFace {
            handle: 0x1001,
            fields: [1, 2, 3, 4, 5, 6],
        }],
        ..Default::default()
    };
    let wire = save::encode_savegame(&content);
    // 尾段布局：count dword + (handle + 6 dwords)×N。
    let n = wire.len();
    let mut expect_tail = Vec::new();
    expect_tail.extend_from_slice(&1u32.to_le_bytes());
    expect_tail.extend_from_slice(&0x1001u32.to_le_bytes());
    for v in 1u32..=6 {
        expect_tail.extend_from_slice(&v.to_le_bytes());
    }
    assert_eq!(wire[n - 32..], expect_tail[..]);
    let back = save::decode_savegame(&wire).unwrap();
    assert_eq!(back.triggers, content.triggers);
}

fn synthetic_content(slot_count: usize) -> save::SavegameContent {
    let slots = (0..slot_count as i32)
        .map(|i| save::SlotRecordFace {
            state_0278: if i == 0 { 4 } else { 0 },
            prev_state_027c: 0,
            cmd_buffer_0284: 25,
            joined_0288: 1,
            flag_028c: 1,
            net_slot_02dc: i as u8,
            pauser_02dd: 0xff,
            save_budget_02e0: 0,
            resume_after_save_02e4: 0,
            descriptor_013c: vec![i as u32; DESCRIPTOR_DWORDS],
        })
        .collect();
    save::SavegameContent {
        map: save::MapSessionFace {
            map_name: b"(2)BootyBay.w3m".to_vec(),
            w3i_version: 25,
            declared_player_slots: 2,
            session_paused: false,
        },
        clock: save::ClockFace {
            state_0278: 4,
            game_ms_1c70: 12345,
            speed_num_22b4: 60,
            speed_den_22b8: 60,
            sub_counter_22c0: 250,
            busy_counters: [1, 2, 3, 4, 5],
            ..Default::default()
        },
        slots,
        local_slot_0610: 0,
        entities: save::EntityAuditFace {
            doo_present: true,
            placed: 7,
            rejected: 1,
            anomalies: 0,
        },
        timers: save::TimerDomainFace {
            families: vec![
                save::TimerFamilyFace {
                    now_040: 0.2,
                    tick_count_044: 40,
                    last_refresh_048: Some(0.25),
                    nodes: vec![
                        save::TimerNodeFace {
                            due_04: 0.25,
                            flags_010: 0x1,
                            enabled_012: 1,
                            seq_014: 9,
                            callback_kind: 0,
                            period: 0.05,
                            tier: None,
                        },
                        save::TimerNodeFace {
                            due_04: 0.4,
                            flags_010: 0x2_0000,
                            enabled_012: 1,
                            seq_014: 11,
                            callback_kind: 2,
                            period: 0.0,
                            tier: None,
                        },
                    ],
                },
                Default::default(),
                Default::default(),
                Default::default(),
            ],
            free_list_count: 3,
            fires: 12,
        },
        triggers: vec![
            save::TriggerSaveFace {
                handle: 0x5000_0001,
                fields: [0, 3, 3, 0, 1, 0],
            },
            save::TriggerSaveFace {
                handle: 0x5000_0002,
                fields: [1, 0, 0, 2, 0, 0],
            },
        ],
    }
}

#[test]
fn savegame_container_roundtrip_synthetic_multiblock() {
    let content = synthetic_content(400); // 描述符 0x2e dword/槽 → wire ≫0xFFFF。
    let wire = save::encode_savegame(&content);
    assert!(
        wire.len() > CHUNK_MAX_PAYLOAD,
        "合成体应跨 0xFFFF（分块面）"
    );
    let ws = save::write_savegame(&content);
    let file = ws.archive_bytes().to_vec();
    // 结构检：块序 1..=n 单调、kind=载荷长、游标=档长。
    assert!(ws.block_count >= 2, "应多块（kind=载荷长低 16 位口径）");
    let archive = read_save_archive(&file, 0).unwrap_err(); // expected_len=0 → 长度等式拒
    assert!(matches!(archive, SaveReadError::Inflate(_)));
    let (archive, back) = save::read_savegame(&file, wire.len()).expect("回环");
    assert_eq!(archive.blocks.len() as u32, ws.block_count);
    for (i, hdr) in archive.blocks.iter().enumerate() {
        assert_eq!(hdr.seq, (i as u16) + 1, "块序=会话 +0x54 单调计数（1 起）");
    }
    assert!(archive
        .blocks
        .iter()
        .all(|h| h.kind as usize <= CHUNK_MAX_PAYLOAD));
    assert_eq!(archive.payload_total + archive.blocks.len() * 8, file.len());
    // 槽 12 会话终态：满额解压判据（E-0076 槽 12 成功判据）。
    assert!(archive.session.step_success(0), "total_out==avail_out");
    assert_eq!(archive.inflated.len(), wire.len());
    // 内容逐面全等（五面）。
    assert_eq!(back, content);
    // 写侧模型账：游标终值=档长、ops=2×块数（头/载荷两条/块）。
    assert_eq!(ws.cursor.lo as u64, file.len() as u64);
    assert_eq!(ws.ops.len(), archive.blocks.len() * 2);
    // 序号回绕口径消费（SessionSeqCounter 闩锁——E-0092 事实①）。
    let mut seq = SessionSeqCounter::new();
    let mut last = 0u16;
    for _ in 0..=u16::MAX {
        last = seq.next();
    }
    assert_eq!(last, 0);
    assert!(seq.wrap_flag(), "回绕闩锁（+0x58）");
}

#[test]
fn savegame_failure_surfaces() {
    let content = synthetic_content(2);
    let wire = save::encode_savegame(&content);
    let ws = save::write_savegame(&content);
    let file = ws.archive_bytes().to_vec();
    // (a) adler32 污染 → 容器层 Inflate。
    let mut bad = file.clone();
    let last = bad.len() - 1;
    bad[last] ^= 0x01;
    match save::read_savegame(&bad, wire.len()) {
        Err(SavegameError::Container(SaveReadError::Inflate(msg))) => {
            assert!(msg.contains("adler32"), "{msg}");
        }
        other => panic!("adler 污染应 Inflate 错，得 {other:?}"),
    }
    // (b) 块序号跳变 → SeqGap（多块档手工重编第二块序号；首块载荷=分块上限
    // 0xFFFF——kind=载荷长低 16 位口径）。
    let big = synthetic_content(400);
    let big_wire = save::encode_savegame(&big);
    let big_ws = save::write_savegame(&big);
    let big_file = big_ws.archive_bytes().to_vec();
    assert!(big_ws.block_count >= 2);
    let second_hdr = 8 + CHUNK_MAX_PAYLOAD;
    let hdr2 = ChunkHeader::decode(&big_file[second_hdr..second_hdr + 8].try_into().unwrap());
    assert_eq!(hdr2.seq, 2);
    let mut gap = big_file.clone();
    gap[second_hdr + 2] = 9;
    match read_save_archive(&gap, big_wire.len()) {
        Err(SaveReadError::SeqGap { expected, got }) => {
            // 第二块前序=首块 seq 1 → 期望 2。
            assert_eq!((expected, got), (2, 9));
        }
        other => panic!("序号跳变应 SeqGap，得 {other:?}"),
    }
    // (c) 内容截断 → ContentError::Truncated（中段/尾字节各一）。
    for cut in [wire.len() / 2, wire.len() - 1] {
        assert!(matches!(
            save::decode_savegame(&wire[..cut]),
            Err(ContentError::Truncated { .. })
        ));
    }
    // (d) 残余 → Trailing。
    let mut extra = wire.clone();
    extra.push(0);
    assert_eq!(
        save::decode_savegame(&extra),
        Err(ContentError::Trailing { count: 1 })
    );
    // (e) expected_len 错值 → 长度等式（槽 12 param_2 语义）。
    match save::read_savegame(&file, wire.len() + 1) {
        Err(SavegameError::Container(SaveReadError::Inflate(msg))) => {
            assert!(msg.contains("解压长度"), "{msg}");
        }
        other => panic!("期望长错值应长度等式拒，得 {other:?}"),
    }
    // (f) 写会话门关 → SessionClosed（失败路径后不再写，E-0092 事实⑤）。
    let mut closed = save::write_savegame(&content);
    closed.fail_block();
    assert_eq!(
        closed.write_chunk(b"x", [0, 0]),
        Err(WriteSessionError::SessionClosed)
    );
    // (g) Timer 回调形状 wire 值域外 → decode 拒+face 值域注记。
    let mut mutant = content.clone();
    mutant.timers.families[0].nodes[0].callback_kind = 3;
    let mwire = save::encode_savegame(&mutant);
    assert_eq!(
        save::decode_savegame(&mwire),
        Err(ContentError::TimerCallbackKind { got: 3 })
    );
    // (h) 族计数 ≠4 → FamilyCount。
    let mut f3 = content.clone();
    f3.timers.families.truncate(3);
    let f3wire = save::encode_savegame(&f3);
    assert!(matches!(
        save::decode_savegame(&f3wire),
        Err(ContentError::FamilyCount { got: 3 })
    ));
}

#[test]
fn zlib_store_stream_shape_and_oracle() {
    // 空载荷：单 final 空 stored 块（2B 头 + 5B 空块 + 4B adler）。
    let empty = save::zlib_store_stream(&[], 4096);
    assert_eq!(&empty[..7], &[0x78, 0x01, 0x01, 0x00, 0x00, 0xff, 0xff]);
    assert_eq!(empty.len(), 11);
    // adler32 常量锚（RFC1950 例值）。
    assert_eq!(save::adler32(b"abc"), 0x024d0127);
    assert_eq!(save::adler32(&[]), 1);
    // 分块形状：LEN/NLEN 互补、final 位、真解码器 oracle。
    let data: Vec<u8> = (0..1000u32).map(|i| (i % 251) as u8).collect();
    let z = save::zlib_store_stream(&data, 300);
    assert_eq!(&z[..2], &[0x78, 0x01]);
    let mut pos = 2;
    let mut out = Vec::new();
    let mut final_seen = false;
    while pos < z.len() - 4 && !final_seen {
        let bfinal = z[pos] & 1 != 0;
        let len = u16::from_le_bytes([z[pos + 1], z[pos + 2]]);
        let nlen = u16::from_le_bytes([z[pos + 3], z[pos + 4]]);
        assert_eq!(!len, nlen, "LEN/NLEN 互补");
        out.extend_from_slice(&z[pos + 5..pos + 5 + len as usize]);
        pos += 5 + len as usize;
        final_seen = bfinal;
    }
    assert!(final_seen, "末块 final 位");
    assert_eq!(pos, z.len() - 4);
    assert_eq!(out, data);
    // 真解码器（mpq::inflate 产品线）oracle：同流可展开。
    let decoded = war3::mpq::inflate::zlib_decompress(&z, data.len()).unwrap();
    assert_eq!(decoded, data);
}

#[test]
fn path_family_e0160() {
    // E-0160 事实④："%sSave\Profile%d" 空位搜索（<100000）+"Profile%d"+
    // "%s\Campaigns.w3p"@0x6f9701a8 唯一引用=FUN_6f20db00。
    assert_eq!(save::FN_PROFILE_PATH_WRITER, 0x6f20_db00);
    assert_eq!(save::CAMPAIGNS_W3P_FMT_VA, 0x6f97_01a8);
    assert_eq!(PROFILE_SLOT_SEARCH_LIMIT, 100_000);
    assert_eq!(save::profile_dir("C:\\W3\\", 3), "C:\\W3\\Save\\Profile3");
    assert_eq!(save::profile_dir("C:\\W3", 0), "C:\\W3Save\\Profile0");
    assert_eq!(save::profile_file_stem(7), "Profile7");
    assert_eq!(
        save::campaigns_w3p("C:\\W3\\Save\\Profile0"),
        "C:\\W3\\Save\\Profile0\\Campaigns.w3p"
    );
    assert_eq!(save::first_free_profile(|n| n < 6), Some(6));
    assert_eq!(
        save::first_free_profile(|_| true),
        None,
        "全占=空位搜索落空"
    );
    // Pending 注记在档（.w3z 档名未证——语料缺）。
    assert!(save::SAVEGAME_PENDING.iter().any(|p| p.contains(".w3z")));
}

// ===========================================================================
// Booty Bay 真档 e2e：写入→读取→状态比较→继续推进（A/B 双链锁步）
// ===========================================================================

/// war3.mpq 档内 (2)BootyBay.w3m 提取到临时盘（world_entry_script 同法）。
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
    let tmp = std::env::temp_dir().join(format!("save_restore_booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

fn loaded_session(tag: &str) -> game_session::GameSession {
    let tmp = booty_path(tag);
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    }
}

/// 合并 host：worldstart 全门放行 + 执行车道读数（gate=开/暂停位=否/now=ts
/// 算术秒）+ 高信用（锁步确定性——两侧不枯竭）。
struct ExecHost {
    credit: u32,
    now_sec: f32,
    game_ticks: usize,
    hud_refreshes: usize,
}

impl WorldStartHost for ExecHost {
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
        0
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

impl WorldTickHost for ExecHost {
    fn command_chain_step(&mut self) -> Option<i32> {
        if self.credit == 0 {
            return None;
        }
        self.credit -= 1;
        Some(25)
    }
    fn timer_gate_38(&mut self) -> bool {
        true
    }
    fn timer_pause_bit_04c(&mut self) -> bool {
        false
    }
    fn timer_refresh_048(&mut self) -> f32 {
        self.now_sec
    }
    fn can_pause(&mut self, _who: u8) -> bool {
        true
    }
    fn command_pump(&mut self, _event: war3::worldclock::ClockEvent) {
        self.game_ticks += 1;
    }
    fn hud_refresh(&mut self, _cause: war3::tick_runtime::HudRefreshCause) {
        self.hud_refreshes += 1;
    }
}

const E2E_SRC: &str = "\
type timer extends handle
type trigger extends handle
globals
    integer hits = 0
endglobals
function A1 takes nothing returns nothing
    set hits = hits + 1
endfunction
function arm takes nothing returns nothing
    local trigger t = CreateTrigger()
    local timer tm = CreateTimer()
    call TriggerAddAction(t, function A1)
    call TriggerRegisterTimerEvent(t, 0.05, true)
    call TimerStart(tm, 0.07, false, function A1)
endfunction
function read_hits takes nothing returns integer
    return hits
endfunction
";

fn compile_e2e() -> compiler::CompileOutput {
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let out = compile_unit(
        &[SourceFile {
            name: "save_restore.j",
            text: E2E_SRC,
        }],
        &opts,
    )
    .unwrap();
    assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);
    out
}

/// e2e 装配：编译→车道安装→〈init〉→arm（触发器+双 Timer 注册）→
/// begin_world→F3（车道读数与 world_entry_script 同形）。
fn boot_chain(tag: &str, out: &compiler::CompileOutput) -> (WorldEntryChain, ExecHost) {
    let mut chain = WorldEntryChain::new(loaded_session(tag), NonZeroUsize::new(2).unwrap(), 1);
    chain
        .install_script_lane(out.words.clone(), out.symbol_names.clone())
        .expect("装载遍");
    assert!(chain.script_lane_installed());
    assert!(matches!(
        chain.script_run_named("<init>", false),
        Some(RunOutcome::Ran { .. })
    ));
    assert!(matches!(
        chain.script_run_named("arm", false),
        Some(RunOutcome::Ran { .. })
    ));
    let trig = chain
        .script_exec_mut()
        .expect("车道")
        .core
        .registry
        .registrations()
        .first()
        .expect("arm 应注册触发器")
        .trigger;
    let mut host = ExecHost {
        credit: 1_000_000,
        now_sec: 0.0,
        game_ticks: 0,
        hud_refreshes: 0,
    };
    chain.register_tick_handlers();
    chain
        .begin_world(&mut host, true, 0, 0)
        .expect("world start");
    // F3 三站显式注入。
    let desc = [0u32; DESCRIPTOR_DWORDS];
    assert!(chain.net_join(&mut host, 0, 1, true, &desc, 1, 7).is_ok());
    assert!(chain.net_event_state3(&mut host, 0, 1).is_ok());
    assert!(chain.net_event_playing(&mut host, 0, 1).is_ok());
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    (chain, host)
}

fn frames(chain: &mut WorldEntryChain, host: &mut ExecHost, ts_ms_list: &[i32]) {
    for &ts in ts_ms_list {
        host.now_sec = ts as f32 / 1000.0;
        chain.frame(host, ts).expect("frame 驱动");
    }
}

fn timer_domain_of(chain: &mut WorldEntryChain) -> war3::tick_consumers::TimerDomain {
    let mut d = chain
        .script_exec_mut()
        .expect("车道")
        .core
        .timer_domain
        .clone();
    // TIMER-W2（2026-12-07）：`last_refresh_048`=值源刷新跟踪＝产品暂态
    // （wire 面不承载、恢复侧恒 None）——比较面对该字段归一，不计入
    // 「整域恢复」断言。
    d.last_refresh_048 = [None; 4];
    d
}

#[test]
fn booty_write_read_compare_continue() {
    let out = compile_e2e();
    // ── A 链：驱动至有战斗痕迹的状态（Timer fire+触发器计数非零）。 ──
    let (mut chain_a, mut host_a) = boot_chain("e2e_a", &out);
    frames(
        &mut chain_a,
        &mut host_a,
        &[0, 25, 50, 75, 100, 125, 150, 175, 200],
    );
    let saved_game_ms = chain_a.world().clock.game_ms_1c70;
    assert!(saved_game_ms > 0, "驱动后游戏毫秒应前进（GameTick 消费面）");
    let trig_handle = chain_a
        .script_exec_mut()
        .unwrap()
        .core
        .registry
        .registrations()
        .first()
        .unwrap()
        .trigger;
    let counters_before = match chain_a
        .script_exec_mut()
        .unwrap()
        .core
        .host
        .object(trig_handle)
    {
        Some(TrigObj::Trigger {
            eval_count_058,
            exec_count_05c,
            last_result_074,
            ..
        }) => (*eval_count_058, *exec_count_05c, *last_result_074),
        other => panic!("触发器应在档，得 {other:?}"),
    };
    assert!(counters_before.0 > 0, "周期触发器应已求值（计数非零）");

    // ── 捕获 → 写档。 ──
    let content_a = war3::world_state::capture_savegame(&mut chain_a);
    assert_eq!(
        content_a.map.w3i_version,
        chain_a.session().metadata().w3i_version,
        "w3i 版本随装载元数据（语料值非钉值）"
    );
    assert_eq!(content_a.slots.len(), 2);
    assert_eq!(content_a.triggers.len(), 1, "注册表枚举面");
    assert!(
        !content_a.timers.families[0].nodes.is_empty(),
        "周期触发器 Timer 应在堆（重臂后驻留）"
    );
    assert!(content_a.clock.game_ms_1c70 == saved_game_ms);
    let wire_len = save::encode_savegame(&content_a).len();
    let ws = save::write_savegame(&content_a);
    let file = ws.archive_bytes().to_vec();
    // 容器结构（首块头/块数/会话终态）。
    let first = ChunkHeader::decode(&file[..8].try_into().unwrap());
    assert_eq!(first.seq, 1);
    let (archive, content_rt) = save::read_savegame(&file, wire_len).expect("写读回环");
    assert!(archive.session.step_success(0));
    assert_eq!(content_rt, content_a, "读取内容=捕获内容（五面全等）");

    // ── B 链：同源装载引导 → 恢复。 ──
    let (mut chain_b, mut host_b) = boot_chain("e2e_b", &out);
    // B 恢复前计数为零（未驱动）。
    match chain_b
        .script_exec_mut()
        .unwrap()
        .core
        .host
        .object(trig_handle)
    {
        Some(TrigObj::Trigger { eval_count_058, .. }) => assert_eq!(*eval_count_058, 0),
        other => panic!("B 链同句柄触发器应在档（重装载重建），得 {other:?}"),
    }
    let report = war3::world_state::restore_savegame(&mut chain_b, &content_a).expect("恢复");
    assert_eq!(report.triggers_applied, 1);
    assert_eq!(report.triggers_missing, 0);
    assert!(report.entity_face_audit_only);

    // ── 状态比较（恢复点）。 ──
    assert_eq!(chain_b.world().clock.game_ms_1c70, saved_game_ms);
    assert_eq!(
        timer_domain_of(&mut chain_b),
        timer_domain_of(&mut chain_a),
        "Timer 域整域恢复（含 fires 计数）"
    );
    match chain_b
        .script_exec_mut()
        .unwrap()
        .core
        .host
        .object(trig_handle)
    {
        Some(TrigObj::Trigger {
            flag_020,
            eval_count_058,
            exec_count_05c,
            pending_060,
            last_result_074,
            ..
        }) => {
            assert_eq!(*eval_count_058, counters_before.0, "六字段应用：+0x58");
            assert_eq!(*exec_count_05c, counters_before.1, "六字段应用：+0x5c");
            assert_eq!(*last_result_074, counters_before.2, "六字段应用：+0x74");
            assert_eq!(*flag_020, 0);
            assert_eq!(*pending_060, 0);
        }
        other => panic!("六字段读回，得 {other:?}"),
    }
    // HUD/世界快照一致（HUD 面=Render 消费单一源）。
    assert_eq!(chain_a.hud_snapshot(), chain_b.hud_snapshot());
    assert_eq!(chain_a.world_state(), chain_b.world_state());

    // ── 继续推进：A/B 锁步（GameTick 从恢复点继续）。 ──
    let lockstep: Vec<i32> = (225..=500).step_by(25).collect();
    frames(&mut chain_a, &mut host_a, &lockstep);
    frames(&mut chain_b, &mut host_b, &lockstep);
    let ms_a = chain_a.world().clock.game_ms_1c70;
    let ms_b = chain_b.world().clock.game_ms_1c70;
    assert!(ms_b > saved_game_ms, "恢复后继续推进（毫秒前进）");
    assert_eq!(ms_a, ms_b, "A/B 锁步游戏毫秒一致");
    // 锁步比较（TIMER-EV2 ②升级，2026-12-07）：弹出基=进入快照（空转支=
    // cand）使 fire 行为面对恢复侧时钟/暂态敏感——TIMER-W2「fire 阈值=值源
    // 故偏移不受影响」登记面前提被证伪；`last_refresh_048` 差分供给暂态随
    // 存档承载（产品自建观测面非引擎字段——TIMER-EV2 ⑨定谳沿注）＝恢复侧
    // 与连续侧 cand 轨迹全同＝锁步精确（族钟 now_040 chasing 形逐位同）。
    // 行为面＝堆/自由链/fire/观察计数/族钟须全同。
    {
        let fa = timer_domain_of(&mut chain_a);
        let fb = timer_domain_of(&mut chain_b);
        assert_eq!(fa.free_list_count, fb.free_list_count, "锁步自由链同");
        assert_eq!(fa.fires, fb.fires, "锁步 fire 同数");
        for (fam_a, fam_b) in fa.families.iter().zip(fb.families.iter()) {
            assert_eq!(fam_a.heap, fam_b.heap, "锁步后堆同序（到期/fire 同序）");
            assert_eq!(
                fam_a.tick_count_044, fam_b.tick_count_044,
                "锁步后观察计数同"
            );
        }
        let (na, nb) = (fa.families[0].now_040, fb.families[0].now_040);
        assert_eq!(
            na.to_bits(),
            nb.to_bits(),
            "族钟逐位同（暂态承载＝锁步精确；TIMER-W2 有界偏移登记面退役）"
        );
    }
    assert_eq!(chain_a.hud_snapshot(), chain_b.hud_snapshot());
    assert_eq!(chain_a.world_state(), chain_b.world_state());
    // GameTick 泵面照走（宿主计数面）。
    assert!(host_b.game_ticks > 0);
    assert!(host_b.hud_refreshes > 0);
}

// ===========================================================================
// 恢复门失败面（同图/槽宽/描述符宽/车道在场性）
// ===========================================================================

#[test]
fn restore_gates_reject_structured() {
    let out = compile_e2e();
    let (mut chain, mut _host) = boot_chain("gates", &out);
    let good = war3::world_state::capture_savegame(&mut chain);
    // 门 1：地图不匹配。
    let mut wrong_map = good.clone();
    wrong_map.map.map_name = b"(2)OtherMap.w3m".to_vec();
    let err = war3::world_state::restore_savegame(&mut chain, &wrong_map).unwrap_err();
    assert!(matches!(
        err,
        war3::world_state::RestoreError::MapMismatch { .. }
    ));
    assert!(!err.reason().is_empty());
    // 门 1（第二键）：w3i 版本。
    let mut wrong_ver = good.clone();
    wrong_ver.map.w3i_version = good.map.w3i_version.wrapping_add(1);
    assert!(matches!(
        war3::world_state::restore_savegame(&mut chain, &wrong_ver),
        Err(war3::world_state::RestoreError::MapMismatch { .. })
    ));
    // 门 2：槽位宽。
    let mut wrong_slots = good.clone();
    wrong_slots.slots.truncate(1);
    assert!(matches!(
        war3::world_state::restore_savegame(&mut chain, &wrong_slots),
        Err(war3::world_state::RestoreError::SlotCountMismatch { saved: 1, chain: 2 })
    ));
    // 门 3：描述符宽（先验零变更——slot1 域不匹配）。
    let mut wrong_desc = good.clone();
    wrong_desc.slots[1].descriptor_013c.truncate(4);
    assert!(matches!(
        war3::world_state::restore_savegame(&mut chain, &wrong_desc),
        Err(war3::world_state::RestoreError::DescriptorWidth { saved: 4, .. })
    ));
    // 门 4：车道缺位（无车道链+非空 Timer/触发器面）。
    let mut bare = WorldEntryChain::new(
        loaded_session("gates_bare"),
        NonZeroUsize::new(2).unwrap(),
        1,
    );
    assert!(matches!(
        war3::world_state::restore_savegame(&mut bare, &good),
        Err(war3::world_state::RestoreError::ScriptLaneMissing)
    ));
    // 空面+无车道=可恢复（空 Timer/触发器面不要求车道）。
    let mut empty_faces = good.clone();
    empty_faces.timers = Default::default();
    empty_faces.triggers = Default::default();
    let rep = war3::world_state::restore_savegame(&mut bare, &empty_faces).expect("空面可恢复");
    assert_eq!(rep.triggers_applied, 0);
    assert_eq!(
        bare.world().clock.game_ms_1c70,
        empty_faces.clock.game_ms_1c70
    );
    // 拒绝面零变更：置非零锚值后，各门拒绝均不动链上状态。
    const ANCHOR_MS: i32 = 777;
    chain.world_mut().clock.game_ms_1c70 = ANCHOR_MS;
    for bad in [&wrong_map, &wrong_ver, &wrong_slots, &wrong_desc] {
        assert!(war3::world_state::restore_savegame(&mut chain, bad).is_err());
        assert_eq!(
            chain.world().clock.game_ms_1c70,
            ANCHOR_MS,
            "拒绝面零变更（门先验后应用）"
        );
    }
}
