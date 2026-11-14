//! 输入事件→镜头/命令队列模型验收（输入与命令域窗口·队列刀，纯消费）。
//!
//! 证据锚（全部在库，零新取证）：E-0174 D7（引擎输入回调逐消息表/环形
//! 压入体/焦点失活效果）、E-0117 ②④（环 FIFO/修饰键探针）、E-0094 ④
//! （激活链 press→release→click）、E-0101 ⑥（鼠标面反证）、E-0210 ④+刀G
//! （发送门 raw 三条件/0x400 上限/FUN_6f310c80 回合计量）、E-0219 ①+定谳
//! ①②（记录对象/帧文法/批次文法/mode 对）、E-0213 面②③④（切换钮/平移
//! 三门链）、E-0231 事实D（turn 环补给与命令缓冲）。
//!
//! 覆盖（台账验收表 #1..#17）：按下/释放/重复/修饰键/焦点失活/暂停门/
//! 队列顺序/Unsupported/信用·序号·来源·失败原因。

use std::path::{Path, PathBuf};

use war3::game_input::source::{
    key_kind_from_ring, normalize_ring, ring_key, winit_key, InputOrigin, NormalizedInput,
    SourcedInput, WinitKeyInput, FOCUS_LOSS_EFFECTS,
};
use war3::game_input::{
    BusLedgerRow, InputCommandBus, KeyKind, Outcome, QueuedPan, ToggleDirection,
    OUTBOUND_CHAIN_CONTRACT,
};
use war3::game_session::{self, LoadPolicy};
use war3::glue::evtrt::ActivateGate;
use war3::netcmd::{
    ChainRecord, CommandPump, CommandRecordChain, DispatchEvent, GateEnv, OutboxEvent,
    OutboxReject, PumpMode, SendGateReadings, StreamStop, SuppressReason, FN_PUMP, FN_PUMP_HOST,
    FN_SEND,
};
use war3::window::input_wndproc::{engine_input_wndproc, EngineInputState, EngineWndprocIo};
use war3::window::pump::RingLog16;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// war3.mpq 档内 (2)BootyBay.w3m 起会话（与 game_input_e0094 同法）。
fn booty_session(tag: &str) -> game_session::GameSession {
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp: PathBuf = std::env::temp_dir().join(format!("input_cmdqueue_booty_{tag}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    match game_session::LoadSession::new(tmp, LoadPolicy::default()).run() {
        game_session::StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 起会话失败：{other:?}"),
    }
}

fn gate_open() -> ActivateGate {
    war3::game_input::ACTIVATE_GATE_OPEN
}

/// wndproc 测试 IO 桩（记录调用形状；效果全零值）。
#[derive(Default)]
struct RecIo {
    cursor: (i32, i32),
}

impl EngineWndprocIo for RecIo {
    fn get_cursor_pos(&mut self) -> (i32, i32) {
        self.cursor
    }
    fn screen_to_client(&mut self, _h: u32, x: i32, y: i32) -> (i32, i32) {
        (x, y)
    }
    fn set_cursor_pos(&mut self, _x: i32, _y: i32) {}
    fn set_capture(&mut self, _h: u32) {}
    fn release_capture(&mut self) {}
    fn focus_window_rect(&mut self) -> (i32, i32, i32, i32) {
        (0, 0, 1280, 960)
    }
    fn get_acp(&mut self) -> u32 {
        0
    }
    fn modifier_probe(&mut self) -> bool {
        false
    }
    fn def_window_proc(&mut self, _h: u32, _m: u32, _w: u32, _l: u32) -> u32 {
        0
    }
    fn input_sink(&mut self, _w: u32, _l: u32) -> u32 {
        0
    }
}

fn ring_rec(msg: u32, f2: u32) -> [u32; 5] {
    [0x1001, msg, f2, 0, 0]
}

// ── #1 按下/释放/重复 ────────────────────────────────────────────────

/// 环记录键盘族三态分类（公开 SDK 契约面 U1）：0x100 重复计数 1/3、
/// 0x101、0x104/0x105 系统键同族。
#[test]
fn ring_key_kind_press_release_repeat() {
    assert_eq!(key_kind_from_ring(0x100, 1), Some(KeyKind::Press));
    assert_eq!(key_kind_from_ring(0x100, 3), Some(KeyKind::Repeat));
    assert_eq!(key_kind_from_ring(0x101, 1), Some(KeyKind::Release));
    assert_eq!(key_kind_from_ring(0x104, 1), Some(KeyKind::Press));
    assert_eq!(key_kind_from_ring(0x105, 1), Some(KeyKind::Release));
    assert_eq!(key_kind_from_ring(0x200, 1), None, "非键盘 msg");
    // 归一化：vk 占位 0（环记录不承载键值——e0174 未决②）。
    match normalize_ring(&ring_rec(0x100, 2)) {
        NormalizedInput::Key {
            vk,
            kind,
            repeat,
            engine_code,
        } => {
            assert_eq!(vk, 0);
            assert_eq!(kind, KeyKind::Repeat);
            assert_eq!(repeat, 2);
            assert_eq!(engine_code, None);
        }
        other => panic!("键盘归一化：{other:?}"),
    }
    // 宿主补键值 → engine_code 过键码门（Enter→0x201）。
    match ring_key(0x0D, &ring_rec(0x100, 1)) {
        NormalizedInput::Key {
            vk,
            kind,
            engine_code,
            ..
        } => {
            assert_eq!(vk, 0x0D);
            assert_eq!(kind, KeyKind::Press);
            assert_eq!(engine_code, Some(0x201), "键码门 Enter→0x201");
        }
        other => panic!("ring_key：{other:?}"),
    }
}

// ── #2 修饰键 ────────────────────────────────────────────────────────

/// 修饰键面：键码门 VK_SHIFT/CTRL/ALT→0/1/2、F4→0x303 探针路；探针
/// which→VK 与 `pump::modifier_vk` 单一源对合（消费期活读，非事件镜像）。
#[test]
fn modifier_faces_via_key_gate_and_probe() {
    use war3::window::input_wndproc::key_gate;
    assert_eq!(key_gate(0x10), Some(0), "Shift→码 0");
    assert_eq!(key_gate(0x11), Some(1), "Ctrl→码 1");
    assert_eq!(key_gate(0x12), Some(2), "Alt→码 2");
    assert_eq!(key_gate(0x73), Some(0x303), "F4→0x303 修饰键探针路");
    // 探针两段体（E-0117 事实④）：which→VK 与 pump 域单一源对合。
    for (which, want_vk) in [(0u32, 0x11u32), (1, 0x10), (2, 0x12)] {
        assert_eq!(
            war3::window::pump::modifier_vk(which),
            want_vk,
            "probe which={which}"
        );
    }
    // 归一化修饰键走 Key 面（键码门给出引擎码）。
    match ring_key(0x11, &ring_rec(0x100, 1)) {
        NormalizedInput::Key {
            engine_code: Some(1),
            ..
        } => {}
        other => panic!("修饰键归一化：{other:?}"),
    }
}

// ── #3 焦点失活 ──────────────────────────────────────────────────────

/// WM_ACTIVATE：掩码清零+入队 (0,0,0)（方向未承载）；键盘按下镜像不被清除
/// （原版无键盘清除写方在证——U2）；效果锚三联。
#[test]
fn focus_deactivate_clears_mask_and_notifies_ring() {
    let mut io = RecIo::default();
    let mut st = EngineInputState {
        button_mask: 0b111,
        ..EngineInputState::default()
    };
    // 先按住鼠标左键（掩码 1 已置）后失活。
    engine_input_wndproc(&mut io, &mut st, 1, 0x06 /* WM_ACTIVATE */, 0, 0);
    assert_eq!(st.button_mask, 0, "WM_ACTIVATE 清按键掩码");
    let rec = st.ring.pop().expect("失活入队 (0,0,0)");
    assert_eq!(rec, [1, 0x06, 0, 0, 0]);
    match normalize_ring(&rec) {
        NormalizedInput::FocusChange => {}
        other => panic!("失活归一化：{other:?}"),
    }
    // WM_ACTIVATEAPP：空闲门写、无环记录。
    engine_input_wndproc(&mut io, &mut st, 1, 0x1C, 0, 0);
    assert_eq!(st.idle_gate, 0, "失活 wparam=0 写空闲门（==0 走空闲链）");
    assert!(st.ring.is_empty(), "ACTIVATEAPP 无环记录（E-0174 D7）");
    // 键盘按下镜像：泵内 Enter 按下→失活事件→Release 仍构成激活（无清除）。
    let mut session = booty_session("focus_mirror");
    let mut bus = InputCommandBus::new();
    let readings = SendGateReadings::OPEN;
    bus.feed(
        &mut session,
        SourcedInput::win32_key(0x0D, KeyKind::Press, gate_open()),
        &readings,
    );
    let rec = bus.feed(
        &mut session,
        SourcedInput::host(war3::game_input::InputEvent::Unknown(
            "WM_ACTIVATE：效果域（掩码清零），无会话命令",
        )),
        &readings,
    );
    assert!(matches!(rec.outcome, Outcome::Rejected(_)));
    let rec = bus.feed(
        &mut session,
        SourcedInput::win32_key(0x0D, KeyKind::Release, gate_open()),
        &readings,
    );
    assert!(
        matches!(rec.outcome, Outcome::ToggleSubmitted { .. }),
        "失活不清键盘按下镜像（U2 注记）：{}",
        rec.summary()
    );
    // 效果锚三联（targets 单一源）。
    let anchors: Vec<u32> = FOCUS_LOSS_EFFECTS.iter().map(|(_, va)| *va).collect();
    assert_eq!(
        anchors,
        vec![
            war3::window::input_wndproc::targets::BUTTON_MASK as u32,
            war3::window::input_wndproc::targets::IDLE_GATE as u32,
            war3::window::input_wndproc::targets::RELEASE_GUARD as u32,
        ]
    );
}

// ── #4 环 FIFO 顺序（满环丢最旧） ────────────────────────────────────

#[test]
fn ring_fifo_order_with_wrap_drops_oldest() {
    let mut ring = RingLog16::default();
    for i in 0..18u32 {
        ring.push_record([i, 0x100, 1, 0, 0]);
    }
    let mut got = Vec::new();
    while let Some(rec) = ring.pop() {
        got.push(rec[0]);
    }
    // 16 槽：压 18 条丢最旧 2 条（0、1），余 3..=17 保序。
    assert_eq!(got.len(), 15);
    assert_eq!(got.first(), Some(&3));
    assert_eq!(got.last(), Some(&17));
    assert!(got.windows(2).all(|w| w[0] < w[1]), "FIFO 保序");
}

// ── #5/#6 总线：激活命令镜像入站与三态拒绝 ───────────────────────────

#[test]
fn bus_toggle_mirrors_into_outbox_with_source_and_seq() {
    let mut session = booty_session("bus_mirror");
    let mut bus = InputCommandBus::new();
    let readings = SendGateReadings::OPEN;
    bus.feed(
        &mut session,
        SourcedInput::win32_key(0x0D, KeyKind::Press, gate_open()),
        &readings,
    );
    let rec = bus.feed(
        &mut session,
        SourcedInput::win32_key(0x0D, KeyKind::Release, gate_open()),
        &readings,
    );
    let Outcome::ToggleSubmitted { direction, .. } = &rec.outcome else {
        panic!("应提交：{}", rec.summary())
    };
    assert_eq!(direction, &ToggleDirection::Pause);
    assert!(session.lifecycle().paused(), "泵语义保留：会话暂停");
    let outbox = bus.outbox();
    assert_eq!(outbox.len(), 1);
    let e = &outbox.entries()[0];
    assert_eq!(e.seq, 1, "出站序号 1 起");
    assert_eq!(e.subcode, 0x01);
    assert_eq!(e.name, "Pause");
    assert_eq!(e.code, 0x0a_0001);
    assert!(e.payload.is_empty(), "Pause 零载荷族");
    assert_eq!(e.origin, "win32-ring", "来源在案");
    assert_eq!(e.send_core_va, war3::camstate::pause_vtables::FN_SEND_PAUSE);
    assert!(e.path.contains("6f3a53b0"), "发射路径注记：{}", e.path);
    // journal 与总线 ledger 双留痕。
    assert!(matches!(
        outbox.journal()[0],
        OutboxEvent::Enqueued {
            seq: 1,
            subcode: 0x01,
            name: "Pause"
        }
    ));
    assert!(matches!(
        bus.ledger()[1],
        BusLedgerRow::OutboundEnqueued {
            outbound_seq: 1,
            origin: InputOrigin::Win32Ring,
            ..
        }
    ));
    // 配对序：再按一次 → Unpause 支镜像（seq=2）。
    bus.feed(
        &mut session,
        SourcedInput::win32_key(0x0D, KeyKind::Press, gate_open()),
        &readings,
    );
    bus.feed(
        &mut session,
        SourcedInput::win32_key(0x0D, KeyKind::Release, gate_open()),
        &readings,
    );
    assert_eq!(bus.outbox().len(), 2);
    assert_eq!(bus.outbox().entries()[1].subcode, 0x02);
    assert_eq!(
        bus.outbox().entries()[1].send_core_va,
        war3::camstate::pause_vtables::FN_SEND_UNPAUSE
    );
}

#[test]
fn bus_toggle_send_gate_three_rejects() {
    for (readings, want) in [
        (
            SendGateReadings {
                slot_match: false,
                state_record: 4,
                queried_nonempty: true,
            },
            OutboxReject::SlotMismatch,
        ),
        (
            SendGateReadings {
                slot_match: true,
                state_record: 2,
                queried_nonempty: true,
            },
            OutboxReject::TurnGateNotOpen { state_record: 2 },
        ),
        (
            SendGateReadings {
                slot_match: true,
                state_record: 4,
                queried_nonempty: false,
            },
            OutboxReject::QueriedEmpty,
        ),
    ] {
        let mut session = booty_session("bus_gate");
        let mut bus = InputCommandBus::new();
        bus.feed(
            &mut session,
            SourcedInput::win32_key(0x0D, KeyKind::Press, gate_open()),
            &readings,
        );
        bus.feed(
            &mut session,
            SourcedInput::win32_key(0x0D, KeyKind::Release, gate_open()),
            &readings,
        );
        // 会话已翻（泵先行——双重门各自留痕）；出站拒、缓冲不增。
        assert!(session.lifecycle().paused());
        assert_eq!(bus.outbox().len(), 0, "拒绝不入缓冲");
        let BusLedgerRow::OutboundRejected { reason, .. } = bus.ledger()[1] else {
            panic!("ledger 应记拒绝：{:?}", bus.ledger())
        };
        assert_eq!(reason, want);
    }
}

// ── #7/#8 出站门余面：预算上限与未在库子码 ──────────────────────────

#[test]
fn outbox_budget_and_unknown_subcode() {
    let mut outbox = war3::netcmd::CommandOutbox::new();
    // ArrowKey=1B 载荷（子码+载荷=2B/条）：0x400=1024 → 恰 512 条，第 513 拒。
    for i in 0..512 {
        let payload = [7u8];
        outbox
            .enqueue(
                0x75,
                &payload,
                "host",
                "测试带",
                FN_SEND,
                &SendGateReadings::OPEN,
            )
            .unwrap_or_else(|e| panic!("第 {i} 条应过门：{e:?}"));
    }
    assert_eq!(outbox.buffered_bytes(), 0x400);
    let payload = [7u8];
    let err = outbox
        .enqueue(
            0x75,
            &payload,
            "host",
            "测试带",
            FN_SEND,
            &SendGateReadings::OPEN,
        )
        .err()
        .expect("第 513 条应越限");
    assert_eq!(
        err,
        OutboxReject::BudgetExceeded {
            buffered: 0x400,
            limit: 0x400,
            need: 2
        }
    );
    assert_eq!(outbox.len(), 512);
    // 未在库子码（0x08 泵缺席带）：结构化 Unsupported。
    let err = outbox
        .enqueue(
            0x08,
            &[],
            "host",
            "测试带",
            FN_SEND,
            &SendGateReadings::OPEN,
        )
        .err()
        .expect("缺席子码应拒");
    assert_eq!(err, OutboxReject::UnsupportedSubcode(0x08));
    let j = outbox.journal();
    assert!(matches!(
        j[512],
        OutboxEvent::Rejected {
            reason: OutboxReject::BudgetExceeded { .. },
            ..
        }
    ));
    assert!(matches!(
        j[513],
        OutboxEvent::Rejected {
            reason: OutboxReject::UnsupportedSubcode(0x08),
            ..
        }
    ));
}

// ── #9 帧/批次字节与回读 ─────────────────────────────────────────────

#[test]
fn outbox_flush_frame_bytes_round_trip() {
    let mut outbox = war3::netcmd::CommandOutbox::new();
    assert!(
        outbox.flush_frame(0x1e, 0, 0, false).is_none(),
        "空缓冲无帧"
    );
    assert!(
        outbox.flush_frame(0x1b, 0, 0, false).is_none(),
        "非 0x1e/0x1f 帧族拒绝（UnprovenFrame 同式）"
    );
    outbox
        .enqueue(
            0x01,
            &[],
            "host",
            "暂停支",
            FN_SEND,
            &SendGateReadings::OPEN,
        )
        .unwrap();
    outbox
        .enqueue(
            0x02,
            &[],
            "host",
            "恢复支",
            FN_SEND,
            &SendGateReadings::OPEN,
        )
        .unwrap();
    let record = outbox.flush_frame(0x1e, 0, 0, false).expect("装配帧记录");
    // 批次 [发送者 0][len=2 LE][流 01 02] 装进帧载荷。
    assert_eq!(record.data, vec![0x00, 0x02, 0x00, 0x01, 0x02]);
    assert_eq!(record.frame, 0x1e);
    assert_eq!(record.mode(), Some(0));
    assert_eq!(outbox.len(), 0, "装配后缓冲清空");
    // 回读（replay 批次解析单一源）。
    let (batch, next) = war3::replay::next_batch(&record.data, 0).expect("批次可解析");
    assert_eq!(batch.sender_key, 0);
    assert_eq!(batch.len, 2);
    assert_eq!(batch.commands, &[0x01, 0x02]);
    assert_eq!(next, record.data.len());
    // slot 归一（>0x3f→0x32）。
    let r = ChainRecord::new(0x1f, vec![], 0x55, true);
    assert_eq!(r.slot, 0x32);
    assert_eq!(r.mode(), Some(1));
}

// ── #10/#11/#12/#13 记录链：计量/槽位/缺席子码/封锁许可 ──────────────

fn pause_stream(cmds: &[u8]) -> Vec<u8> {
    let len = u16::try_from(cmds.len()).unwrap();
    let mut v = vec![0u8, (len & 0xff) as u8, (len >> 8) as u8];
    v.extend_from_slice(cmds);
    v
}

fn idle_pump() -> CommandPump {
    CommandPump::new(PumpMode::Gated).with_gate_env(GateEnv {
        idle: true,
        ..GateEnv::default()
    })
}

#[test]
fn chain_step_metering_round_fold_and_credit() {
    let mut pump = idle_pump();
    let mut chain = CommandRecordChain::new();
    // 记录一：0x1e（mode 0）槽 0 带泵旗标关 → 泵槽 0；流 [01 02]。
    chain.push(ChainRecord::new(
        0x1e,
        pause_stream(&[0x01, 0x02]),
        0,
        false,
    ));
    let report = chain
        .step(&mut pump, 0, &|k| k)
        .unwrap()
        .expect("步进一记录");
    assert_eq!(report.pump_slot, 0);
    assert_eq!(report.events.len(), 2, "Pause+Unpause 双 fire");
    assert!(report
        .events
        .iter()
        .all(|e| matches!(e, DispatchEvent::Fired(_))));
    assert_eq!(report.consumed, 2, "零载荷两命令=2 字节");
    assert!(report.round_bumped);
    assert_eq!(report.local_credit, 2);
    assert_eq!(chain.metering().round_count, 1);
    assert_eq!(chain.metering().consumed_by_slot.get(&0), Some(&2));
    assert_eq!(chain.metering().fold_hash, 0, "0x1e（mode 0）不动折叠哈希");
    // 记录二：0x1f（mode 1）本机槽 0 带泵旗标 → 折叠哈希+收尾带计数。
    chain.push(ChainRecord::new(0x1f, pause_stream(&[0x01]), 0, true));
    let report = chain
        .step(&mut pump, 0, &|k| k)
        .unwrap()
        .expect("步进二记录");
    assert_eq!(report.pump_slot, 0, "泵旗标→本机槽 0");
    assert_eq!(report.consumed, 1);
    let want_fold = war3::netcmd::turn_metering::fold_step(0, 1);
    assert_eq!(chain.metering().fold_hash, want_fold, "×7+消费>>3 单一源");
    assert_eq!(chain.metering().local_turn_tail_fires, 1, "U4 计数面");
    assert_eq!(chain.metering().round_count, 2);
    // 空链：枯竭=None（时钟泵断环通路）。
    assert!(chain.step(&mut pump, 0, &|k| k).unwrap().is_none());
    assert_eq!(chain.journal().len(), 2, "journal 步进序留痕");
}

#[test]
fn chain_nonlocal_slot_no_round_no_local_credit() {
    let mut pump = idle_pump();
    let mut chain = CommandRecordChain::new();
    // 本机槽 3 + 泵旗标：泵槽 3（全通带）；回合不动、信用入槽 3 记录域。
    chain.push(ChainRecord::new(0x1e, pause_stream(&[0x01]), 3, true));
    let report = chain.step(&mut pump, 3, &|k| k).unwrap().expect("步进");
    assert_eq!(report.pump_slot, 3);
    assert!(!report.round_bumped);
    assert_eq!(report.local_credit, 0, "非槽 0 不入本机命令缓冲");
    assert_eq!(chain.metering().round_count, 0);
    assert_eq!(chain.metering().consumed_by_slot.get(&3), Some(&1));
    assert!(chain.metering().consumed_by_slot.get(&0).is_none());
}

#[test]
fn chain_default_exit_counts_missing_subcode_byte() {
    let mut pump = idle_pump();
    let mut chain = CommandRecordChain::new();
    // 流 [01 55]：0x55 ∈ 缺席带（0x52..=0x5f）→ DefaultExit 退出整包。
    chain.push(ChainRecord::new(
        0x1e,
        pause_stream(&[0x01, 0x55]),
        0,
        false,
    ));
    let report = chain.step(&mut pump, 0, &|k| k).unwrap().expect("步进");
    assert_eq!(report.events.len(), 1);
    assert_eq!(report.stop, Some(StreamStop::DefaultExit(0x55)));
    assert_eq!(report.consumed, 2, "缺席子码字节计入消费");
}

#[test]
fn chain_block_permit_suppresses_pause_in_gated_band() {
    // [env+0x2a8]!=0（idle=false）→ 泵实时门弃 Pause（封锁许可位）。
    let mut pump = CommandPump::new(PumpMode::Gated);
    let mut chain = CommandRecordChain::new();
    chain.push(ChainRecord::new(0x1e, pause_stream(&[0x01]), 0, false));
    let report = chain.step(&mut pump, 0, &|k| k).unwrap().expect("步进");
    assert_eq!(
        report.events,
        vec![DispatchEvent::Suppressed {
            subcode: 0x01,
            name: "Pause",
            reason: SuppressReason::RealtimeGate,
        }]
    );
    // 计量不受门影响（FUN_6f310c80 在泵后恒执行）。
    assert_eq!(report.consumed, 1);
    assert_eq!(chain.metering().round_count, 1);
}

#[test]
fn chain_truncated_batch_is_silently_tolerated() {
    // E-0219 定谳②：截断批次（批头声明 len=5 而记录体仅 1 字节流）→
    // 泵循环顶探测静默容忍（真档 0x1f 空 N=2 记录「6d 00」即此形态）——
    // next_batch 不产批 → 无泵调用、消费 0；批次文法保证 pump 侧流长恒有
    // 字节背书（PumpError=防御性信封，正常不可达）。
    let mut pump = idle_pump();
    let mut chain = CommandRecordChain::new();
    let mut bad = vec![0u8, 0x05, 0x00];
    bad.push(0x01);
    chain.push(ChainRecord::new(0x1e, bad, 0, false));
    let report = chain
        .step(&mut pump, 0, &|k| k)
        .unwrap()
        .expect("步进不报错");
    assert_eq!(report.consumed, 0);
    assert!(report.events.is_empty());
    assert_eq!(report.stop, None);
    assert_eq!(
        chain.metering().round_count,
        1,
        "计量仍按记录推进（宿主层语义）"
    );
}

// ── #14 补给环（命令缓冲信用供给侧） ─────────────────────────────────

#[test]
fn chain_top_up_loop_credit_and_depletion() {
    // 枯竭支：5 条 2B 记录 → 步 5 后 buf=10 < 0x19 且链空=depleted。
    let mut pump = idle_pump();
    let mut chain = CommandRecordChain::new();
    for _ in 0..5 {
        chain.push(ChainRecord::new(
            0x1e,
            pause_stream(&[0x01, 0x02]),
            0,
            false,
        ));
    }
    let (steps, depleted, buf) = chain.top_up_loop(&mut pump, 0, &|k| k, 0);
    assert_eq!((steps, depleted, buf), (5, true, 10));
    assert_eq!(chain.metering().round_count, 5);
    // 足量支：13 条 2B=26 ≥ 0x19 → 步 13 不枯竭。
    let mut chain = CommandRecordChain::new();
    for _ in 0..20 {
        chain.push(ChainRecord::new(
            0x1e,
            pause_stream(&[0x01, 0x02]),
            0,
            false,
        ));
    }
    let (steps, depleted, buf) = chain.top_up_loop(&mut pump, 0, &|k| k, 0);
    assert_eq!((steps, depleted, buf), (13, false, 26));
    // command_chain_step 对合形状：单步 Some(2)→枯竭 None。
    let mut chain = CommandRecordChain::new();
    chain.push(ChainRecord::new(
        0x1e,
        pause_stream(&[0x01, 0x02]),
        0,
        false,
    ));
    assert_eq!(
        chain.command_chain_step(&mut pump, 0, &|k| k).unwrap(),
        Some(2)
    );
    assert_eq!(
        chain.command_chain_step(&mut pump, 0, &|k| k).unwrap(),
        None
    );
}

// ── #15 镜头暂存队列（暂停门/顺序） ──────────────────────────────────

#[test]
fn camera_queue_staging_and_pause_gate() {
    let mut session = booty_session("cam_queue");
    let mut bus = InputCommandBus::new();
    let readings = SendGateReadings::OPEN;
    let pan = war3::game_input::InputEvent::CameraPanTick {
        x: 10.0,
        y: 20.0,
        readings: war3::game_input::PanReadings {
            pan_enabled: true,
            clamp_limit: 4000.0,
            occupied_user: false,
            quickpos_ring_empty: false,
            obj84_getter_zero: false,
        },
    };
    bus.feed(&mut session, SourcedInput::host(pan), &readings);
    let pan2 = war3::game_input::InputEvent::CameraPanTick {
        x: 30.0,
        y: -5.0,
        readings: war3::game_input::PanReadings {
            pan_enabled: true,
            clamp_limit: 4000.0,
            occupied_user: false,
            quickpos_ring_empty: false,
            obj84_getter_zero: false,
        },
    };
    bus.feed(&mut session, SourcedInput::host(pan2), &readings);
    let drained = bus.camera().drain();
    assert_eq!(
        drained
            .iter()
            .map(|p: &QueuedPan| (p.record.x, p.record.y))
            .collect::<Vec<_>>(),
        vec![(10.0, 20.0), (30.0, -5.0)],
        "FIFO 保序"
    );
    assert!(bus.camera().pending().is_empty());
    // 暂停门：三门链断 → 冻结不入队（ledger 记 PanFrozenNoted）。
    assert!(matches!(
        session.submit(war3::game_session::SessionCommand::Pause),
        war3::game_session::CommandResult::Emitted(_)
    ));
    let pan3 = war3::game_input::InputEvent::CameraPanTick {
        x: 1.0,
        y: 1.0,
        readings: war3::game_input::PanReadings {
            pan_enabled: true,
            clamp_limit: 4000.0,
            occupied_user: false,
            quickpos_ring_empty: false,
            obj84_getter_zero: false,
        },
    };
    bus.feed(&mut session, SourcedInput::host(pan3), &readings);
    assert!(bus.camera().pending().is_empty(), "暂停冻结不入队");
    assert!(matches!(
        bus.ledger().last(),
        Some(BusLedgerRow::PanFrozenNoted { .. })
    ));
}

// ── #16 winit 来源 ───────────────────────────────────────────────────

#[test]
fn winit_origin_maps_without_new_semantics() {
    let norm = winit_key(WinitKeyInput {
        vk: 0x0D,
        repeat: false,
        pressed: true,
    });
    assert!(matches!(
        norm,
        NormalizedInput::Key {
            vk: 0x0D,
            kind: KeyKind::Press,
            engine_code: Some(0x201),
            ..
        }
    ));
    let norm = winit_key(WinitKeyInput {
        vk: 0x0D,
        repeat: true,
        pressed: true,
    });
    assert!(matches!(
        norm,
        NormalizedInput::Key {
            kind: KeyKind::Repeat,
            repeat: 1,
            ..
        }
    ));
    // 行为与同 VK 的 Host/Win32 输入一致：仅来源标签不同（不另立未证语义）。
    let mut session = booty_session("winit_origin");
    let mut bus = InputCommandBus::new();
    let readings = SendGateReadings::OPEN;
    bus.feed(
        &mut session,
        SourcedInput::winit_key(0x0D, KeyKind::Press, gate_open()),
        &readings,
    );
    bus.feed(
        &mut session,
        SourcedInput::winit_key(0x0D, KeyKind::Release, gate_open()),
        &readings,
    );
    assert!(session.lifecycle().paused());
    assert_eq!(bus.outbox().entries()[0].origin, "winit");
}

// ── #17 未知键/未知输入族/鼠标面：结构化 Unsupported ─────────────────

#[test]
fn unknown_inputs_stay_structured_and_out_of_queues() {
    let mut session = booty_session("unknown_queue");
    let mut bus = InputCommandBus::new();
    let readings = SendGateReadings::OPEN;
    // 未在库键面（'A'）。
    let rec = bus.feed(
        &mut session,
        SourcedInput::win32_key(0x41, KeyKind::Press, gate_open()),
        &readings,
    );
    assert!(matches!(
        rec.outcome,
        Outcome::Rejected(war3::game_input::InputReject::KeyFaceUnrouted(0x41))
    ));
    // 鼠标归一化面 → 结构化去向注记（E-0101⑥ 反证），不入任何队列。
    let mouse = normalize_ring(&[1, 0x201, 5, 7, 0]);
    assert!(matches!(
        mouse,
        NormalizedInput::MouseButton {
            mask: 1,
            pressed: true,
            x: 5,
            y: 7
        }
    ));
    let sourced = SourcedInput::from_normalized(InputOrigin::Win32Ring, mouse, gate_open());
    let rec = bus.feed(&mut session, sourced, &readings);
    match rec.outcome {
        Outcome::Rejected(war3::game_input::InputReject::NoSessionCommand { note }) => {
            assert!(note.contains("E-0101"), "note={note}");
        }
        other => panic!("鼠标面应结构化拒绝：{other:?}"),
    }
    // 表外消息。
    let norm = normalize_ring(&[1, 0x777, 0, 0, 0]);
    assert!(matches!(
        norm,
        NormalizedInput::Unsupported { msg: 0x777, .. }
    ));
    assert_eq!(bus.outbox().len(), 0);
    assert!(bus.camera().pending().is_empty());
    assert!(bus
        .ledger()
        .iter()
        .all(|r| matches!(r, BusLedgerRow::Noted { .. })));
}

// ── 契约锚（队列链） ─────────────────────────────────────────────────

#[test]
fn outbound_chain_contract_anchors() {
    assert_eq!(
        OUTBOUND_CHAIN_CONTRACT.evidence,
        &["E-0210", "E-0219", "E-0231"]
    );
    let vas: Vec<u32> = OUTBOUND_CHAIN_CONTRACT
        .chain
        .iter()
        .map(|(_, va)| *va)
        .collect();
    for canon in [
        FN_SEND,                                      // 0x6f30f1b0
        0x6f30_ade0,                                  // 记录链走查
        0x6f30_bac0,                                  // 记录链装填
        0x6f31_0f20,                                  // 缓冲补给
        FN_PUMP_HOST,                                 // 0x6f310c80
        FN_PUMP,                                      // 0x6f3086a0
        war3::netcmd::turn_metering::ROUND_COUNT,     // 0x1c68
        war3::netcmd::turn_metering::PLAYER_CONSUMED, // 0x284
        war3::netcmd::turn_metering::FOLD_HASH,       // 0x2258
    ] {
        assert!(vas.contains(&canon), "队列契约缺锚 0x{canon:08x}");
    }
    assert_eq!(FN_SEND, 0x6f30_f1b0);
    assert_eq!(FN_PUMP_HOST, 0x6f31_0c80);
    assert_eq!(FN_PUMP, 0x6f30_86a0);
}
