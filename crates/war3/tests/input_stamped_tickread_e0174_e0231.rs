//! 带戳输入面与 GameTick 只读消费面验收（输入与命令域窗口·消费刀
//! 2026-11-16，纯消费零新取证）。
//!
//! 证据锚（全部在库）：E-0174 D7（环记录五字段**无时间戳域**⇒ts=宿主供给
//! 模型面审计字段/焦点失活效果三锚/键盘四消息）、E-0117 ②④（修饰键探针
//! 活读两段体=modifier_vk/modifier_state 单一源）、E-0094 ④（激活链
//! press→release→click）、E-0101 ⑥（鼠标面反证）、E-0210 表1+④（70 码表/
//! 单位操作族 0x10..=0x1e/回合计量+0x284 信用域）、E-0213 面②③（切换钮/
//! 平移三门链）、E-0231 事实D（信用=泵消费字节数，槽 0=env+0x284 别名）。
//!
//! 覆盖（台账验收表 #1..#12）：带戳三元组（时间戳/来源/序号）/修饰键快照/
//! 焦点失活专线（U2 镜像不动）/探针只登记/环键→出站全链/ GameTick 只读
//! （FIFO 取走·幂等·出站快照·单位族只登记·暂停门审计·顺序核对）/
//! Unsupported 维持/信用只读面。

use std::path::{Path, PathBuf};

use war3::game_input::source::{
    ring_key, InputClass, InputOrigin, ModifierSnapshot, NormalizedInput, SourcedInput,
    StampedInput,
};
use war3::game_input::{
    BusLedgerRow, InputCommandBus, InputEvent, KeyKind, PanReadings, StampDisposition,
    ACTIVATE_GATE_OPEN,
};
use war3::game_session::{self, LoadPolicy};
use war3::netcmd::{
    ChainRecord, CommandPump, CommandRecordChain, GateEnv, OutboxReject, PumpMode, SendGateReadings,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

const VK_RETURN: u32 = war3::window::pump::vk::RETURN;

/// war3.mpq 档内 (2)BootyBay.w3m 起会话（与 input_cmdqueue 同法）。
fn booty_session(tag: &str) -> game_session::GameSession {
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp: PathBuf = std::env::temp_dir().join(format!("input_stamped_booty_{tag}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    match game_session::LoadSession::new(tmp, LoadPolicy::default()).run() {
        game_session::StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 起会话失败：{other:?}"),
    }
}

fn pan_event(x: f32, y: f32) -> InputEvent {
    InputEvent::CameraPanTick {
        x,
        y,
        readings: PanReadings {
            pan_enabled: true,
            clamp_limit: 4000.0,
            occupied_user: false,
            quickpos_ring_empty: false,
            obj84_getter_zero: false,
        },
    }
}

fn enter_key(kind: KeyKind) -> SourcedInput {
    SourcedInput::host(InputEvent::Key {
        vk: VK_RETURN,
        kind,
        gate: ACTIVATE_GATE_OPEN,
    })
}

// ── #1 带戳三元组：时间戳/来源/序号单调 + pump_seq 互链 ────────────────

#[test]
fn stamped_journal_seq_ts_origin_monotonic() {
    let mut session = booty_session("stamp_mono");
    let mut bus = InputCommandBus::new();
    let readings = SendGateReadings::OPEN;
    // press（ts=100，CTRL 按下）→ pan（ts=105，REST）→ release（ts=110，REST）
    // → 暂停切换入出站。
    bus.feed_stamped(
        &mut session,
        StampedInput::new(
            100,
            ModifierSnapshot {
                ctrl: true,
                ..ModifierSnapshot::REST
            },
            enter_key(KeyKind::Press),
        ),
        &readings,
    );
    bus.feed_stamped(
        &mut session,
        StampedInput::new(
            105,
            ModifierSnapshot::REST,
            SourcedInput::host(pan_event(5.0, 6.0)),
        ),
        &readings,
    );
    bus.feed_stamped(
        &mut session,
        StampedInput::new(110, ModifierSnapshot::REST, enter_key(KeyKind::Release)),
        &readings,
    );
    let j = bus.stamp_journal();
    assert_eq!(j.len(), 3);
    assert_eq!(
        (j[0].seq, j[1].seq, j[2].seq),
        (1, 2, 3),
        "总线输入序号单调"
    );
    assert_eq!((j[0].ts_ms, j[1].ts_ms, j[2].ts_ms), (100, 105, 110));
    assert_eq!(j[0].pump_seq, 1, "pump_seq 互链（feed 每入恰一记录）");
    assert_eq!(j[2].pump_seq, 3);
    assert!(j.iter().all(|r| r.origin == InputOrigin::Host));
    // 修饰快照逐行在案（press 行 CTRL=真）。
    assert_eq!(j[0].modifiers.ctrl, true);
    assert_eq!(j[0].modifiers.shift, false);
    assert_eq!(j[1].modifiers, ModifierSnapshot::REST);
    // 分类与处置：Key 登记 Noted / pan 入队 / release→toggle 入出站。
    assert_eq!(
        j[0].class,
        InputClass::Key {
            vk: VK_RETURN,
            kind: KeyKind::Press,
            engine_routed: true,
        }
    );
    assert_eq!(j[0].disposition, StampDisposition::Noted);
    assert_eq!(j[1].class, InputClass::CameraPanTick);
    assert_eq!(j[1].disposition, StampDisposition::PanQueued);
    assert_eq!(
        j[2].disposition,
        StampDisposition::CommandOutbound { outbound_seq: 1 }
    );
}

// ── #2 修饰键快照=探针两段体单一源 ────────────────────────────────────

#[test]
fn modifier_snapshot_probe_single_source() {
    // GetKeyState 语义：高位带 0xf000=按下（E-0117 ④ test cx,ax 掩码）；
    // 返回类型 i16——按下位=负值域（0x8000u16 as i16 = -0x8000）。
    let snap = ModifierSnapshot::probe(-0x8000, 0x0001, -0x7fff);
    assert_eq!(snap.ctrl, true, "0x8000&0xf000≠0");
    assert_eq!(snap.shift, false, "0x0001=toggle 位非按下位");
    assert_eq!(snap.alt, true);
    // 单一源交叉：与 window::pump::modifier_state 直读对合。
    assert_eq!(snap.ctrl, war3::window::pump::modifier_state(-0x8000));
    assert_eq!(snap.shift, war3::window::pump::modifier_state(0x0001));
    assert_eq!(ModifierSnapshot::REST, ModifierSnapshot::probe(0, 0, 0));
}

// ── #3/#4 焦点失活专线：分类+U2 键盘镜像不动 ──────────────────────────

#[test]
fn focus_loss_class_and_keyboard_mirror_intact() {
    let mut session = booty_session("focus_u2");
    let mut bus = InputCommandBus::new();
    let readings = SendGateReadings::OPEN;
    // press 登记 → WM_ACTIVATE 环记录归一（FocusChange）→ release 完成激活。
    bus.feed_stamped(
        &mut session,
        StampedInput::new(10, ModifierSnapshot::REST, enter_key(KeyKind::Press)),
        &readings,
    );
    bus.feed_normalized(
        &mut session,
        InputOrigin::Win32Ring,
        NormalizedInput::FocusChange,
        15,
        ModifierSnapshot::REST,
        &ACTIVATE_GATE_OPEN,
        &readings,
    );
    let j = bus.stamp_journal();
    assert_eq!(j[1].class, InputClass::FocusLoss);
    assert_eq!(
        j[1].disposition,
        StampDisposition::FocusEffects {
            keyboard_mirror_cleared: false, // U2：清除写方未证——镜像不动
        }
    );
    // 镜像不动的可验证路径：release 仍完成激活链→暂停命令入出站。
    let rec = bus.feed_stamped(
        &mut session,
        StampedInput::new(20, ModifierSnapshot::REST, enter_key(KeyKind::Release)),
        &readings,
    );
    assert!(
        matches!(
            rec.outcome,
            war3::game_input::Outcome::ToggleSubmitted { .. }
        ),
        "焦点失活后激活链仍完成（U2 模型：不清键盘镜像）"
    );
    assert_eq!(bus.outbox().len(), 1);
}

#[test]
fn focus_app_and_capture_lost_same_class() {
    let mut session = booty_session("focus_app");
    let mut bus = InputCommandBus::new();
    let readings = SendGateReadings::OPEN;
    bus.feed_normalized(
        &mut session,
        InputOrigin::Win32Ring,
        NormalizedInput::FocusApp { idle_gate: 0 },
        5,
        ModifierSnapshot::REST,
        &ACTIVATE_GATE_OPEN,
        &readings,
    );
    bus.feed_normalized(
        &mut session,
        InputOrigin::Win32Ring,
        NormalizedInput::CaptureLost { x: 3, y: 4 },
        6,
        ModifierSnapshot::REST,
        &ACTIVATE_GATE_OPEN,
        &readings,
    );
    let j = bus.stamp_journal();
    assert_eq!(j[0].class, InputClass::FocusLoss);
    assert_eq!(j[1].class, InputClass::FocusLoss);
    assert!(j.iter().all(|r| r.disposition
        == StampDisposition::FocusEffects {
            keyboard_mirror_cleared: false
        }));
}

// ── #5 修饰键探针=只登记不入队 ────────────────────────────────────────

#[test]
fn modifier_probe_class_noted_only() {
    let mut session = booty_session("modprobe");
    let mut bus = InputCommandBus::new();
    bus.feed_normalized(
        &mut session,
        InputOrigin::Host,
        NormalizedInput::ModifierProbe {
            which: 0,
            vk: 0x11,
            down: true,
        },
        7,
        ModifierSnapshot {
            ctrl: true,
            ..ModifierSnapshot::REST
        },
        &ACTIVATE_GATE_OPEN,
        &SendGateReadings::OPEN,
    );
    let j = bus.stamp_journal();
    assert_eq!(
        j[0].class,
        InputClass::ModifierProbe {
            which: 0,
            vk: 0x11,
            down: true,
        }
    );
    assert_eq!(j[0].disposition, StampDisposition::Noted);
    assert_eq!(bus.outbox().len(), 0, "探针读数不入出站");
    assert!(bus.camera().pending().is_empty(), "探针读数不入镜头队列");
}

// ── #6 全链可验证路径：Win32 环记录键→归一→带戳→出站 ─────────────────

#[test]
fn win32_ring_key_to_outbox_full_path() {
    let mut session = booty_session("ring_path");
    let mut bus = InputCommandBus::new();
    let readings = SendGateReadings::OPEN;
    // E-0174 D7 环记录五字段：[hwnd, msg, f2(重复计数), f3, f4]——VK 由宿主
    // 二次供给（ring_key）。
    let rec_down = [0x1234u32, 0x0100, 1, 0, 0];
    let rec_up = [0x1234u32, 0x0101, 0, 0, 0];
    let norm_down = ring_key(VK_RETURN, &rec_down);
    let norm_up = ring_key(VK_RETURN, &rec_up);
    assert!(
        matches!(
            (&norm_down, &norm_up),
            (
                NormalizedInput::Key {
                    kind: KeyKind::Press,
                    ..
                },
                NormalizedInput::Key {
                    kind: KeyKind::Release,
                    ..
                }
            )
        ),
        "0x100 计数 1=Press / 0x101=Release"
    );
    bus.feed_normalized(
        &mut session,
        InputOrigin::Win32Ring,
        norm_down,
        1000,
        ModifierSnapshot::REST,
        &ACTIVATE_GATE_OPEN,
        &readings,
    );
    bus.feed_normalized(
        &mut session,
        InputOrigin::Win32Ring,
        norm_up,
        1050,
        ModifierSnapshot::REST,
        &ACTIVATE_GATE_OPEN,
        &readings,
    );
    let entries = bus.outbox().entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].subcode, 0x01, "暂停支命令码 0xa0001");
    assert_eq!(entries[0].origin, "win32-ring", "来源标签随行");
    let j = bus.stamp_journal();
    assert_eq!(
        j[1].disposition,
        StampDisposition::CommandOutbound { outbound_seq: 1 }
    );
    assert_eq!(j[1].origin, InputOrigin::Win32Ring);
    assert_eq!(j[1].ts_ms, 1050);
}

// ── #7/#9/#12 GameTick 只读面：FIFO 取走·幂等·快照不取走·门审计 ──────

#[test]
fn tick_read_drains_camera_fifo_once_and_outbound_snapshot_kept() {
    let mut session = booty_session("tick_fifo");
    let mut bus = InputCommandBus::new();
    let readings = SendGateReadings::OPEN;
    // 两 pan（seq 1/2 喂入序）+ 一条暂停命令入出站。
    bus.feed_stamped(
        &mut session,
        StampedInput::new(
            1,
            ModifierSnapshot::REST,
            SourcedInput::host(pan_event(1.0, 2.0)),
        ),
        &readings,
    );
    bus.feed_stamped(
        &mut session,
        StampedInput::new(
            2,
            ModifierSnapshot::REST,
            SourcedInput::host(pan_event(3.0, 4.0)),
        ),
        &readings,
    );
    bus.feed_stamped(
        &mut session,
        StampedInput::new(3, ModifierSnapshot::REST, enter_key(KeyKind::Press)),
        &readings,
    );
    bus.feed_stamped(
        &mut session,
        StampedInput::new(4, ModifierSnapshot::REST, enter_key(KeyKind::Release)),
        &readings,
    );
    let first = bus.tick_read(&session);
    assert_eq!(first.tick_index, 1);
    assert_eq!(first.pans.len(), 2, "FIFO 全取走");
    assert!(first.pans[0].seq < first.pans[1].seq, "pan seq 升序");
    assert_eq!(first.outbound_pending.len(), 1, "出站只读快照");
    assert_eq!(first.ts_ms, Some(4), "最近带戳输入时间戳");
    assert!(first.order_ok);
    assert!(first.unexecuted_unit_orders.is_empty());
    // 幂等：二读 pans 空、tick_index 推进、出站快照仍在（不取走）。
    let second = bus.tick_read(&session);
    assert_eq!(second.tick_index, 2);
    assert!(second.pans.is_empty());
    assert_eq!(second.outbound_pending.len(), 1);
    // 出站仍可被宿主 flush（U3 装配面不受只读影响）。
    assert!(bus.outbox().flush_frame(0x1e, 0, 0, false).is_some());
    // ledger 末行=TickRead（#12）。
    assert!(matches!(
        bus.ledger().last(),
        Some(BusLedgerRow::TickRead {
            tick_index: 2,
            pans_drained: 0,
            outbound_pending: 1,
        })
    ));
}

#[test]
fn tick_read_pause_gate_audit_and_order_check() {
    let mut session = booty_session("tick_pause");
    let mut bus = InputCommandBus::new();
    let readings = SendGateReadings::OPEN;
    let feed = |bus: &mut InputCommandBus,
                session: &mut game_session::GameSession,
                ts: i32,
                kind: KeyKind| {
        bus.feed_stamped(
            session,
            StampedInput::new(ts, ModifierSnapshot::REST, enter_key(kind)),
            &readings,
        );
    };
    // 第一对点击（ts 10/20）：Pause 提交——会话暂停旗置位。
    feed(&mut bus, &mut session, 10, KeyKind::Press);
    feed(&mut bus, &mut session, 20, KeyKind::Release);
    // 暂停态读：门只审计不阻读（读取≠执行）。
    let paused_read = bus.tick_read(&session);
    assert_eq!(paused_read.session_paused, true, "暂停门读数入审计");
    assert_eq!(paused_read.outbound_pending.len(), 1);
    assert!(paused_read.order_ok, "出站 seq 严格单调");
    // 第二对点击（ts 30/40）：Unpause——末态未暂停。
    feed(&mut bus, &mut session, 30, KeyKind::Press);
    feed(&mut bus, &mut session, 40, KeyKind::Release);
    let final_read = bus.tick_read(&session);
    assert_eq!(final_read.session_paused, false);
    assert_eq!(final_read.outbound_pending.len(), 2);
    assert!(final_read.order_ok);
}

// ── #8 单位操作族：只登记不执行 ───────────────────────────────────────

#[test]
fn tick_read_unit_orders_registered_not_executed() {
    let session = booty_session("tick_unit");
    let mut bus = InputCommandBus::new();
    // 宿主直装单位族条目（0x10 ∈ 70 码表 → 过门入缓冲；输入起源未证=本刀
    // 边界 3——只可能有宿主直装路）。
    bus.outbox()
        .enqueue(
            0x10,
            &[],
            "host",
            "测试直装（单位族只登记）",
            war3::netcmd::FN_SEND,
            &SendGateReadings::OPEN,
        )
        .expect("0x10 ∈ COMMANDS 表");
    let read = bus.tick_read(&session);
    assert_eq!(read.unexecuted_unit_orders, vec![(1, 0x10)], "只登记不执行");
    assert_eq!(read.outbound_pending.len(), 1);
    // 族带核对（E-0210 表1：0x10..=0x1e）。
    assert!(war3::netcmd::is_unit_order(0x10));
    assert!(war3::netcmd::is_unit_order(0x1e));
    assert!(!war3::netcmd::is_unit_order(0x0f));
    assert!(!war3::netcmd::is_unit_order(0x1f));
}

// ── #10 Unsupported 维持：未知输入/键面/子码 ──────────────────────────

#[test]
fn unsupported_stays_structured_through_tick() {
    let mut session = booty_session("unsup");
    let mut bus = InputCommandBus::new();
    let readings = SendGateReadings::OPEN;
    // 未知输入族 + 未知键面（VK 0xC0 无键面）。
    bus.feed_stamped(
        &mut session,
        StampedInput::new(
            1,
            ModifierSnapshot::REST,
            SourcedInput::host(InputEvent::Unknown("未在库测试输入")),
        ),
        &readings,
    );
    bus.feed_stamped(
        &mut session,
        StampedInput::new(
            2,
            ModifierSnapshot::REST,
            SourcedInput::host(InputEvent::Key {
                vk: 0xC0,
                kind: KeyKind::Press,
                gate: ACTIVATE_GATE_OPEN,
            }),
        ),
        &readings,
    );
    let j = bus.stamp_journal();
    assert_eq!(j[0].class, InputClass::Unsupported);
    assert_eq!(
        j[1].class,
        InputClass::Key {
            vk: 0xC0,
            kind: KeyKind::Press,
            engine_routed: false, // KeyFace::Unrouted
        }
    );
    // 未知子码：出站拒且缓冲不增（既有结构化拒绝面）。
    let err = bus
        .outbox()
        .enqueue(
            0x08,
            &[],
            "host",
            "缺席子码测试",
            war3::netcmd::FN_SEND,
            &readings,
        )
        .err()
        .expect("0x08 缺席应拒");
    assert_eq!(err, OutboxReject::UnsupportedSubcode(0x08));
    let read = bus.tick_read(&session);
    assert_eq!(read.unsupported_inputs, 2, "Family::UnknownInput 计数透出");
    assert_eq!(read.outbound_pending.len(), 0);
    assert!(read.unexecuted_unit_orders.is_empty());
}

// ── #11 命令信用只读面（ChainMetering::credit_of；E-0231 别名定谳） ────

#[test]
fn chain_credit_of_slot_readout() {
    let idle_pump = || {
        CommandPump::new(PumpMode::Gated).with_gate_env(GateEnv {
            idle: true,
            ..GateEnv::default()
        })
    };
    let pause_stream = |cmds: &[u8]| -> Vec<u8> {
        let len = u16::try_from(cmds.len()).unwrap();
        let mut v = vec![0u8, (len & 0xff) as u8, (len >> 8) as u8];
        v.extend_from_slice(cmds);
        v
    };
    // 槽 0 两条（各 2 命令字节）：credit_of(0)=4（env+0x284 信用域）。
    let mut pump = idle_pump();
    let mut chain = CommandRecordChain::new();
    for _ in 0..2 {
        chain.push(ChainRecord::new(
            0x1e,
            pause_stream(&[0x01, 0x02]),
            0,
            false,
        ));
    }
    chain.step(&mut pump, 0, &|k| k).unwrap();
    chain.step(&mut pump, 0, &|k| k).unwrap();
    assert_eq!(chain.metering().credit_of(0), 4);
    assert_eq!(chain.metering().credit_of(7), 0, "空槽=0");
    // 非槽 0：pump_flag=true ∧ local_slot=3 → 信用入槽 3。
    let mut chain = CommandRecordChain::new();
    chain.push(ChainRecord::new(0x1e, pause_stream(&[0x01]), 3, true));
    chain.step(&mut pump, 3, &|k| k).unwrap();
    assert_eq!(chain.metering().credit_of(3), 1);
    assert_eq!(chain.metering().credit_of(0), 0, "非槽 0 不入本机缓冲");
}
