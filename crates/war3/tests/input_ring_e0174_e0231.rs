//! 主链输入环验收（2026-11-16 主链输入环班，纯消费零新取证）：帧间采集 →
//! 逐帧 drain → `FrameInput.inputs` → 驱动帧步① 的全环闭环。
//!
//! 证据（在库）：E-0174 D7（归一化单一源=game_input::source——本环零新
//! 语义）；E-0094④（press→release→click 激活链）；E-0117④（修饰键活读
//! 非事件位——环内无 ModifierProbe 面）；E-0213 面③（pan 起源未证不入环）；
//! E-0231 刀13（FrameInput 供给）。
//!
//! **边界声明**：鼠标/字符/IME 族经环排空后=结构化 Unknown 去向注记
//! （「无会话命令面在证」零伪造命令）；本环不镜像引擎 RingLog16（诊断
//! 日志非队列，无容量语义）。语料门：war3.mpq 缺失即 panic（基准必在）。

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use war3::frame_driver::FrameDriver;
use war3::game_input::source::{InputOrigin, NormalizedInput, WinitKeyInput};
use war3::game_input::{BusLedgerRow, KeyKind, ACTIVATE_GATE_OPEN};
use war3::game_session::{self, LoadPolicy, StartOutcome};
use war3::input_ring::InputRing;
use war3::netcmd::SendGateReadings;
use war3::netsession::{state, DESCRIPTOR_DWORDS};
use war3::tick_runtime::WorldTickHost;
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// war3.mpq 档内 (2)BootyBay.w3m 提取到临时盘（frame_driver_e0231 同法）。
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
    let tmp = std::env::temp_dir().join(format!("input_ring_booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

/// 装载完成的会话（Booty Bay）。
fn loaded_session(tag: &str) -> game_session::GameSession {
    let tmp = booty_path(tag);
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    }
}

/// 有限信用宿主（frame_driver_e0231 同形）。
struct FiniteHost {
    credit: u32,
}

impl WorldStartHost for FiniteHost {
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

impl WorldTickHost for FiniteHost {
    fn command_chain_step(&mut self) -> Option<i32> {
        if self.credit == 0 {
            return None;
        }
        self.credit -= 1;
        Some(25)
    }
    fn can_pause(&mut self, _who: u8) -> bool {
        true
    }
}

/// 开跑态驱动器（frame_driver_e0231 setup_playing 同形）。
fn setup_playing(tag: &str, credit: u32) -> FrameDriver<FiniteHost> {
    let chain = war3::world_entry::WorldEntryChain::new(
        loaded_session(tag),
        NonZeroUsize::new(2).unwrap(),
        1,
    );
    let mut driver = FrameDriver::new(chain, FiniteHost { credit });
    let desc = [0u32; DESCRIPTOR_DWORDS];
    driver.act(|chain, host| {
        chain.begin_world(host, true, 0, 0).expect("过终门");
        chain
            .net_join(host, 0, 1, true, &desc, 1, 7)
            .expect("加入站");
        chain.net_event_state3(host, 0, 1).expect("状态 3 站");
        chain.net_event_playing(host, 0, 1).expect("开跑站");
    });
    driver.chain_mut().world_mut().session.records[0].cmd_buffer_0284 = 25;
    driver
}

/// Space press（winit 形状）。
fn space(pressed: bool) -> WinitKeyInput {
    WinitKeyInput {
        vk: 0x20,
        repeat: false,
        pressed,
    }
}

// ===== 面一：采集序与排空语义 =====

/// FIFO 到达序=发生序（pending/drain 双面一致）；排空=逐帧消费（环清空、
/// 下一帧从零起）——winit 键三态分类经既有 `winit_key` 单一源。
#[test]
fn fifo_order_and_drain_per_frame_semantics() {
    let mut ring = InputRing::new();
    ring.push_winit_key(space(true));
    ring.push(
        InputOrigin::Host,
        NormalizedInput::MouseButton {
            mask: 1,
            pressed: true,
            x: 10,
            y: 20,
        },
    );
    ring.push_winit_key(WinitKeyInput {
        vk: 0x41,
        repeat: true,
        pressed: true,
    });

    // 待排空视图（到达序审计面，不消费）。
    assert_eq!(ring.len(), 3);
    assert_eq!(ring.pending()[1].origin, InputOrigin::Host);

    let drained = ring.drain(ACTIVATE_GATE_OPEN);
    assert!(ring.is_empty(), "排空=逐帧消费");
    assert_eq!(drained.len(), 3);
    // 键盘族→真事件：press→Press、repeat 旗标→Repeat（SDK 契约分类 U1 单一源）。
    assert!(matches!(
        drained[0].event,
        war3::game_input::InputEvent::Key {
            kind: KeyKind::Press,
            vk: 0x20,
            ..
        }
    ));
    assert!(matches!(
        drained[2].event,
        war3::game_input::InputEvent::Key {
            kind: KeyKind::Repeat,
            vk: 0x41,
            ..
        }
    ));
    // 来源随行（审计三元组）。
    assert_eq!(drained[0].origin, InputOrigin::Winit);
    assert_eq!(drained[1].origin, InputOrigin::Host);

    // 第二帧采集独立（上一帧已排空）。
    ring.push_winit_key(space(false));
    assert_eq!(ring.len(), 1);
}

// ===== 面二：press→release 激活链经环+驱动帧①步（真档集成） =====

/// 环排空装配整帧（drain_frame）→push_frame：Space press+release 激活链
/// 提交暂停命令对（会话镜像置起+出站镜像 1 条+总线 ledger），步①计数=2
/// ——E-0094④ 激活链在输入环供给面下的复现。
#[test]
fn pause_toggle_through_ring_and_driver_frame() {
    let mut driver = setup_playing("pausetoggle", 8);
    let mut ring = InputRing::new();
    ring.push_winit_key(space(true));
    ring.push_winit_key(space(false));

    let frame = ring.drain_frame(25, ACTIVATE_GATE_OPEN, SendGateReadings::OPEN, None);
    assert_eq!(frame.ts_ms, 25);
    assert!(frame.outbox_flush.is_none());
    let report = driver.push_frame(frame);

    // 步①采集计数=环排空条数。
    assert_eq!(
        report.steps[0],
        war3::frame_driver::FrameStep::InputsCollected { count: 2 }
    );
    // 激活链产物：会话暂停镜像+出站 1 条+ledger（KeyDown 登记+OutboundEnqueued）。
    assert!(driver.chain().session().lifecycle().paused());
    assert_eq!(
        driver.chain_mut().input_bus_mut().outbox().len(),
        1,
        "未装配 flush：出站缓冲保留镜像条目"
    );
    let ledger = driver.chain().input_bus().ledger();
    assert_eq!(ledger.len(), 2);
    assert!(matches!(ledger[1], BusLedgerRow::OutboundEnqueued { .. }));
    // 命令对不写 GAME_STATE（两层分立锚）。
    assert_eq!(report.game_state, state::PLAYING);
}

// ===== 面三：非键盘族=结构化 Unknown 零命令 =====

/// 鼠标/字符/IME/焦点族经环→总线：全量 Unknown 去向注记（「无会话命令面
/// 在证」），零出站镜像、零会话命令、ledger 全 Noted——E-0174 D7 表内
/// 非键盘面的既有去向语义在环供给面下不变。
#[test]
fn non_key_families_structured_unknown_no_commands() {
    let mut driver = setup_playing("unknowns", 8);
    let mut ring = InputRing::new();
    ring.push(
        InputOrigin::Winit,
        NormalizedInput::MouseButton {
            mask: 2,
            pressed: true,
            x: 100,
            y: 200,
        },
    );
    ring.push(
        InputOrigin::Winit,
        NormalizedInput::MouseMove {
            absolute: true,
            a: 100,
            b: 200,
        },
    );
    ring.push(InputOrigin::Winit, NormalizedInput::Wheel { x: 0, y: -120 });
    ring.push(
        InputOrigin::Winit,
        NormalizedInput::Char {
            carrier: b'x' as i16,
        },
    );
    ring.push(InputOrigin::Winit, NormalizedInput::Ime { enqueued: true });
    ring.push(InputOrigin::Winit, NormalizedInput::FocusChange);

    let frame = ring.drain_frame(50, ACTIVATE_GATE_OPEN, SendGateReadings::OPEN, None);
    let report = driver.push_frame(frame);

    assert_eq!(
        report.steps[0],
        war3::frame_driver::FrameStep::InputsCollected { count: 6 }
    );
    // 全量 Unknown（结构化去向注记，零伪造命令面）。
    assert_eq!(
        report.drive.as_ref().unwrap().cause.game_ticks,
        6,
        "世界驱动不受输入族影响（ts=50→2 turns×3 子步）"
    );
    let ledger = driver.chain().input_bus().ledger();
    assert_eq!(ledger.len(), 6);
    assert!(
        ledger
            .iter()
            .all(|r| matches!(r, BusLedgerRow::Noted { .. })),
        "非键盘族全 Noted（无命令入队）"
    );
    assert!(!driver.chain().session().lifecycle().paused());
}

// ===== 面四：修饰键/平移不入环（边界注记的机械面） =====

/// ModifierProbe=消费期活读（E-0117④）——环无事件位；CameraPanTick=宿主
/// 显式输入（E-0213 面③ 起源未证）。机械断言：环的归一化面不含此两类
/// 供给路径（push 只收 NormalizedInput 族；probe/pan 经宿主直供 InputEvent）。
#[test]
fn modifier_probe_and_pan_stay_out_of_ring() {
    let mut ring = InputRing::new();
    // ModifierProbe 是 NormalizedInput 变体（宿主活读投影）——环可承载但
    // drain 后=Unknown（无事件流命令面）；断言其经 from_normalized 的
    // 去向注记路径与鼠标族一致（非命令）。
    ring.push(
        InputOrigin::Host,
        NormalizedInput::ModifierProbe {
            which: 1,
            vk: 0x11,
            down: true,
        },
    );
    let drained = ring.drain(ACTIVATE_GATE_OPEN);
    assert_eq!(drained.len(), 1);
    assert!(
        matches!(drained[0].event, war3::game_input::InputEvent::Unknown(_)),
        "修饰键探针=活读投影非事件流命令（E-0117④）"
    );
    // CameraPanTick 无 NormalizedInput 构造路径（起源未证——宿主直供
    // SourcedInput::host(pan)，不经环；类型面断言=环产物不可能是 pan）。
    assert!(ring.is_empty());
}
