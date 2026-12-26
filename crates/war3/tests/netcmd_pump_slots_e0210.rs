//! 刀F4：命令泵按槽位语义校准+记录表/封锁位/装填方静态表测试
//! （E-0210 刀G 增补消费——docs/evidence/e0210.md「增补（2026-11-13 取证班
//! 刀G）」节：未决①②④收口、未决⑤收窄）。
//!
//! 断言面：
//! - PumpMode 槽位承载：for_slot/slot/is_gated_band 映射（Gated≡Slot(0)、
//!   PassThrough≡非零槽）；admit 判序不变下两形态按槽值归并（Gated vs
//!   Slot(0)、PassThrough vs Slot(n≠0) 判定逐点对合）；
//! - PUMP_ARMS 68 行不变 + SyncString 两码缺席（主泵/第二泵）+ 互补生成式
//!   （68=70−2）；
//! - 记录 +0x36 编解码（(netId−1)|0x80）+ 注销双数组语义 + 记录字段布局
//!   常量表（FUN_6f306e60 装填序）；
//! - 哈希装填方静态表（四装填现场/桶式偏移/三消费体）+ 0x2a8 封锁许可位；
//! - 回合计量契约（fold_step/入口门/驱动对/GameStart 自动启动门/槽归一/
//!   录像捕获带）+ default=静默记录边界重同步常量；
//! - Game.dll 字节锚：SyncString imm 位点（全库唯一/双）+全文件计数对拍、
//!   四装填现场 E8→FUN_6f306e60、FUN_6f249330 纯 getter 体级字节
//!   （mov eax,[ecx+0x2a8]; ret）、ParseError 格式串原文、全链 VA 非空映射。

mod common;

use std::path::Path;

use common::sha256;
use war3::netcmd::turn_metering::{fold_step, BUDGET, CONSUMED_RETIRE, FOLD_HASH, LOCAL_SLOT};
use war3::netcmd::turn_metering::{PLAYER_CONSUMED, ROUND_COUNT};
use war3::netcmd::upstream_record::normalize_slot;
use war3::netcmd::{
    bucket_entry_off, code, command_name, decode_slot_byte, dereg_path, encode_slot_byte,
    gamestart_autostart, is_pump_default, pump_arm, pump_drive_mode, pump_entry_admit,
    replay_capture_band, slot_byte_index, slot_byte_is_fill, CommandPump, DeregPath, GateEnv,
    PumpMode, COMMANDS, PUMP_ARMS, PUMP_DRIVE_CASES, RECORD_FILL_SITES, REPLAY_CAPTURE_SUBS,
    REPLAY_RESERIALIZE_SLOTS, SECOND_PUMP_SUBS, SYNCSTRING_IMM_SITES, SYNCSTRING_SUBS,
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

// ===== PumpMode 槽位承载（定谳②：param_2=玩家槽位透传，二源 {0, env+0x610}） =====

/// 槽位映射与 admit 归并：Gated≡Slot(0)、PassThrough≡Slot(n≠0)；判序不变。
#[test]
fn pump_mode_slot_semantics() {
    use war3::netcmd::{SuppressReason, UNIT_ORDER_SUPPRESS_SET};
    // for_slot/slot/is_gated_band 映射。
    assert_eq!(PumpMode::for_slot(0), PumpMode::Slot(0));
    assert_eq!(PumpMode::for_slot(1), PumpMode::Slot(1));
    assert_eq!(PumpMode::for_slot(12), PumpMode::Slot(12));
    assert_eq!(PumpMode::Gated.slot(), Some(0));
    assert_eq!(PumpMode::Slot(0).slot(), Some(0));
    assert_eq!(PumpMode::Slot(7).slot(), Some(7));
    assert_eq!(PumpMode::PassThrough.slot(), None, "历史形态槽值未承载");
    assert!(PumpMode::Gated.is_gated_band());
    assert!(PumpMode::Slot(0).is_gated_band());
    assert!(!PumpMode::PassThrough.is_gated_band());
    assert!(!PumpMode::Slot(1).is_gated_band());
    assert!(!PumpMode::Slot(12).is_gated_band());
    // CommandPump::for_slot 便捷入口 + mode() 读回。
    assert_eq!(CommandPump::for_slot(0).mode(), PumpMode::Slot(0));
    assert_eq!(CommandPump::for_slot(5).mode(), PumpMode::Slot(5));

    // admit 归并对合：Gated vs Slot(0) 在同一环境簇下逐点等值。
    let envs = [
        GateEnv::default(),
        GateEnv {
            idle: true,
            ..GateEnv::default()
        },
        GateEnv {
            admit_all: true,
            ..GateEnv::default()
        },
        GateEnv {
            admit_all: true,
            unit_order_block: true,
            ..GateEnv::default()
        },
        GateEnv {
            admit_all: true,
            cheat_block: true,
            ..GateEnv::default()
        },
    ];
    let mut subs = Vec::new();
    for arm in &PUMP_ARMS {
        subs.push(arm.subcode);
    }
    subs.extend_from_slice(&[0x00u8, 0x08, 0x33, 0x6f, 0x74, 0xff]);
    let mut senders = Vec::new();
    for s in 0u8..0x10 {
        senders.push(s);
    }
    senders.push(0xfe);
    for env in &envs {
        let gated = CommandPump::new(PumpMode::Gated).with_gate_env(*env);
        let slot0 = CommandPump::new(PumpMode::Slot(0)).with_gate_env(*env);
        let pass = CommandPump::new(PumpMode::PassThrough).with_gate_env(*env);
        for sub in &subs {
            for sender in &senders {
                assert_eq!(
                    gated.admit(*sub, *sender),
                    slot0.admit(*sub, *sender),
                    "Gated≡Slot(0) @ sub={sub:#04x} sender={sender:#04x}"
                );
                if *sender != 0xff {
                    // PassThrough≡非零槽：仅发送者==-1 门（fire 尾）。
                    assert!(
                        pass.admit(*sub, *sender).is_ok(),
                        "PassThrough 放行 sub={sub:#04x}"
                    );
                    for slot in [1u8, 2, 5, 12] {
                        let pump = CommandPump::for_slot(slot).with_gate_env(*env);
                        assert_eq!(
                            pump.admit(*sub, *sender),
                            pass.admit(*sub, *sender),
                            "Slot({slot})≡PassThrough @ sub={sub:#04x}"
                        );
                    }
                } else {
                    // 发送者==-1：fire 尾门，两形态皆不 fire。
                    assert_eq!(
                        CommandPump::for_slot(3).admit(*sub, 0xff),
                        Err(SuppressReason::SenderUnset)
                    );
                }
            }
        }
    }
    // 槽 0 带内抽查：门控语义生效（惰门+强弃带在 Slot(0) 形态同样成立）。
    let slot0 = CommandPump::for_slot(0).with_gate_env(GateEnv::default());
    assert_eq!(
        slot0.admit(0x01, 0),
        Err(SuppressReason::RealtimeGate),
        "Slot(0) 惰门"
    );
    let slot0 = CommandPump::for_slot(0).with_gate_env(GateEnv {
        admit_all: true,
        cheat_block: true,
        ..GateEnv::default()
    });
    assert_eq!(slot0.admit(0x20, 0), Err(SuppressReason::CheatBand));
    let slot0 = CommandPump::for_slot(0).with_gate_env(GateEnv {
        admit_all: true,
        unit_order_block: true,
        ..GateEnv::default()
    });
    for sub in UNIT_ORDER_SUPPRESS_SET {
        assert_eq!(
            slot0.admit(sub, 0),
            Err(SuppressReason::UnitOrderBand),
            "Slot(0) 单位族强弃带 {sub:#04x}"
        );
    }
}

// ===== PUMP_ARMS 68 行不变 + SyncString 互补生成式（定谳③ 后半收口） =====

/// 68 行不变；互补生成式 68=70−SyncString×2；两码主泵/第二泵均缺席。
#[test]
fn pump_arms_syncstring_complement() {
    assert_eq!(PUMP_ARMS.len(), 68, "68 分支不变（表2）");
    // 互补生成式：分支表 = 全码表 − SyncString 双码。
    assert_eq!(
        PUMP_ARMS.len() + SYNCSTRING_SUBS.len(),
        COMMANDS.len(),
        "68 = 70 − SyncString×2 互补生成式"
    );
    assert_eq!(SYNCSTRING_SUBS, [0x6f, 0x74]);
    for sub in SYNCSTRING_SUBS {
        assert!(pump_arm(sub).is_none(), "主泵无 {sub:#04x} 分支");
        assert!(
            !SECOND_PUMP_SUBS.contains(&sub),
            "第二泵亦无 {sub:#04x} 分支"
        );
        assert!(is_pump_default(sub), "{sub:#04x} 缺席判定在册");
        let name = command_name(sub).expect("发送侧类在码表");
        assert!(name.contains("String"), "{name} 为 SyncString 族");
    }
    // 第二泵子码集 = {0x10-0x14, 0x20}（与主泵 Unit 族前五码不同域：
    // CNetMessage 构造带——语义归 E-0109/E-0145 沿留，仅键集在档）。
    assert_eq!(SECOND_PUMP_SUBS, [0x10, 0x11, 0x12, 0x13, 0x14, 0x20]);
    // 码级 imm 位点表键集 ⊆ 码表。
    for (sub, _site) in SYNCSTRING_IMM_SITES {
        assert!(COMMANDS.iter().any(|(s, _)| *s == sub));
    }
}

// ===== 记录 +0x36 编解码 + 注销双数组 + 记录布局（定谳④：未决① 收口） =====

/// (netId−1)|0x80 编解码原语 + 注销双数组选择 + 布局常量表。
#[test]
fn slot_byte_codec_and_dereg_paths() {
    use war3::netcmd::{hash_env, player_record, SLOT_FILL_FLAG};
    // 编码向量：netId 1→0x80、2→0x81、0x33→0xb2、128→0xff。
    assert_eq!(encode_slot_byte(1), 0x80);
    assert_eq!(encode_slot_byte(2), 0x81);
    assert_eq!(encode_slot_byte(0x33), 0xb2);
    assert_eq!(encode_slot_byte(128), 0xff);
    // 编码域 netId∈1..=128 低 7 位可逆（slot_array[netId−1] 同 index）。
    for net_id in 1u8..=128 {
        let byte = encode_slot_byte(net_id);
        assert_eq!(slot_byte_is_fill(byte), true);
        assert_eq!(decode_slot_byte(byte), Some(net_id - 1));
        assert_eq!(slot_byte_index(byte), net_id - 1);
    }
    // 无高位字节=非本编码域（env+0x30 数组路）。
    for plain in [0x00u8, 0x01, 0x32, 0x7f] {
        assert!(!slot_byte_is_fill(plain));
        assert_eq!(decode_slot_byte(plain), None);
    }
    assert_eq!(SLOT_FILL_FLAG, 0x80);
    // 注销双数组语义（FUN_6f3078c0：高位→env+0x40 槽数组[&0x7f]，无→env+0x30）。
    assert_eq!(dereg_path(0x80), DeregPath::SlotArray(0));
    assert_eq!(dereg_path(0x95), DeregPath::SlotArray(0x15));
    assert_eq!(dereg_path(0xff), DeregPath::SlotArray(0x7f));
    assert_eq!(dereg_path(0x05), DeregPath::PlainArray);
    assert_eq!(dereg_path(0x32), DeregPath::PlainArray);
    // 记录字段布局常量表（FUN_6f306e60 装填序）。
    assert_eq!(player_record::KEY, 0x00);
    assert_eq!(player_record::NET_ID, 0x18);
    assert_eq!(player_record::NAME, 0x19);
    assert_eq!(player_record::NAME_LEN, 16, "16B 玩家名内联 0x19..=0x28");
    assert_eq!(
        player_record::NAME + player_record::NAME_LEN as u32 - 1,
        0x28
    );
    assert_eq!(player_record::SECONDARY_LEN, 0x29);
    assert_eq!(player_record::SECONDARY_LEN_MAX, 8);
    assert_eq!(player_record::SECONDARY, 0x2a);
    assert_eq!(player_record::SLOT_BYTE, 0x36);
    assert_eq!(player_record::ZERO_DWORDS, [0x38, 0x3c, 0x40, 0x44]);
    // 哈希表 env 偏移（桶式 FUN_6f30c1f0）。
    assert_eq!(hash_env::BUCKET_BASE, 0x1c);
    assert_eq!(hash_env::BUCKET_MASK, 0x24);
    assert_eq!(hash_env::BUCKET_ENTRY_SIZE, 0xc);
    assert_eq!(hash_env::SLOT_ARRAY, 0x40);
    assert_eq!(hash_env::SLOT_ARRAY_COUNT, 0x3c);
    assert_eq!(hash_env::PLAIN_ARRAY, 0x30);
    assert_eq!(hash_env::RECORD_TOTAL, 0x48);
    // 桶定位式：`([env+0x24]&key&0xff)*0xc`。
    assert_eq!(bucket_entry_off(0xff, 0x1234), 0x34 * 0xc);
    assert_eq!(bucket_entry_off(0x0f, 0x1234), 0x04 * 0xc);
    assert_eq!(bucket_entry_off(0x00, 0xabcd), 0);
    assert_eq!(bucket_entry_off(u32::MAX, 0xff), 0xff * 0xc);
}

// ===== 哈希装填方静态表 + 0x2a8 封锁许可位（定谳④/⑤） =====

/// 四装填现场/三消费体/封锁位常量。
#[test]
fn hash_loader_and_block_permit_tables() {
    use war3::netcmd::{
        BLOCK_PERMIT_CONSUMER_COUNT, BLOCK_PERMIT_OFF, FN_BLOCK_PERMIT, FN_HASH_LOOKUP,
        FN_IDLE_GATE, FN_PLAYER_LEAVE_CB, FN_RECORD_DEREG, FN_RECORD_FILL, FN_RECORD_INSERT,
        FN_SAVE_SEND_GATE, FN_SENDER_RESOLVE, HASH_CONSUMERS,
    };
    // 四装填现场（CNetEvent 加入族回调三回调+未具名第四 caller）。
    assert_eq!(RECORD_FILL_SITES.len(), 4);
    let mut vas: Vec<u32> = RECORD_FILL_SITES.iter().map(|(_, va)| *va).collect();
    vas.sort_unstable();
    vas.dedup();
    assert_eq!(vas.len(), 4, "装填现场 VA 唯一");
    assert_eq!(
        vas,
        vec![0x6f30_d7a0, 0x6f31_07d0, 0x6f31_0870, 0x6f31_0ac0]
    );
    // 三消费体：注销/泵 sender 查/PlayerLeave（sender 查=刀D FN_SENDER_RESOLVE 同体）。
    assert_eq!(HASH_CONSUMERS.len(), 3);
    let consumer_vas: Vec<u32> = HASH_CONSUMERS.iter().map(|(_, va)| *va).collect();
    assert_eq!(
        consumer_vas,
        vec![FN_RECORD_DEREG, FN_SENDER_RESOLVE, FN_PLAYER_LEAVE_CB]
    );
    assert_eq!(FN_RECORD_DEREG, 0x6f30_78c0);
    assert_eq!(FN_SENDER_RESOLVE, 0x6f30_c590);
    assert_eq!(FN_PLAYER_LEAVE_CB, 0x6f31_0380);
    // 哈希链其余 VA。
    assert_eq!(FN_RECORD_FILL, 0x6f30_6e60);
    assert_eq!(FN_RECORD_INSERT, 0x6f30_cc70);
    assert_eq!(FN_HASH_LOOKUP, 0x6f30_c1f0);
    // 0x2a8 封锁许可位：纯 getter 同体（FN_BLOCK_PERMIT=FN_IDLE_GATE）。
    assert_eq!(BLOCK_PERMIT_OFF, 0x2a8);
    assert_eq!(FN_BLOCK_PERMIT, FN_IDLE_GATE);
    assert_eq!(FN_BLOCK_PERMIT, 0x6f24_9330);
    assert_eq!(FN_SAVE_SEND_GATE, 0x6f25_1820);
    assert_eq!(BLOCK_PERMIT_CONSUMER_COUNT, 11, "11 消费站形状定性");
}

// ===== 回合计量与上游驱动契约（定谳①②：FUN_6f3098d0 六段/FUN_6f310c80） =====

/// fold_step/入口门/驱动对/自动启动门/槽归一/录像捕获带/default 常量。
#[test]
fn turn_metering_and_upstream_gates() {
    use war3::netcmd::{
        turn_metering, AUTOSTART_REPLAY_FLAG, DAT_GAME_SINGLETON, FN_AUTOSTART_GATE, FN_PUMP_HOST,
        FN_RELEASE_COPY, FN_SECOND_PUMP, PARSE_ERROR_FORMAT, QUEUE_ADVANCE_VT, REPLAY_STATE_OFF,
    };
    // 折叠哈希步进（E-0231 §消费注记 / E-0342 B5：先算加权和再整除 8——
    // `(prev*7+consumed)>>3`，u32 环绕乘加后逻辑右移 3；拆括号旧式
    // `prev*7+(consumed>>3)` 为已证差异，以下期望全由独立手算表给出）。
    assert_eq!(fold_step(0, 40), 5, "(0+40)>>3=5（首步两式同值）");
    assert_eq!(fold_step(1, 31), 4, "(7+31)>>3=4（旧式 10）");
    assert_eq!(fold_step(3, 100), 15, "(21+100)>>3=15（旧式 33）");
    assert_eq!(fold_step(0, 7), 0, "(0+7)>>3=0（首步两式同值）");
    assert_eq!(
        fold_step(u32::MAX, 8),
        0,
        "(MAX*7+8) mod 2^32=1，1>>3=0（上界环绕，旧式 0xFFFFFFFA）"
    );
    assert_eq!(
        fold_step(0x8000_0000, 8),
        0x1000_0001,
        "(0x80000000*7+8)>>3=0x10000001（高位环绕）"
    );
    assert_eq!(
        fold_step(8, 0),
        7,
        "(8*7+0)>>3=7：纯函数收零值仍衰减，调用方 mode=0 跳过更新才保原值"
    );
    assert_eq!(
        turn_metering::fold_step(2, 24),
        4,
        "(14+24)>>3=4（旧式 17）"
    );
    // 连续非零样本逐步递推（手算表：5→8→19→17→15）。
    let mut prev = 0u32;
    for (i, (consumed, want)) in [(40u32, 5u32), (31, 8), (100, 19), (7, 17), (8, 15)]
        .iter()
        .enumerate()
    {
        prev = fold_step(prev, *consumed);
        assert_eq!(prev, *want, "连续样本第 {} 步 consumed={}", i + 1, consumed);
    }
    // 计量域偏移。
    assert_eq!(turn_metering::LOCAL_SLOT, LOCAL_SLOT);
    assert_eq!(LOCAL_SLOT, 0x610);
    assert_eq!(ROUND_COUNT, 0x1c68);
    assert_eq!(FOLD_HASH, 0x2258);
    assert_eq!(PLAYER_CONSUMED, 0x284);
    assert_eq!(CONSUMED_RETIRE, 0x225c);
    assert_eq!(BUDGET, 0x2e0);
    assert_eq!(turn_metering::FN_SAVE_COMPLETE, 0x6f30_b460);
    assert_eq!(turn_metering::FN_LOCAL_TURN_TAIL, 0x6f30_23c0);
    // 游戏单例门：槽 0 批需单例在档；非零槽恒入。
    assert_eq!(DAT_GAME_SINGLETON, 0x6fbe_4238);
    assert!(!pump_entry_admit(0, false));
    assert!(pump_entry_admit(0, true));
    assert!(pump_entry_admit(1, false));
    assert!(pump_entry_admit(12, true));
    // 驱动对与 mode 查询（D 段 case 0x1e→0 / 0x1f→1）。
    assert_eq!(PUMP_DRIVE_CASES, [(0x1e, 0), (0x1f, 1)]);
    assert_eq!(pump_drive_mode(0x1e), Some(0));
    assert_eq!(pump_drive_mode(0x1f), Some(1));
    assert_eq!(pump_drive_mode(0x1b), None, "GameStart 不驱动泵");
    assert_eq!(pump_drive_mode(0x20), None, "0x20=第二泵事件");
    assert_eq!(FN_SECOND_PUMP, 0x6f30_b1a0);
    assert_eq!(FN_PUMP_HOST, 0x6f31_0c80, "泵宿主 VA 不变（刀D 面）");
    // B 段 GameStart 自动启动门：be0==0 ∧ gate!=0。
    assert_eq!(AUTOSTART_REPLAY_FLAG, 0xbe0);
    assert_eq!(FN_AUTOSTART_GATE, 0x6f31_1b60);
    assert!(gamestart_autostart(true, true));
    assert!(!gamestart_autostart(false, true));
    assert!(!gamestart_autostart(true, false));
    assert!(!gamestart_autostart(false, false));
    // C 段录像再串行化槽集（8 槽、无重复；0x1c 另受 be0==0 限制——档注）。
    assert_eq!(REPLAY_RESERIALIZE_SLOTS.len(), 8);
    let mut sorted = REPLAY_RESERIALIZE_SLOTS.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), 8);
    for s in [0x1cu8, 0x1f, 0x17, 0x1e, 0x20, 0x21, 0x23, 0x2f] {
        assert!(REPLAY_RESERIALIZE_SLOTS.contains(&s), "C 段槽 {s:#04x}");
    }
    assert_eq!(REPLAY_STATE_OFF, 0xbe4);
    // A 段槽归一：>0x3f → 0x32。
    assert_eq!(normalize_slot(0x00), 0x00);
    assert_eq!(normalize_slot(0x32), 0x32);
    assert_eq!(normalize_slot(0x3f), 0x3f);
    assert_eq!(normalize_slot(0x40), 0x32);
    assert_eq!(normalize_slot(0xff), 0x32);
    // 录像捕获带（槽 1 ∧ {0x81,0x82} ∧ sender==0；正向捕获支）。
    assert_eq!(REPLAY_CAPTURE_SUBS, [0x81, 0x82]);
    assert!(replay_capture_band(1, 0x81, 0));
    assert!(replay_capture_band(1, 0x82, 0));
    assert!(!replay_capture_band(2, 0x81, 0), "槽 2 非捕获带");
    assert!(!replay_capture_band(0, 0x81, 0), "槽 0 非捕获带");
    assert!(!replay_capture_band(1, 0x81, 1), "sender!=0 非捕获带");
    assert!(
        !replay_capture_band(1, 0x83, 0),
        "0x83 不在捕获门（刀D 注另记）"
    );
    // default=静默记录边界重同步常量（非错误语义；ParseError=越界守卫专用）。
    assert_eq!(FN_RELEASE_COPY, 0x6f04_de90);
    assert_eq!(QUEUE_ADVANCE_VT, 0x18);
    assert_eq!(PARSE_ERROR_FORMAT, "CNetObserver::ParseError (%s)\n");
}

// ===== Game.dll 字节锚（码级+泵级双证的落锚面） =====

/// SyncString imm 位点（唯一/双）+全文件计数对拍；四装填现场 E8→装填体；
/// FUN_6f249330 纯 getter 体级字节；ParseError 格式串原文；全链 VA 非空映射。
#[test]
fn byte_anchors_e0210g() {
    use war3::netcmd::{
        turn_metering, FN_AUTOSTART_GATE, FN_BLOCK_PERMIT, FN_HASH_LOOKUP, FN_PARSE_ERROR,
        FN_PLAYER_LEAVE_CB, FN_RECORD_DEREG, FN_RECORD_FILL, FN_RECORD_INSERT,
        FN_REPLAY_RESERIALIZE, FN_SAVE_SEND_GATE, FN_SECOND_PUMP, FN_SYNCSTRING_CTOR,
        FN_SYNCSTRING_SEND, PARSE_ERROR_FORMAT, REPLAY_CAPTURE_FNS, SYNCSTRING_IMM_SITES,
    };
    let (data, image) = load_image();
    // SyncString 码级 imm 位点精确 4B（ctor 码写 0x000a006f@0x6f250295 唯一；
    // 0x000a0074 双位点=ctor 带+发送带）。
    for (sub, site) in SYNCSTRING_IMM_SITES {
        assert_eq!(
            read_at(&image, site, 4).as_slice(),
            &code(sub).to_le_bytes(),
            "SyncString {sub:#04x} imm 位点 {site:#x} 对拍"
        );
    }
    assert_eq!(FN_SYNCSTRING_CTOR, 0x6f25_0260);
    assert_eq!(FN_SYNCSTRING_SEND, 0x6f25_2d50);
    // 全文件 imm32 计数对拍（桥 search 全段+零桥整文件双证同结论）：
    // 0x000a006f 全库唯一、0x000a0074 恰双位点。
    let pat6f = code(0x6f).to_le_bytes();
    let pat74 = code(0x74).to_le_bytes();
    let count6f = data.windows(4).filter(|w| *w == pat6f).count();
    let count74 = data.windows(4).filter(|w| *w == pat74).count();
    assert_eq!(count6f, 1, "0x000a006f 全库唯一 imm32 位点");
    assert_eq!(count74, 2, "0x000a0074 双位点（ctor 带+发送带）");
    // 四装填现场：体内 E8→FUN_6f306e60（callers 面=直接调用带）。
    for (name, site) in &RECORD_FILL_SITES {
        assert!(
            has_call(&image, *site, 0x100, FN_RECORD_FILL),
            "装填现场 {name} {site:#x} 缺 E8→FUN_6f306e60"
        );
    }
    // FUN_6f249330 纯 getter 体级字节：`mov eax,[ecx+0x2a8]; ret`
    // （8b 81 a8 02 00 00 c3——位移即 BLOCK_PERMIT_OFF=0x2a8）。
    let getter = read_at(&image, FN_BLOCK_PERMIT, 7);
    assert_eq!(
        getter.as_slice(),
        &[0x8b, 0x81, 0xa8, 0x02, 0x00, 0x00, 0xc3],
        "0x2a8 纯 getter 体级字节"
    );
    assert_eq!(
        u32::from_le_bytes(getter[2..6].try_into().unwrap()),
        0x2a8,
        "getter 位移=0x2a8"
    );
    // ParseError 格式串原文在档（越界守卫专用日志）。
    let needle = PARSE_ERROR_FORMAT.as_bytes();
    assert!(
        data.windows(needle.len()).any(|w| w == needle),
        "ParseError 格式串原文应在 Game.dll"
    );
    assert_eq!(FN_PARSE_ERROR, 0x6f31_0e40, "刀D 面 VA 复用");
    // 全链 VA 落 .text 且体非空（哈希链/捕获带/第二泵/计量尾/发送门/C·B 段）。
    let mut pruned = 0usize;
    for (name, va) in [
        ("hash_lookup", FN_HASH_LOOKUP),
        ("record_insert", FN_RECORD_INSERT),
        ("record_fill", FN_RECORD_FILL),
        ("record_dereg", FN_RECORD_DEREG),
        ("player_leave_cb", FN_PLAYER_LEAVE_CB),
        ("capture_a", REPLAY_CAPTURE_FNS[0]),
        ("capture_b", REPLAY_CAPTURE_FNS[1]),
        ("second_pump", FN_SECOND_PUMP),
        ("save_send_gate", FN_SAVE_SEND_GATE),
        ("replay_reserialize", FN_REPLAY_RESERIALIZE),
        ("autostart_gate", FN_AUTOSTART_GATE),
        ("save_complete", turn_metering::FN_SAVE_COMPLETE),
        ("local_turn_tail", turn_metering::FN_LOCAL_TURN_TAIL),
    ] {
        let head = read_at(&image, va, 8);
        assert!(head.iter().any(|b| *b != 0), "{name} {va:#x} 体非空");
        assert!(image.va_to_rva(va).is_some(), "{name} {va:#x} 在映射段");
        pruned += 1;
    }
    assert_eq!(pruned, 13);
}
