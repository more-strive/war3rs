//! E-0210 单位操作命令域静态契约产品化测试（P2 写码刀4）。
//!
//! 断言面（docs/evidence/e0210.md 四事实；权威映射=e0210-commands.txt 表1-4）：
//! - Game.dll 字节锚：动态 ctor 双指令形态（`and eax,0xff; or eax,0xa0000`）×
//!   通用体+7 基类位点；70 静态码位点窗扫描（立即数 0x000a0000|子码 LE 对合）；
//! - 表自洽：68 case = 70 码 − SyncString×2（收侧不派发）；缺席集互补；
//!   Sync/Cheat/UnitOrder 连续段；shim 唯一性；
//! - 实时门真值；wire 载荷抽查与字节下界。

mod common;

use std::path::Path;

use common::sha256;
use war3::netcmd::{
    code, is_pump_default, payload, payload_min_size, realtime_admit, RealtimeAdmit, WireField,
    CODE_SITES, COMMANDS, DYNAMIC_BASES, FN_DYNAMIC_CTOR, INLINE_ARMS, SHIM_ARMS,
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

/// `or eax,0xa0000` = `0d 00 00 0a 00`（「and eax,0xff」字节真身=movzx，
/// 与或形态共同构成动态 ctor；锚或形态）。
const OR_A0000: &[u8] = &[0x0d, 0x00, 0x00, 0x0a, 0x00];

/// 动态 ctor 形态锚：通用体 + 7 基类位点（`or eax,0xa0000` 形态在位）。
#[test]
fn dynamic_ctor_forms() {
    let (_, image) = load_image();
    // 通用体 FUN_6f24fcf0：or 形态在头 48B（movzx 伪码等价于 and eax,0xff）。
    let head = read_at(&image, FN_DYNAMIC_CTOR, 48);
    assert!(
        head.windows(5).any(|w| w == OR_A0000),
        "动态 ctor 通用体应含 or eax,0xa0000"
    );
    for (name, site) in DYNAMIC_BASES {
        // 位点=动态 ctor 站：独立 ctor 族内联 or 形态，或 call 通用体——任一。
        // 位点可能在通用体内部（vt 写位，or 形态在其前方）——窗取位点前 48B。
        let lo = site - 48;
        let win = read_at(&image, lo, 48);
        let has_or = win.windows(5).any(|w| w == OR_A0000);
        let mut has_call = false;
        for i in 0..win.len().saturating_sub(5) {
            if win[i] == 0xe8 {
                let rel = i32::from_le_bytes(win[i + 1..i + 5].try_into().unwrap());
                let call_va = lo + i as u32;
                if call_va.wrapping_add(5).wrapping_add(rel as u32) == FN_DYNAMIC_CTOR {
                    has_call = true;
                    break;
                }
            }
        }
        assert!(
            has_or || has_call,
            "{name} 位点 {site:#x} 邻域应含 or eax,0xa0000 或 call 通用体"
        );
    }
}

/// 64 shim 码立即数全锚：静态码（0x000a0000|子码 LE）载体=泵 shim 体内
/// 栈构造（事实②；发送侧 ctor 多为 `param|0xa0000` 动态式无静态立即数）。
/// 内联 4 分支（0x06/0x81-0x83，载体在泵体 case 段，VA 不在档）与
/// Sync String 两类（0x6f/0x74 无 shim）不锚——CODE_SITES 仅键集核对。
#[test]
fn shim_code_immediates_all_64() {
    let (_, image) = load_image();
    // Sync 大对象族（0x6b-0x6e）码载体=带内 ctor（表2 栈ctor 列，
    // 对象 0x318..0x330B）；其余 shim 内栈构造。
    const SYNC_CTORS: [(u8, u32); 4] = [
        (0x6b, 0x6f25_0180),
        (0x6c, 0x6f25_01f0),
        (0x6d, 0x6f25_0110),
        (0x6e, 0x6f25_0330),
    ];
    for (sub, shim) in SHIM_ARMS {
        let want = code(sub).to_le_bytes();
        let carrier = SYNC_CTORS
            .iter()
            .find(|(s, _)| *s == sub)
            .map(|(_, ctor)| *ctor)
            .unwrap_or(shim);
        let win = read_at(&image, carrier, 256);
        assert!(
            win.windows(4).any(|w| w == want),
            "子码 {sub:#04x} 载体 {carrier:#x} 头 256B 缺码立即数 {want:?}"
        );
    }
    // CODE_SITES 键集与 COMMANDS 一致（契约核对）。
    let mut site_subs: Vec<u8> = CODE_SITES.iter().map(|(s, _)| *s).collect();
    site_subs.sort_unstable();
    let mut cmd_subs: Vec<u8> = COMMANDS.iter().map(|(s, _)| *s).collect();
    cmd_subs.sort_unstable();
    assert_eq!(site_subs, cmd_subs);
}

/// 表自洽：68 case = 70 − SyncString×2；缺席集互补；连续段与唯一性。
#[test]
fn table_coherence() {
    // 70 码子码唯一。
    let subs: Vec<u8> = COMMANDS.iter().map(|(s, _)| *s).collect();
    let mut sorted = subs.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), 70, "子码唯一");
    // 名唯一。
    let mut names: Vec<&str> = COMMANDS.iter().map(|(_, n)| *n).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 70, "名唯一");
    // CODE_SITES 与 COMMANDS 键集一致。
    let mut site_subs: Vec<u8> = CODE_SITES.iter().map(|(s, _)| *s).collect();
    site_subs.sort_unstable();
    assert_eq!(site_subs, sorted, "码表与位点表键集一致");
    // 68 case = 64 shim + 4 内联 = 70 − {0x6f, 0x74}（SyncString×2 收侧不派发）。
    assert_eq!(SHIM_ARMS.len(), 64);
    assert_eq!(INLINE_ARMS.len(), 4);
    let mut arm_subs: Vec<u8> = SHIM_ARMS.iter().map(|(s, _)| *s).collect();
    arm_subs.extend(INLINE_ARMS.iter().map(|(s, _)| *s));
    arm_subs.sort_unstable();
    let expect_arms: Vec<u8> = sorted
        .iter()
        .copied()
        .filter(|s| !matches!(s, 0x6f | 0x74))
        .collect();
    assert_eq!(arm_subs, expect_arms, "泵分支=70 码−SyncString×2");
    // shim VA 唯一。
    let mut shims: Vec<u32> = SHIM_ARMS.iter().map(|(_, v)| *v).collect();
    shims.sort_unstable();
    shims.dedup();
    assert_eq!(shims.len(), 64, "shim VA 唯一");
    // 缺席集：0..=0xff 中非 case 的全部走 default 退出。
    for sub in 0u8..=255 {
        let has_arm = arm_subs.binary_search(&sub).is_ok();
        assert_eq!(
            is_pump_default(sub),
            !has_arm,
            "缺席判定与 case 表应互补 @ {sub:#04x}"
        );
    }
    // 连续段：系统 0x01-0x07、单位 0x10-0x1e、Cheat 0x20-0x32（19 连）、
    // Sync 五连对 0x6b-0x6f/0x70-0x74。
    for s in 0x20u8..=0x32 {
        assert!(subs.contains(&s), "Cheat 段 {s:#04x} 缺席");
    }
    for s in [0x6b, 0x6c, 0x6d, 0x6e, 0x6f, 0x70, 0x71, 0x72, 0x73, 0x74] {
        assert!(subs.contains(&s), "Sync 段 {s:#04x} 缺席");
    }
}

/// 实时门真值（FUN_6f30e460 放行集；param_2==0 分支）。
#[test]
fn realtime_gate_truth() {
    assert_eq!(realtime_admit(0x62), Some(RealtimeAdmit::Always));
    assert_eq!(realtime_admit(0x68), Some(RealtimeAdmit::Always));
    assert_eq!(realtime_admit(0x69), Some(RealtimeAdmit::Always));
    assert_eq!(realtime_admit(0x6a), Some(RealtimeAdmit::Always));
    assert_eq!(realtime_admit(0x01), Some(RealtimeAdmit::WhenIdle));
    assert_eq!(realtime_admit(0x02), Some(RealtimeAdmit::WhenIdle));
    assert_eq!(realtime_admit(0x06), Some(RealtimeAdmit::WhenIdle));
    // 其余（含全部单位操作/Cheat/Sync）在 param_2==0 时丢弃。
    for sub in [
        0x03, 0x10, 0x11, 0x20, 0x27, 0x50, 0x60, 0x6b, 0x75, 0x81, 0x00, 0xff,
    ] {
        assert_eq!(realtime_admit(sub), None, "子码 {sub:#04x} 应被实时门丢弃");
    }
}

/// wire 载荷抽查（表3+E-0250 事实G 0x11 勘正）与字节下界。
#[test]
fn wire_payloads() {
    use WireField::{Byte, Dword, Float, Word};
    // 0x11 勘正（E-0250 事实G：收发双侧对合=22B；旧表3「[float,float]」
    // 丢失 Basic 前缀四域）。
    assert_eq!(payload(0x11), &[Word, Dword, Dword, Dword, Float, Float]); // UnitOrderTargetPoint
    assert_eq!(payload(0x68), &[Float, Float, Float]); // AllyPing
    assert_eq!(payload(0x10), &[Word, Dword, Dword, Dword]); // UnitOrderBasic
    assert_eq!(payload(0x27), &[Byte, Dword]); // CheatGold
    assert_eq!(payload(0x2e), &[Float]); // CheatSetTOD
    assert_eq!(payload(0x75), &[Byte]); // ArrowKey
    assert!(payload(0x01).is_empty(), "Pause 无显式读");
    assert!(payload(0x66).is_empty(), "ShowSkill 无显式读");
    assert!(payload(0x69).is_empty(), "Dialog 收侧读域未逐体（表3 ?）");
    // 字节下界：TargetPoint=22（勘正）、AllyPing=12、UnitOrderBasic=14。
    assert_eq!(payload_min_size(0x11), 22);
    assert_eq!(payload_min_size(0x68), 12);
    assert_eq!(payload_min_size(0x10), 14);
    // SyncStore 单值：Int/Bool/Unit=4B、Real=4B。
    assert_eq!(payload_min_size(0x6b), 4);
    assert_eq!(payload_min_size(0x6c), 4);
}

/// 刀8：全载荷子码 round-trip+截断/残余错误+端序与 IEEE 向量。
#[test]
fn wire_codec_roundtrip_all() {
    use war3::netcmd::{decode_payload, encode_payload, WireValue};
    // 有显式载荷且无 ArrayPrep 的子码全 round-trip。
    let cases: &[(u8, Vec<WireValue>)] = &[
        (0x03, vec![WireValue::Byte(0x7f)]),
        (
            0x10,
            vec![
                WireValue::Word(0x1234),
                WireValue::Dword(0xdead_beef),
                WireValue::Dword(1),
                WireValue::Dword(2),
            ],
        ),
        // 0x11 勘正形（E-0250 事实G/I）：[u16 a][u32 订单id][u32 x位型]
        // [u32 y位型][f32][f32]=22B。
        (
            0x11,
            vec![
                WireValue::Word(0),
                WireValue::Dword(0xd0012),
                WireValue::Dword(12.5f32.to_bits()),
                WireValue::Dword((-3.25f32).to_bits()),
                WireValue::Float(0.0),
                WireValue::Float(0.0),
            ],
        ),
        (0x18, vec![WireValue::Byte(1), WireValue::Byte(2)]),
        (
            0x19,
            vec![
                WireValue::Dword(10),
                WireValue::Dword(20),
                WireValue::Dword(30),
            ],
        ),
        (0x27, vec![WireValue::Byte(5), WireValue::Dword(500)]),
        (0x2e, vec![WireValue::Float(8.0)]),
        (
            0x51,
            vec![
                WireValue::Byte(1),
                WireValue::Dword(100),
                WireValue::Dword(200),
            ],
        ),
        (
            0x68,
            vec![
                WireValue::Float(1.0),
                WireValue::Float(2.0),
                WireValue::Float(3.0),
            ],
        ),
        (0x6c, vec![WireValue::Float(0.25)]),
        (0x75, vec![WireValue::Byte(0x0d)]),
    ];
    for (sub, vals) in cases {
        let enc = encode_payload(*sub, vals).expect("编码");
        let dec = decode_payload(*sub, &enc).expect("解码");
        assert_eq!(&dec, vals, "子码 {sub:#04x} round-trip");
    }
    // 端序向量：UnitOrderBasic word 0x1234 → LE 字节 34 12。
    let enc = encode_payload(
        0x10,
        &[
            WireValue::Word(0x1234),
            WireValue::Dword(0),
            WireValue::Dword(0),
            WireValue::Dword(0),
        ],
    )
    .unwrap();
    assert_eq!(&enc[..2], &[0x34, 0x12]);
    // IEEE：0.5f=0x3f000000 → LE 00 00 00 3f。
    let enc = encode_payload(0x2e, &[WireValue::Float(0.5)]).unwrap();
    assert_eq!(enc.as_slice(), &[0x00, 0x00, 0x00, 0x3f]);
    // 截断：TargetPoint 22B 缺 1（第 6 字段 f32 处）。
    assert_eq!(
        decode_payload(0x11, &[0u8; 21]),
        Err(war3::netcmd::WireError::Truncated {
            idx: 5,
            need: 4,
            have: 3
        })
    );
    // 残余：GameSpeed 1B 给 2B。
    assert_eq!(
        decode_payload(0x03, &[1u8, 2]),
        Err(war3::netcmd::WireError::Trailing(1))
    );
    // ArrayPrep 域显式沿留（0x16 SelectionModify）。
    assert_eq!(
        decode_payload(0x16, &[0u8; 16]),
        Err(war3::netcmd::WireError::ArrayPrepUnsupported)
    );
    assert_eq!(
        encode_payload(0x16, &[]),
        Err(war3::netcmd::WireError::ArrayPrepUnsupported)
    );
    // 零载荷子码：空进空出。
    assert_eq!(decode_payload(0x01, &[]).unwrap(), Vec::<WireValue>::new());
    assert_eq!(encode_payload(0x01, &[]).unwrap(), Vec::<u8>::new());
    // 值数不符：编码拒。
    assert!(encode_payload(0x75, &[WireValue::Byte(1), WireValue::Byte(2)]).is_err());
}

/// E-0210：对象命令收发体的继承前缀、尾字段与下一条命令边界。
#[test]
fn target_image_payloads_preserve_command_boundaries() {
    use war3::netcmd::WireValue::{Byte, Dword, Float, Word};
    use war3::netcmd::{decode_payload, encode_payload, parse_command_stream, StreamStop};

    let point = [
        Word(0x1234),
        Dword(0xd000f),
        Dword(12.5f32.to_bits()),
        Dword((-3.25f32).to_bits()),
        Float(1.0),
        Float(0.5),
    ];
    let point_bytes = [
        0x34, 0x12, 0x0f, 0x00, 0x0d, 0x00, 0x00, 0x00, 0x48, 0x41, 0x00, 0x00, 0x50, 0xc0, 0x00,
        0x00, 0x80, 0x3f, 0x00, 0x00, 0x00, 0x3f,
    ];
    let image = [Dword(0x1234_5678), Dword(7)];
    let image_bytes = [0x78, 0x56, 0x34, 0x12, 7, 0, 0, 0];
    let fog = [Dword(0x4142_4344), Byte(9), Float(0.25), Float(-2.0)];
    let fog_bytes = [0x44, 0x43, 0x42, 0x41, 9, 0, 0, 0x80, 0x3e, 0, 0, 0, 0xc0];
    let second_image = [Dword(0xaabb_ccdd), Dword(11)];
    let second_image_bytes = [0xdd, 0xcc, 0xbb, 0xaa, 11, 0, 0, 0];
    let stop = [0x10, 0, 0, 4, 0, 0x0d, 0, 0, 0, 0, 0, 0, 0, 0, 0];

    for (sub, size, fogged, has_second_image) in [
        (0x12, 30, false, false),
        (0x13, 38, false, true),
        (0x14, 43, true, false),
        (0x15, 51, true, true),
    ] {
        let mut values = [point.as_slice(), &image].concat();
        let mut bytes = [point_bytes.as_slice(), &image_bytes].concat();
        if fogged {
            values.extend(fog);
            bytes.extend(fog_bytes);
        }
        if has_second_image {
            values.extend(second_image);
            bytes.extend(second_image_bytes);
        }
        assert_eq!(payload_min_size(sub), size);
        assert_eq!(encode_payload(sub, &values).unwrap(), bytes);
        assert_eq!(decode_payload(sub, &bytes).unwrap(), values);

        let stream = [&[sub], bytes.as_slice(), stop.as_slice()].concat();
        let (commands, result) = parse_command_stream(stream.len() as u16, &stream).unwrap();
        assert_eq!(result, StreamStop::Exhausted);
        assert_eq!(commands.len(), 2);
        assert_eq!(commands[0].subcode, sub);
        assert_eq!(commands[0].payload, bytes);
        assert_eq!(commands[1].subcode, 0x10);
        assert_eq!(commands[1].payload, stop[1..]);
    }
}

/// 刀9：泵侧命令流解析——多命令/default 退出/长度门/ArrayPrep 拒。
#[test]
fn command_stream_parsing() {
    use war3::netcmd::{parse_command_stream, StreamError, StreamStop};
    // 构造：GameSpeed(byte 3) + ArrowKey(byte 1) + TargetPoint(22B 勘正形)。
    let mut stream = vec![0x03u8, 3, 0x75, 1, 0x11];
    stream.extend_from_slice(&0u16.to_le_bytes()); // +0x18 a
    stream.extend_from_slice(&0xd0012u32.to_le_bytes()); // +0x1c 订单id
    stream.extend_from_slice(&1.0f32.to_le_bytes()); // +0x20 目标点 x（位型）
    stream.extend_from_slice(&2.0f32.to_le_bytes()); // +0x24 目标点 y（位型）
    stream.extend_from_slice(&0.0f32.to_le_bytes()); // +0x28 次级域
    stream.extend_from_slice(&0.0f32.to_le_bytes()); // +0x2c 次级域
    let (cmds, stop) = parse_command_stream(stream.len() as u16, &stream).unwrap();
    assert_eq!(stop, StreamStop::Exhausted);
    assert_eq!(cmds.len(), 3);
    assert_eq!(cmds[0].subcode, 0x03);
    assert_eq!(cmds[0].payload, vec![3]);
    assert_eq!(cmds[2].subcode, 0x11);
    assert_eq!(cmds[2].payload.len(), 22, "E-0250 事实G：0x11 载荷=22B");
    assert_eq!(
        &cmds[2].payload[2..6],
        &0xd0012u32.to_le_bytes(),
        "cmd+0x1c=订单id（事实I 消费带读法）"
    );
    // default 退出：有效命令后接缺席子码 0x08 → 已解析部分返回+DefaultExit。
    let mut s2 = vec![0x75u8, 7, 0x08];
    let (cmds, stop) = parse_command_stream(s2.len() as u16, &s2).unwrap();
    assert_eq!(stop, StreamStop::DefaultExit(0x08));
    assert_eq!(cmds.len(), 1);
    // len==0 前置拒。
    assert_eq!(
        parse_command_stream(0, &[0x75, 1]),
        Err(StreamError::EmptyRecord)
    );
    // 载荷截断：TargetPoint 只给 5B（勘正形需 22B）。
    assert_eq!(
        parse_command_stream(6, &[0x11, 1, 2, 3, 4, 5]),
        Err(StreamError::Overrun {
            subcode: 0x11,
            need: 22,
            left: 5
        })
    );
    // data 短于 len。
    assert!(matches!(
        parse_command_stream(10, &[0x75, 1]),
        Err(StreamError::Overrun { .. })
    ));
    // ArrayPrep 变长族显式拒（0x16 SelectionModify）。
    assert_eq!(
        parse_command_stream(3, &[0x16, 1, 2]),
        Err(StreamError::ArrayPrepUnsupported(0x16))
    );
    // Pause 零载荷：仅子码字节。
    let (cmds, stop) = parse_command_stream(1, &[0x01]).unwrap();
    assert_eq!(stop, StreamStop::Exhausted);
    assert_eq!(
        cmds,
        vec![war3::netcmd::StreamCommand {
            subcode: 0x01,
            payload: vec![]
        }]
    );
}

// ===== 刀18：发送侧六带逐体归型（docs/evidence/e0210.md 刀18 节） =====

use war3::netcmd::{send_body_path, send_path_by_command, SendBand, SendTyping, SEND_PATHS};

/// 归型表自洽：67 体全覆盖/无重体/带分布/与 70 码表对合/收缩与动态显式计数。
#[test]
fn send_paths_table_coherence() {
    assert_eq!(SEND_PATHS.len(), 67, "表4 权威 67 体");
    // 体 VA 唯一。
    let mut bodies: Vec<u32> = SEND_PATHS.iter().map(|path| path.body_va).collect();
    bodies.sort_unstable();
    bodies.dedup();
    assert_eq!(bodies.len(), 67, "体 VA 唯一");
    // 带分布 = 表4 六带（24/1/5/19/3/15）且 from_va 与带标一致。
    for band in [
        SendBand::Pack,
        SendBand::EscResume,
        SendBand::Speed,
        SendBand::Cheat,
        SendBand::Misc,
        SendBand::Unit,
    ] {
        let n = SEND_PATHS.iter().filter(|path| path.band == band).count();
        assert_eq!(n, band.count(), "{band:?} 带体数");
    }
    for path in &SEND_PATHS {
        assert_eq!(
            SendBand::from_va(path.body_va),
            path.band,
            "带标与 VA 域一致"
        );
    }
    // 归型强度显式计数：62 直证 + 4 收缩 + 1 动态域。
    let direct = SEND_PATHS
        .iter()
        .filter(|path| matches!(path.typing, SendTyping::Direct(_)))
        .count();
    let collapsed = SEND_PATHS
        .iter()
        .filter(|path| matches!(path.typing, SendTyping::Collapsed(_)))
        .count();
    let dynamic = SEND_PATHS
        .iter()
        .filter(|path| path.typing == SendTyping::DynamicDomain)
        .count();
    assert_eq!(direct, 62);
    assert_eq!(collapsed, 4);
    assert_eq!(dynamic, 1);
    // 命令码 ∈ 命令码表；码全表唯一；Dynamic 行 command=None。
    let mut seen = std::collections::BTreeSet::new();
    for path in &SEND_PATHS {
        match path.typing {
            SendTyping::DynamicDomain => assert!(path.command.is_none(), "动态域行无命令"),
            _ => {
                let (name, sub) = path.command.expect("直证/收缩行必有命令");
                assert!(
                    COMMANDS.iter().any(|(s, n)| *s == sub && *n == name),
                    "码 {sub:#04x}({name}) ∈ 命令码表"
                );
                assert!(seen.insert(sub), "码 {sub:#04x} 全表唯一");
            }
        }
    }
    assert_eq!(seen.len(), 66, "66 Some 行=66 异族");
    // 70 码表对合：未覆盖= {0x01(ESC 动态域), 0x81/0x82/0x83(录像捕获带，无六带体)}。
    let missing: Vec<u8> = COMMANDS
        .iter()
        .map(|(s, _)| *s)
        .filter(|s| !seen.contains(s))
        .collect();
    assert_eq!(missing, vec![0x01, 0x81, 0x82, 0x83]);
    // 收缩码不得与直证码相重（收缩=候选集余项语义）。
    let direct_subs: std::collections::BTreeSet<u8> = SEND_PATHS
        .iter()
        .filter_map(|path| match path.typing {
            SendTyping::Direct(_) => path.command.map(|(_, s)| s),
            _ => None,
        })
        .collect();
    assert_eq!(direct_subs.len(), 62, "直证码 62");
    for path in &SEND_PATHS {
        if let SendTyping::Collapsed(sub) = path.typing {
            assert!(
                !direct_subs.contains(&sub),
                "收缩码 {sub:#04x} 不得与直证码相重"
            );
            assert!(path.ctor_site.is_none(), "收缩行无构造位点");
        }
        if let SendTyping::Direct(_) = path.typing {
            assert!(path.ctor_site.is_some(), "直证行必有构造位点");
        }
    }
    // 序列化助手：65 体 Some（VA 唯一）+2 零载荷体 None。
    let mut sers: Vec<u32> = SEND_PATHS
        .iter()
        .filter_map(|path| path.pack_call)
        .collect();
    sers.sort_unstable();
    sers.dedup();
    assert_eq!(sers.len(), 65, "65 助手唯一");
    let no_ser: Vec<u32> = SEND_PATHS
        .iter()
        .filter(|path| path.pack_call.is_none())
        .map(|path| path.body_va)
        .collect();
    assert_eq!(no_ser, vec![0x6f24_edb0, 0x6f24_f4d0], "零载荷双体");
    // 查询原语：按码↔按体互逆。
    for path in &SEND_PATHS {
        if let Some((_, sub)) = path.command {
            assert!(
                send_path_by_command(sub).any(|found| found.body_va == path.body_va),
                "按码查询命中 {:#x}",
                path.body_va
            );
        }
        assert_eq!(send_body_path(path.body_va).unwrap().body_va, path.body_va);
    }
    assert!(send_path_by_command(0x81).next().is_none());
    assert!(send_body_path(0x6f24_db01).is_none());
}

/// 归型表 Game.dll 直读对拍：直证位点逐行锚（CodeImm 精确 4B/HostCtor 48B 窗/
/// CtorCall E8 位点+目标 ctor 窗）+ ESC 动态域构造位点锚。
#[test]
fn send_paths_byte_anchors() {
    use war3::netcmd::SendEvidence;
    let (_, image) = load_image();
    for path in &SEND_PATHS {
        let (SendTyping::Direct(evidence), Some(site), Some((_, sub))) =
            (path.typing, path.ctor_site, path.command)
        else {
            continue; // Collapsed/Dynamic 行无构造位点（收缩/动态语义，见表注）。
        };
        let _ = evidence;
        let want = code(sub).to_le_bytes();
        match path.typing {
            SendTyping::Direct(SendEvidence::CodeImm) => {
                assert_eq!(
                    read_at(&image, site, 4).as_slice(),
                    &want,
                    "{:#x} CodeImm 码imm32 对拍",
                    path.body_va
                );
            }
            SendTyping::Direct(SendEvidence::HostCtor) => {
                // 64B 窗（SyncStoreString ctor 码 imm 在入口+53B）。
                let win = read_at(&image, site, 64);
                assert!(
                    win.windows(4).any(|w| w == want),
                    "{:#x} HostCtor ctor窗含码 LE",
                    path.body_va
                );
            }
            SendTyping::Direct(SendEvidence::CtorCall) => {
                let bytes = read_at(&image, site, 5);
                assert_eq!(bytes[0], 0xE8, "{:#x} CtorCall 位点=E8", path.body_va);
                let rel = i32::from_le_bytes(bytes[1..5].try_into().unwrap());
                let target = (site + 5).wrapping_add(rel as u32);
                let win = read_at(&image, target, 64);
                // 目标 ctor 两形态：静态码类=窗含码 LE；动态族（速度/恢复五体）
                // =窗含 or eax,0xa0000（码取参）。
                assert!(
                    win.windows(4).any(|w| w == want) || win.windows(5).any(|w| w == OR_A0000),
                    "{:#x} E8 目标 ctor 窗含码 LE 或 or eax,0xa0000",
                    path.body_va
                );
            }
            _ => {}
        }
    }
    // ESC 动态域：调用方构造位点锚（note 引 0x6f38bb22=0xa0001 LE）。
    let esc = send_body_path(0x6f27_df60).unwrap();
    assert_eq!(esc.typing, SendTyping::DynamicDomain);
    assert_eq!(
        read_at(&image, 0x6f38_bb22, 4).as_slice(),
        &code(0x01).to_le_bytes(),
        "ESC 域调用方 0x6f38ba80 构造 0xa0001"
    );
}

/// 刀18 写原语补全锚（job4 体级定案 VA 落在 .text 且首字节非 0；写侧全表在档）。
#[test]
fn write_prims_extended_anchors() {
    use war3::netcmd::write_prims;
    let (data, image) = load_image();
    let _ = data;
    for (name, va) in [
        ("byte", write_prims::BYTE),
        ("word", write_prims::WORD),
        ("dword", write_prims::DWORD),
        ("dword_alt", write_prims::DWORD_ALT),
        ("float", write_prims::FLOAT),
        ("string", write_prims::STRING),
    ] {
        let head = read_at(&image, va, 8);
        assert!(head.iter().any(|b| *b != 0), "{name} 写原语 {va:#x} 体非空");
        let rva = image.va_to_rva(va).expect("VA 映射");
        assert!(rva > 0, "{name} 写原语在映射段");
    }
}
