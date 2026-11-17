//! 刀D：命令泵→fire 接线测试（E-0210 事实②/E-0178 H3/E-0219 定谳② 消费）。
//!
//! 断言面：
//! - 泵分支全表（PUMP_ARMS 68 行）与既有 SHIM_ARMS/INLINE_ARMS 键值对合、
//!   Sync 族 ctor/dtor 列、内联 4 行标记；
//! - Game.dll 字节锚：64 shim 行体窗含 E8→读域体/E8→fire 尾、全部 fire 尾
//!   含 E8→FUN_6f30ada0（双成员 fire 终端）、Sync 族 ctor/dtor E8、内联 4 助体
//!   被泵 E8 直调、E-0178 两消费站直调位点（0x6f30919e/0x6f3091cd）、
//!   fire 带日志格式串原文；
//! - 实时门真值（e460 放行集+admit_all 前置+两强弃带+玩家域/未置位门）；
//! - 泵分发流（fire/抑制/退整包/空记录/ArrayPrep 拒/观察者双成员恒皆调）；
//! - dialog.rs 消费点观察者接线（对话框命令对消费+跨面常量对合）。

mod common;

use std::path::Path;

use common::sha256;
use war3::netcmd::{
    command_name, pump_arm, PumpMode, SuppressReason, FN_FIRE_TERMINAL, FN_PUMP, INLINE_ARMS,
    PUMP_ARMS, SHIM_ARMS, UNIT_ORDER_SUPPRESS_SET,
};
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn load_image() -> (&'static [u8], PeImage<'static>) {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(hex(&sha256(&data)), GAME_DLL_SHA256, "Game.dll 身份门");
    let leaked: &'static [u8] = Box::leak(data.into_boxed_slice());
    let image = PeImage::parse(leaked).expect("PE 解析");
    (leaked, image)
}

fn read_at(image: &PeImage<'_>, va: u32, len: usize) -> Vec<u8> {
    let rva = image
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#x} 无映射"));
    image
        .read(rva, len)
        .unwrap_or_else(|| panic!("读 {va:#x}+{len} 失败"))
        .to_vec()
}

/// 窗内是否含 `E8 rel32 → target` 直调。
fn has_call(image: &PeImage<'_>, va: u32, window: usize, target: u32) -> bool {
    let bytes = read_at(image, va, window);
    for i in 0..bytes.len().saturating_sub(5) {
        if bytes[i] == 0xE8 {
            let rel = i32::from_le_bytes(bytes[i + 1..i + 5].try_into().unwrap());
            let call_va = va.wrapping_add(i as u32);
            if call_va.wrapping_add(5).wrapping_add(rel as u32) == target {
                return true;
            }
        }
    }
    false
}

// ===== 表自洽 =====

/// 68 行 = 64 shim + 4 内联；case VA 与既有两表逐行对合；Sync 族独占
/// ctor/dtor 列；读域/fire 尾 VA 唯一；内联 4 行无读域/fire 尾列。
#[test]
fn pump_arms_table_coherence() {
    assert_eq!(PUMP_ARMS.len(), 68, "表2 68 分支");
    // 键集与 SHIM_ARMS ∪ INLINE_ARMS 一致；case_va 逐行对合。
    let mut arm_subs: Vec<u8> = PUMP_ARMS.iter().map(|a| a.subcode).collect();
    arm_subs.sort_unstable();
    let mut expect: Vec<u8> = SHIM_ARMS
        .iter()
        .chain(INLINE_ARMS.iter())
        .map(|(s, _)| *s)
        .collect();
    expect.sort_unstable();
    assert_eq!(arm_subs, expect, "泵分支键集=64 shim+4 内联");
    for (sub, shim) in SHIM_ARMS {
        let arm = pump_arm(sub).expect("shim 行必在");
        assert_eq!(arm.case_va, shim, "子码 {sub:#04x} case_va 对合");
        assert!(!arm.inline_ctor);
    }
    for (sub, assist) in INLINE_ARMS {
        let arm = pump_arm(sub).expect("内联行必在");
        assert_eq!(arm.case_va, assist, "子码 {sub:#04x} 助体对合");
        assert!(arm.inline_ctor, "内联 4 行标记");
        assert_eq!(arm.read_body_va, 0, "内联行无读域列");
        assert_eq!(arm.fire_tail_va, 0, "内联行无 fire 尾列");
        assert_eq!(arm.sync_ctor_va, 0);
        assert_eq!(arm.dtor_va, 0);
    }
    assert_eq!(
        PUMP_ARMS.iter().filter(|a| a.inline_ctor).count(),
        4,
        "内联恰 4 行"
    );
    // 类名唯一且 = CNetCommand + 命令名。
    let mut classes: Vec<&str> = PUMP_ARMS.iter().map(|a| a.class).collect();
    classes.sort_unstable();
    classes.dedup();
    assert_eq!(classes.len(), 68, "类名唯一");
    for arm in &PUMP_ARMS {
        let name = command_name(arm.subcode).expect("命令名在册");
        assert_eq!(arm.class, format!("CNetCommand{name}"));
    }
    // ctor/dtor 仅 Sync 大对象族（0x6b-0x6e），值=表2 栈ctor/dtor 列。
    let sync: Vec<(u8, u32, u32)> = PUMP_ARMS
        .iter()
        .filter(|a| a.sync_ctor_va != 0)
        .map(|a| (a.subcode, a.sync_ctor_va, a.dtor_va))
        .collect();
    assert_eq!(
        sync,
        vec![
            (0x6b, 0x6f25_0180, 0x6f20_33f0),
            (0x6c, 0x6f25_01f0, 0x6f20_3480),
            (0x6d, 0x6f25_0110, 0x6f20_3360),
            (0x6e, 0x6f25_0330, 0x6f20_35a0),
        ],
        "Sync 族 ctor/dtor 全表"
    );
    let dtor_rows: Vec<u8> = PUMP_ARMS
        .iter()
        .filter(|a| a.dtor_va != 0)
        .map(|a| a.subcode)
        .collect();
    assert_eq!(dtor_rows, vec![0x6b, 0x6c, 0x6d, 0x6e], "dtor 仅 Sync 族");
    // 读域/fire 尾 VA 唯一（64 行各一体；内联 4 行为 0）。
    let mut reads: Vec<u32> = PUMP_ARMS.iter().map(|a| a.read_body_va).collect();
    reads.sort_unstable();
    reads.dedup();
    assert_eq!(reads.len(), 65, "读域体唯一（64 体+0）");
    let mut fires: Vec<u32> = PUMP_ARMS.iter().map(|a| a.fire_tail_va).collect();
    fires.sort_unstable();
    fires.dedup();
    assert_eq!(fires.len(), 65, "fire 尾唯一（64 体+0）");
    // 查询原语：缺席子码 None。
    for absent in [0x00u8, 0x08, 0x1f, 0x6f, 0x74, 0x76, 0x86, 0xff] {
        assert!(pump_arm(absent).is_none(), "缺席 {absent:#04x} 无分支");
    }
    // 强弃带集合自洽：单位族 9 子码与 Cheat 带不相交。
    for sub in UNIT_ORDER_SUPPRESS_SET {
        assert!(!(0x20..=0x32).contains(&sub));
    }
}

// ===== Game.dll 字节锚 =====

/// 逐行锚：shim 体窗含 E8→读域体/E8→fire 尾（0x100 窗覆盖最大体 0xf0 偏移）；
/// 全部 fire 尾含 E8→FUN_6f30ada0；Sync 族 ctor/dtor E8；内联 4 助体被泵直调。
#[test]
fn pump_arm_byte_anchors() {
    let (data, image) = load_image();
    for arm in &PUMP_ARMS {
        if arm.inline_ctor {
            // 内联 4 分支：泵体（4185B）内 E8 直调助体。
            assert!(
                has_call(&image, FN_PUMP, 4200, arm.case_va),
                "内联 {:#04x} 助体 {:#x} 应被泵直调",
                arm.subcode,
                arm.case_va
            );
            continue;
        }
        assert!(
            has_call(&image, arm.case_va, 0x100, arm.read_body_va),
            "{:#04x} shim {:#x} 缺 E8→读域体 {:#x}",
            arm.subcode,
            arm.case_va,
            arm.read_body_va
        );
        assert!(
            has_call(&image, arm.case_va, 0x100, arm.fire_tail_va),
            "{:#04x} shim {:#x} 缺 E8→fire 尾 {:#x}",
            arm.subcode,
            arm.case_va,
            arm.fire_tail_va
        );
        assert!(
            has_call(&image, arm.fire_tail_va, 0x60, FN_FIRE_TERMINAL),
            "{:#04x} fire 尾 {:#x} 缺 E8→双成员 fire 终端",
            arm.subcode,
            arm.fire_tail_va
        );
        if arm.sync_ctor_va != 0 {
            assert!(
                has_call(&image, arm.case_va, 0x120, arm.sync_ctor_va),
                "{:#04x} 缺 E8→带内 ctor",
                arm.subcode
            );
            assert!(
                has_call(&image, arm.case_va, 0x120, arm.dtor_va),
                "{:#04x} 缺 E8→dtor",
                arm.subcode
            );
        }
    }
    // E-0178 H3 两消费站：泵直调位点精确锚（case 0x69/0x6a）。
    for (consume, site) in war3::dialog::NETCMD_CONSUME_CALL_SITES {
        let bytes = read_at(&image, site, 5);
        assert_eq!(bytes[0], 0xE8, "直调位点 {site:#x} 应为 E8");
        let rel = i32::from_le_bytes(bytes[1..5].try_into().unwrap());
        assert_eq!(
            site.wrapping_add(5).wrapping_add(rel as u32),
            consume,
            "直调位点 {site:#x} 目标={consume:#x}"
        );
    }
    // fire 带日志格式串原文（E-0178 H3 桥伪码字面）在档。
    let needle = war3::dialog::NETCMD_FIRE_LOG_FORMAT.as_bytes();
    assert!(
        data.windows(needle.len()).any(|w| w == needle),
        "fire 带日志格式串原文应在 Game.dll"
    );
}

// ===== 实时门真值 =====

/// e460 放行集 + admit_all 前置 + 两强弃带 + 玩家域/未置位门（泵 raw 判序）。
#[test]
fn gate_truth() {
    use war3::netcmd::{CommandPump, GateEnv};
    let gated = |env: GateEnv| CommandPump::new(PumpMode::Gated).with_gate_env(env);

    // 恒放行四码（发送者在玩家域内）。
    let p = gated(GateEnv::default());
    for sub in [0x62u8, 0x68, 0x69, 0x6a] {
        assert!(p.admit(sub, 0).is_ok(), "{sub:#04x} 恒放行");
    }
    // 惰门三码：idle=false 弃。
    for sub in [0x01u8, 0x02, 0x06] {
        assert_eq!(p.admit(sub, 0), Err(SuppressReason::RealtimeGate));
    }
    // 惰门三码：idle=true 放。
    let p = gated(GateEnv {
        idle: true,
        ..GateEnv::default()
    });
    for sub in [0x01u8, 0x02, 0x06] {
        assert!(p.admit(sub, 0).is_ok(), "{sub:#04x} 惰门放行");
    }
    // 其余子码全部丢弃（idle=true 仍弃——惰门只对三码生效）。
    for sub in [
        0x03u8, 0x05, 0x10, 0x11, 0x20, 0x2e, 0x50, 0x60, 0x6b, 0x75, 0x81, 0x84,
    ] {
        assert_eq!(
            p.admit(sub, 0),
            Err(SuppressReason::RealtimeGate),
            "{sub:#04x} 应被实时门丢弃"
        );
    }
    // admit_all 前置：全放行（随后强弃带可再弃）。
    let p = gated(GateEnv {
        admit_all: true,
        ..GateEnv::default()
    });
    for sub in [0x03u8, 0x10, 0x20, 0x6b, 0x75, 0x84] {
        assert!(p.admit(sub, 0).is_ok(), "admit_all 前置放行 {sub:#04x}");
    }
    // 单位族强弃带：{0x01,0x10..0x15,0x1d,0x1e}；带外不受影响。
    let p = gated(GateEnv {
        admit_all: true,
        unit_order_block: true,
        ..GateEnv::default()
    });
    for sub in UNIT_ORDER_SUPPRESS_SET {
        assert_eq!(p.admit(sub, 0), Err(SuppressReason::UnitOrderBand));
    }
    for sub in [0x02u8, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x62, 0x75] {
        assert!(p.admit(sub, 0).is_ok(), "带外 {sub:#04x} 不受单位族带影响");
    }
    // Cheat 带强弃：0x20..=0x32 全 19 码；带外不受影响。
    let p = gated(GateEnv {
        admit_all: true,
        cheat_block: true,
        ..GateEnv::default()
    });
    for sub in 0x20u8..=0x32 {
        assert_eq!(p.admit(sub, 0), Err(SuppressReason::CheatBand));
    }
    assert!(p.admit(0x19, 0).is_ok());
    assert!(p.admit(0x33, 0).is_ok(), "0x33 带外");
    // 玩家域门：发送者≥0x0d 恒弃（含 admit_all/恒放四码）。
    let p = gated(GateEnv {
        admit_all: true,
        ..GateEnv::default()
    });
    for sub in [0x62u8, 0x68, 0x69, 0x6a] {
        assert_eq!(p.admit(sub, 0x0d), Err(SuppressReason::SenderDomain));
        assert_eq!(p.admit(sub, 0xfe), Err(SuppressReason::SenderDomain));
        assert!(p.admit(sub, 0x0c).is_ok(), "0x0c 仍在玩家域");
    }
    // 发送者未置位（fire 尾 [obj+0x15]!=-1 门）：两模式皆不 fire。
    let pass = CommandPump::new(PumpMode::PassThrough);
    assert_eq!(pass.admit(0x69, 0xff), Err(SuppressReason::SenderUnset));
    assert_eq!(
        gated(GateEnv::default()).admit(0x62, 0xff),
        Err(SuppressReason::SenderUnset)
    );
    // PassThrough：无实时门，玩家域内全放。
    for sub in [0x01u8, 0x03, 0x10, 0x20, 0x62, 0x6b, 0x75, 0x81, 0x85] {
        assert!(pass.admit(sub, 0).is_ok(), "PassThrough 放行 {sub:#04x}");
    }
    assert_eq!(pass.mode(), PumpMode::PassThrough);
}

// ===== 泵分发流 =====

/// 记录观察者（测试用：全录+可配返回）。
#[derive(Default)]
struct Recorder {
    seen: Vec<(u8, u8)>,
    ret: bool,
}

impl war3::netcmd::NetCommandObserver for Recorder {
    fn on_net_command(&mut self, cmd: &war3::netcmd::CommandDispatch) -> bool {
        self.seen.push((cmd.subcode, cmd.sender));
        self.ret
    }
}

/// 分发流：fire/抑制/退整包/空记录/ArrayPrep 拒/双成员恒皆调。
#[test]
fn pump_record_dispatch_flow() {
    use std::cell::RefCell;
    use std::rc::Rc;
    use war3::netcmd::{
        decode_payload, CommandDispatch, CommandPump, DispatchEvent, GateEnv, ObserverSlot,
        PumpError, SharedObserver, StreamError, StreamStop, WireValue,
    };

    // 记录流：DialogButtonClick + DialogClick + ArrowKey(byte) + TargetPoint(22B
    // 勘正形，E-0250 事实G)。
    let mut stream = vec![0x69u8, 0x6a, 0x75, 0x01, 0x11];
    stream.extend_from_slice(&0u16.to_le_bytes());
    stream.extend_from_slice(&0xd0012u32.to_le_bytes());
    stream.extend_from_slice(&1.5f32.to_le_bytes());
    stream.extend_from_slice(&(-2.0f32).to_le_bytes());
    stream.extend_from_slice(&0.0f32.to_le_bytes());
    stream.extend_from_slice(&0.0f32.to_le_bytes());
    let len = stream.len() as u16;

    // PassThrough：全 fire；双成员恒皆调（A 返回 true 不截断 B——raw 体级
    // iVar1/iVar2 均求值；fire 返回 B||A）。
    let mut pump = CommandPump::new(PumpMode::PassThrough);
    let rec_b = Rc::new(RefCell::new(Recorder::default()));
    pump.observers_mut().subscribe(
        ObserverSlot::MemberA,
        Box::new(Recorder {
            ret: true,
            ..Recorder::default()
        }),
    );
    pump.observers_mut().subscribe(
        ObserverSlot::MemberB,
        Box::new(SharedObserver(Rc::clone(&rec_b))),
    );
    let probe = CommandDispatch {
        subcode: 0x01,
        name: "Pause",
        code: war3::netcmd::code(0x01),
        sender: 0,
        values: vec![],
    };
    assert!(pump.observers_mut().fire(&probe), "B||A：A=true → true");
    let out = pump.pump_record(0, len, &stream).expect("分发");
    assert_eq!(out.stop, StreamStop::Exhausted);
    assert_eq!(out.events.len(), 4);
    for (i, sub) in [0x69u8, 0x6a, 0x75, 0x11].iter().enumerate() {
        let DispatchEvent::Fired(d) = &out.events[i] else {
            panic!("PassThrough 全 fire");
        };
        assert_eq!(d.subcode, *sub);
        assert_eq!(d.code, war3::netcmd::code(*sub));
        assert_eq!(d.sender, 0);
    }
    // TargetPoint 值域透出（IEEE 逐值）。
    let DispatchEvent::Fired(target_point) = &out.events[3] else {
        unreachable!();
    };
    let expect = decode_payload(0x11, &stream[5..]).expect("解码");
    assert_eq!(target_point.values, expect);
    assert_eq!(target_point.values.len(), 6, "勘正形六域");
    assert_eq!(
        rec_b.borrow().seen,
        vec![(0x01, 0), (0x69, 0), (0x6a, 0), (0x75, 0), (0x11, 0)],
        "成员 B 恒皆调（探针 1+分发 4）"
    );

    // Gated：恒放行对 fire，其余抑制（RealtimeGate）；事件仍按流序全录。
    let mut pump = CommandPump::new(PumpMode::Gated);
    let rec_b = Rc::new(RefCell::new(Recorder::default()));
    pump.observers_mut().subscribe(
        ObserverSlot::MemberB,
        Box::new(SharedObserver(Rc::clone(&rec_b))),
    );
    let out = pump.pump_record(0, len, &stream).expect("分发");
    assert!(matches!(out.events[0], DispatchEvent::Fired(_)));
    assert!(matches!(out.events[1], DispatchEvent::Fired(_)));
    assert_eq!(
        out.events[2],
        DispatchEvent::Suppressed {
            subcode: 0x75,
            name: "ArrowKey",
            reason: SuppressReason::RealtimeGate,
        }
    );
    assert!(matches!(
        out.events[3],
        DispatchEvent::Suppressed {
            reason: SuppressReason::RealtimeGate,
            ..
        }
    ));
    assert_eq!(
        rec_b.borrow().seen,
        vec![(0x69, 0), (0x6a, 0)],
        "只收放行对"
    );

    // 惰门：idle=true 时 Pause 放行（fire 带 sender 透传）、idle=false 抑制。
    let mut pump = CommandPump::new(PumpMode::Gated);
    pump.set_gate_env(GateEnv {
        idle: true,
        ..GateEnv::default()
    });
    let out = pump.pump_record(3, 1, &[0x01]).expect("分发");
    assert!(matches!(out.events[0], DispatchEvent::Fired(ref d) if d.sender == 3));
    let mut pump = CommandPump::new(PumpMode::Gated);
    let out = pump.pump_record(3, 1, &[0x01]).expect("分发");
    assert!(matches!(
        out.events[0],
        DispatchEvent::Suppressed {
            reason: SuppressReason::RealtimeGate,
            ..
        }
    ));

    // 缺席子码退整包：前缀派发、DefaultExit 止（0x01/0x02 零载荷，0x08 缺席）。
    let out = pump.pump_record(0, 3, &[0x01, 0x02, 0x08]).expect("分发");
    assert_eq!(out.stop, StreamStop::DefaultExit(0x08));
    assert_eq!(out.events.len(), 2, "前缀两事件");
    assert!(out.events.iter().all(|e| matches!(
        e,
        DispatchEvent::Suppressed {
            reason: SuppressReason::RealtimeGate,
            ..
        }
    )));

    // len==0：引擎 local_95c 门=空结果（非错误）。
    let out = pump.pump_record(0, 0, &[]).expect("空记录非错误");
    assert_eq!(out.stop, StreamStop::Exhausted);
    assert!(out.events.is_empty());

    // 发送者==-1：fire 尾门，全抑制（PassThrough 亦然）。
    let mut pump = CommandPump::new(PumpMode::PassThrough);
    let out = pump.pump_record(0xff, len, &stream).expect("分发");
    assert_eq!(out.events.len(), 4);
    assert!(out.events.iter().all(|e| matches!(
        e,
        DispatchEvent::Suppressed {
            reason: SuppressReason::SenderUnset,
            ..
        }
    )));

    // ArrayPrep 变长族：流层显式拒（未证不猜）。
    assert_eq!(
        pump.pump_record(0, 3, &[0x16, 1, 2]),
        Err(PumpError::Stream(StreamError::ArrayPrepUnsupported(0x16)))
    );
    // 载荷截断：流层 Overrun。
    assert!(matches!(
        pump.pump_record(0, 3, &[0x11, 1, 2]),
        Err(PumpError::Stream(StreamError::Overrun { .. }))
    ));
    // 零载荷命令（Pause）单字节流端到端。
    let out = pump.pump_record(1, 1, &[0x01]).expect("分发");
    let DispatchEvent::Fired(d) = &out.events[0] else {
        panic!("PassThrough Pause 放行");
    };
    assert_eq!(d.values, Vec::<WireValue>::new());
}

// ===== dialog.rs 消费点观察者接线 =====

/// 对话框观察者：命令对消费面 + 跨面常量对合 + 接线后泵侧端到端。
#[test]
fn dialog_observer_wiring() {
    use war3::dialog::{wire_dialog_observer, DialogClickEvent, DialogNetObserver};
    use war3::netcmd::{CommandPump, DispatchEvent, ObserverSlot, PumpMode, StreamStop};

    // 跨面对合：消费点常量 == 泵分支行 0x69/0x6a。
    for (consume, read) in war3::dialog::NETCMD_CONSUME_READ_BODIES {
        let sub = if consume == 0x6f2f_a030 { 0x69 } else { 0x6a };
        let arm = pump_arm(sub).expect("对话框对在分支表");
        assert_eq!(arm.case_va, consume);
        assert_eq!(arm.read_body_va, read);
    }
    for (consume, fire) in war3::dialog::NETCMD_CONSUME_FIRE_TAILS {
        let sub = if consume == 0x6f2f_a030 { 0x69 } else { 0x6a };
        let arm = pump_arm(sub).expect("对话框对在分支表");
        assert_eq!(arm.fire_tail_va, fire);
    }

    // 接线：成员 A 位=对话框观察者；Gated 下泵对话框命令对+ArrowKey。
    let mut pump = CommandPump::new(PumpMode::Gated);
    let shared = wire_dialog_observer(&mut pump);
    assert!(pump.observers_mut().is_subscribed(ObserverSlot::MemberA));
    let stream = [0x6au8, 0x69, 0x75, 0x02];
    let out = pump.pump_record(5, 4, &stream).expect("分发");
    assert_eq!(out.stop, StreamStop::Exhausted);
    // 事件面：命令对 fire、ArrowKey 抑制。
    assert!(matches!(out.events[0], DispatchEvent::Fired(_)));
    assert!(matches!(out.events[1], DispatchEvent::Fired(_)));
    assert!(matches!(
        out.events[2],
        DispatchEvent::Suppressed {
            reason: SuppressReason::RealtimeGate,
            ..
        }
    ));
    // 观察者面：只收命令对，发送者透传。
    assert_eq!(
        shared.borrow().clicks(),
        &[
            DialogClickEvent {
                subcode: 0x6a,
                sender: 5
            },
            DialogClickEvent {
                subcode: 0x69,
                sender: 5
            },
        ]
    );
    // 空观察者直测：非命令对不收（返回 false）。
    let mut direct = DialogNetObserver::new();
    let other = war3::netcmd::CommandDispatch {
        subcode: 0x75,
        name: "ArrowKey",
        code: war3::netcmd::code(0x75),
        sender: 1,
        values: vec![war3::netcmd::WireValue::Byte(2)],
    };
    assert!(!war3::netcmd::NetCommandObserver::on_net_command(
        &mut direct,
        &other
    ));
    assert!(direct.clicks().is_empty());
}
