//! 单位操作命令域静态契约（E-0210 P2 写码刀4；刀18 补发送侧六带逐体归型）。
//!
//! 证据锚：docs/evidence/e0210.md 四事实+刀18 节（命令码全表/泵 case 全表/wire
//! 载荷/发送侧/SEND_PATHS 归型表），权威映射=`evidence/summaries/e0210-commands.txt`
//! 表1-4+`evidence/summaries/e0210d18-sendband.txt`。
//! 「玩家操作→命令码→网络序→对局消费」静态链；运行期 turn 泵行为
//! （param_2 三模式实参来源）沿留未决②。

/// 命令码构造：对象 +8 dword = `0x000a0000 | 子码`（1 字节子码族）。
pub const CMD_BASE: u32 = 0x000a_0000;

/// 由子码拼命令码（7 动态基类 ctor `and eax,0xff; or eax,0xa0000` 同式）。
pub const fn code(sub: u8) -> u32 {
    CMD_BASE | sub as u32
}

/// 命令对象布局（零桥 ctor 字节+桥 read_bytes 双证）：
/// `{+0x00 vtable, +0x04=0, +0x08=命令码, +0x0c=0, +0x10=2(或 CDataStore*/状态),
///   +0x14 byte=子码, +0x15 byte=发送者, +0x18..0x24=载荷四 dword}`。
pub mod obj_layout {
    pub const CODE: u32 = 0x08;
    pub const SLOT: u32 = 0x10;
    pub const SUBCODE: u32 = 0x14;
    pub const SENDER: u32 = 0x15;
    pub const PAYLOAD: u32 = 0x18; // ..0x24 四 dword
}

/// 70 具体命令（表1；每类码源位点见 [`CODE_SITES`]/[`DYNAMIC_BASES`]）。
pub const COMMANDS: [(u8, &str); 70] = [
    (0x01, "Pause"),
    (0x02, "Unpause"),
    (0x03, "GameSpeed"),
    (0x04, "GameSpeedIncrement"),
    (0x05, "GameSpeedDecrement"),
    (0x06, "Save"),
    (0x07, "SaveDone"),
    (0x10, "UnitOrderBasic"),
    (0x11, "UnitOrderTargetPoint"),
    (0x12, "UnitOrderTargetImage"),
    (0x13, "UnitOrderTargetImage2"),
    (0x14, "UnitOrderTargetImageFogged"),
    (0x15, "UnitOrderTargetImageFogged2"),
    (0x16, "UnitSelectionModify"),
    (0x17, "UnitDefineControlGroup"),
    (0x18, "UnitSelectControlGroup"),
    (0x19, "UnitSelectSubGroup"),
    (0x1a, "UnitRefreshSubGroup"),
    (0x1b, "UnitSelectionEvent"),
    (0x1c, "SelectableSelectionModify"),
    (0x1d, "ReviveCancel"),
    (0x1e, "TrainCancel"),
    (0x20, "CheatCooldown"),
    (0x21, "CheatCritter"),
    (0x22, "CheatDefeat"),
    (0x23, "CheatFastBuild"),
    (0x24, "CheatFastDeath"),
    (0x25, "CheatFood"),
    (0x26, "CheatGod"),
    (0x27, "CheatGold"),
    (0x28, "CheatLumber"),
    (0x29, "CheatMana"),
    (0x2a, "CheatNoDefeat"),
    (0x2b, "CheatNoVictory"),
    (0x2c, "CheatResearch"),
    (0x2d, "CheatResources"),
    (0x2e, "CheatSetTOD"),
    (0x2f, "CheatShowMap"),
    (0x30, "CheatTechTree"),
    (0x31, "CheatUpgrade"),
    (0x32, "CheatVictory"),
    (0x50, "TeamChangeAlliance"),
    (0x51, "TeamTradeResources"),
    (0x60, "PlayerChatMatch"),
    (0x61, "PlayerEndCinematic"),
    (0x62, "ResumeTriggerExec"),
    (0x63, "TriggerSyncReady"),
    (0x64, "TrackableHit"),
    (0x65, "TrackableTrack"),
    (0x66, "ShowSkill"),
    (0x67, "ShowSubmenu"),
    (0x68, "AllyPing"),
    (0x69, "DialogButtonClick"),
    (0x6a, "DialogClick"),
    (0x6b, "SyncStoreInteger"),
    (0x6c, "SyncStoreReal"),
    (0x6d, "SyncStoreBoolean"),
    (0x6e, "SyncStoreUnit"),
    (0x6f, "SyncStoreString"),
    (0x70, "SyncClearInteger"),
    (0x71, "SyncClearReal"),
    (0x72, "SyncClearBoolean"),
    (0x73, "SyncClearUnit"),
    (0x74, "SyncClearString"),
    (0x75, "ArrowKey"),
    (0x81, "ReplayDataUncompressed"),
    (0x82, "ReplayDataCompressed"),
    (0x83, "ReplayDataDone"),
    (0x84, "ReplayViewSpeedIncrement"),
    (0x85, "ReplayViewSpeedDecrement"),
];

/// 70 静态码的码源位点（表1「位点」列——发送侧 ctor 位点与泵 case 段混合）。
/// 字节注记：**静态码立即数的载体=泵 shim 体内栈构造**（事实②；发送侧
/// ctor 对多类为 `param|0xa0000` 动态式，位点窗无静态立即数）——测试对
/// 64 shim 全量锚码，内联 4 分支与 Sync String 两类（载体 VA 不在档）不锚。
pub const CODE_SITES: [(u8, u32); 70] = [
    (0x01, 0x6f27_ed54),
    (0x02, 0x6f2f_c352),
    (0x03, 0x6f2f_a232),
    (0x04, 0x6f2f_a3b2),
    (0x05, 0x6f2f_a2f2),
    (0x06, 0x6f24_fec4),
    (0x07, 0x6f24_ff14),
    (0x10, 0x6f2f_b9a4),
    (0x11, 0x6f2f_be92),
    (0x12, 0x6f2f_bb98),
    (0x13, 0x6f2f_baa6),
    (0x14, 0x6f2f_bd98),
    (0x15, 0x6f2f_bca7),
    (0x16, 0x6f2f_c272),
    (0x17, 0x6f2f_b8c2),
    (0x18, 0x6f2f_c012),
    (0x19, 0x6f2f_c0d2),
    (0x1a, 0x6f2f_bf52),
    (0x1b, 0x6f2f_c1a2),
    (0x1c, 0x6f2f_aac2),
    (0x1d, 0x6f2f_a932),
    (0x1e, 0x6f2f_b732),
    (0x20, 0x6f2f_9222),
    (0x21, 0x6f2f_92e2),
    (0x22, 0x6f2f_93b2),
    (0x23, 0x6f2f_9472),
    (0x24, 0x6f2f_9532),
    (0x25, 0x6f2f_95f2),
    (0x26, 0x6f2f_96b2),
    (0x27, 0x6f2f_977d),
    (0x28, 0x6f2f_983d),
    (0x29, 0x6f2f_98f2),
    (0x2a, 0x6f2f_99b2),
    (0x2b, 0x6f2f_9a72),
    (0x2c, 0x6f2f_9b32),
    (0x2d, 0x6f2f_9bfd),
    (0x2e, 0x6f2f_9cb7),
    (0x2f, 0x6f2f_9d72),
    (0x30, 0x6f2f_9e32),
    (0x31, 0x6f2f_9ef2),
    (0x32, 0x6f2f_9fb2),
    (0x50, 0x6f2f_b402),
    (0x51, 0x6f2f_b4c2),
    (0x60, 0x6f2f_a54b),
    (0x61, 0x6f2f_a622),
    (0x62, 0x6f2f_a862),
    (0x63, 0x6f2f_b7f2),
    (0x64, 0x6f2f_b592),
    (0x65, 0x6f2f_b662),
    (0x66, 0x6f2f_ab92),
    (0x67, 0x6f2f_ac52),
    (0x68, 0x6f2f_90a2),
    (0x69, 0x6f2f_a072),
    (0x6a, 0x6f2f_a152),
    (0x6b, 0x6f25_01b6),
    (0x6c, 0x6f25_0226),
    (0x6d, 0x6f25_0146),
    (0x6e, 0x6f25_036d),
    (0x6f, 0x6f25_02c5),
    (0x70, 0x6f25_0046),
    (0x71, 0x6f25_0086),
    (0x72, 0x6f25_0006),
    (0x73, 0x6f25_0106),
    (0x74, 0x6f25_00c6),
    (0x75, 0x6f2f_9162),
    (0x81, 0x6f30_0b14),
    (0x82, 0x6f30_0a84),
    (0x83, 0x6f30_0ad4),
    (0x84, 0x6f2f_a7a2),
    (0x85, 0x6f2f_a6e2),
];

/// 7 动态基类（无静态码：动态 ctor `and eax,0xff; or eax,0xa0000` 位点，表1）。
pub const DYNAMIC_BASES: [(&str, u32); 7] = [
    ("CNetCommandBase", 0x6f24_fd1d),
    ("CNetCommandSyncCacheBase", 0x6f24_ffb4),
    ("CNetCommandUnitBase", 0x6f30_0da4),
    ("CNetCommandCheatBase", 0x6f30_03d4),
    ("CNetCommandCheatQuantityBase", 0x6f30_0744),
    ("CNetCommandTeamBase", 0x6f30_0c84),
    ("CNetCommandReplayBase", 0x6f30_0a44),
];

/// 动态 ctor 通用体（伪码 `and eax,0xff; or eax,0xa0000`——字节真身为
/// `movzx eax,dl` + `or eax,0xa0000`；码=入参字节拼基写入 +8）。
pub const FN_DYNAMIC_CTOR: u32 = 0x6f24_fcf0;

/// 消费侧泵（表2）：FUN_6f3086a0，4185B/116 块，唯一 caller=FUN_6f310c80。
pub const FN_PUMP: u32 = 0x6f30_86a0;
pub const FN_PUMP_HOST: u32 = 0x6f31_0c80;

/// 泵 64 shim 分支（子码→shim VA；表2）。内联 4 分支见 [`INLINE_ARMS`]。
pub const SHIM_ARMS: [(u8, u32); 64] = [
    (0x01, 0x6f2f_a430),
    (0x02, 0x6f2f_c310),
    (0x03, 0x6f2f_a1f0),
    (0x04, 0x6f2f_a370),
    (0x05, 0x6f2f_a2b0),
    (0x07, 0x6f2f_a9c0),
    (0x10, 0x6f2f_b960),
    (0x11, 0x6f2f_be30),
    (0x12, 0x6f2f_bb30),
    (0x13, 0x6f2f_ba30),
    (0x14, 0x6f2f_bd30),
    (0x15, 0x6f2f_bc20),
    (0x16, 0x6f2f_c230),
    (0x17, 0x6f2f_b880),
    (0x18, 0x6f2f_bfd0),
    (0x19, 0x6f2f_c090),
    (0x1a, 0x6f2f_bf10),
    (0x1b, 0x6f2f_c160),
    (0x1c, 0x6f2f_aa80),
    (0x1d, 0x6f2f_a8f0),
    (0x1e, 0x6f2f_b6f0),
    (0x20, 0x6f2f_91e0),
    (0x21, 0x6f2f_92a0),
    (0x22, 0x6f2f_9370),
    (0x23, 0x6f2f_9430),
    (0x24, 0x6f2f_94f0),
    (0x25, 0x6f2f_95b0),
    (0x26, 0x6f2f_9670),
    (0x27, 0x6f2f_9730),
    (0x28, 0x6f2f_97f0),
    (0x29, 0x6f2f_98b0),
    (0x2a, 0x6f2f_9970),
    (0x2b, 0x6f2f_9a30),
    (0x2c, 0x6f2f_9af0),
    (0x2d, 0x6f2f_9bb0),
    (0x2e, 0x6f2f_9c70),
    (0x2f, 0x6f2f_9d30),
    (0x30, 0x6f2f_9df0),
    (0x31, 0x6f2f_9eb0),
    (0x32, 0x6f2f_9f70),
    (0x50, 0x6f2f_b3c0),
    (0x51, 0x6f2f_b480),
    (0x60, 0x6f2f_a4f0),
    (0x61, 0x6f2f_a5e0),
    (0x62, 0x6f2f_a820),
    (0x63, 0x6f2f_b7b0),
    (0x64, 0x6f2f_b550),
    (0x65, 0x6f2f_b620),
    (0x66, 0x6f2f_ab50),
    (0x67, 0x6f2f_ac10),
    (0x68, 0x6f2f_9050),
    (0x69, 0x6f2f_a030),
    (0x6a, 0x6f2f_a110),
    (0x6b, 0x6f2f_b150),
    (0x6c, 0x6f2f_b210),
    (0x6d, 0x6f2f_b090),
    (0x6e, 0x6f2f_b2d0),
    (0x70, 0x6f2f_adc0),
    (0x71, 0x6f2f_aeb0),
    (0x72, 0x6f2f_acd0),
    (0x73, 0x6f2f_afa0),
    (0x75, 0x6f2f_9120),
    (0x84, 0x6f2f_a760),
    (0x85, 0x6f2f_a6a0),
];

/// 泵内联构造 4 分支（子码→助体 VA；表2 尾四行）。
pub const INLINE_ARMS: [(u8, u32); 4] = [
    (0x06, 0x6f31_36c0), // Save：栈上构造+助体
    (0x81, 0x6f31_4c70), // ReplayDataUncompressed（+param_2==1∧发送者0→FUN_6f310b70 录像捕获）
    (0x82, 0x6f31_4c50), // ReplayDataCompressed（同上捕获带）
    (0x83, 0x6f31_4c60), // ReplayDataDone（→FUN_6f310c70）
];

/// 子码是否泵内缺席（default=退出整包循环；事实②缺席清单+0x00——
/// 清单分段未含 0x00（首个码段前视角漏列），无 case 即 default，行为由
/// case 表互补性闭合）。注意 0x6f/0x74（SyncStoreString/SyncClearString）
/// 有发送侧 ctor 无泵 case——收侧不派发（观察事实，机制未逐句=未决④）。
pub fn is_pump_default(sub: u8) -> bool {
    matches!(sub,
        0x00
        | 0x08..=0x0f
        | 0x1f
        | 0x33..=0x4f
        | 0x52..=0x5f
        | 0x6f
        | 0x74
        | 0x76..=0x80
        | 0x86..=0xff)
}

/// 实时门判定（FUN_6f30e460，仅泵 param_2==0 分支）：返回 None=丢弃。
/// - {0x62, 0x68, 0x69, 0x6a} 恒放行；
/// - {0x01, 0x02, 0x06} 仅当 FUN_6f249330()==0（`[env+0x2a8]` 惰门）放行；
/// - 其余子码全部丢弃。
pub const FN_REALTIME_GATE: u32 = 0x6f30_e460;
pub const FN_IDLE_GATE: u32 = 0x6f24_9330; // [env+0x2a8]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RealtimeAdmit {
    /// 恒放行。
    Always,
    /// 仅当 `[env+0x2a8]==0`（FUN_6f249330）放行。
    WhenIdle,
}

pub fn realtime_admit(sub: u8) -> Option<RealtimeAdmit> {
    match sub {
        0x62 | 0x68 | 0x69 | 0x6a => Some(RealtimeAdmit::Always),
        0x01 | 0x02 | 0x06 => Some(RealtimeAdmit::WhenIdle),
        _ => None,
    }
}

// ===== wire 载荷（事实③/表3：读域体原语序列） =====

/// 单个载荷原语槽（收侧读序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WireField {
    Byte,
    Word,
    Dword,
    Float,
    /// 数组预备（SelectionModify/DefineControlGroup 的 `array_prep`+清理对）。
    ArrayPrep,
}

/// 读原语（job-f 体级定案）：FUN_6f04d3b0=byte / 6f04d420=word /
/// **6f04d4f0=dword**（stream_ensure(4)→copy→pos+4）/ 6f0527b0=float
/// （经 FUN_6f04d490）。写侧：6f04dfa0=byte / 6f04e1d0=dword。
pub mod read_prims {
    pub const BYTE: u32 = 0x6f04_d3b0;
    pub const WORD: u32 = 0x6f04_d420;
    pub const DWORD: u32 = 0x6f04_d4f0;
    pub const FLOAT: u32 = 0x6f05_27b0;
}

pub mod write_prims {
    pub const BYTE: u32 = 0x6f04_dfa0;
    pub const DWORD: u32 = 0x6f04_e1d0;
    /// word 写（job4 体级：stream_ensure(2)→写 2B→pos+=2；刀8 无档面补全）。
    pub const WORD: u32 = 0x6f04_e050;
    /// dword 写变体（job4 体级：stream_ensure(4)→写 4B→pos+=4；与 DWORD 同义异址体，
    /// 序列化助手 0x6f313770 等使用）。
    pub const DWORD_ALT: u32 = 0x6f04_e0b0;
    /// float 写（job4 体级：经 FUN_6f04e110；助手 0x6f313b50/0x6f3144c0 等使用）。
    pub const FLOAT: u32 = 0x6f05_27d0;
    /// C 串写（job4 体级：strlen+1 块写含 NUL 终止；Save 体 0x6f24e3a0 助手使用）。
    pub const STRING: u32 = 0x6f04_ea50;
}

/// 子码的 wire 载荷序列（表3；空片=无显式读〔0 载荷或纯标志〕）。
/// Sync 大对象族（0x6b-0x6e）单值载荷；Dialog 对（0x69/0x6a）=发送侧
/// 四字段序列化对称（E-0178 域），收侧读域未逐体=表3 记 "?"。
pub fn payload(sub: u8) -> &'static [WireField] {
    use WireField::{ArrayPrep, Byte, Dword, Float, Word};
    match sub {
        0x03 => &[Byte],                                       // GameSpeed
        0x10 => &[Word, Dword, Dword, Dword],                  // UnitOrderBasic
        0x11 => &[Float, Float],                               // UnitOrderTargetPoint
        0x12 | 0x13 | 0x15 => &[Dword, Dword],                 // TargetImage{,2,Fogged2}
        0x14 => &[Dword, Dword, Dword, Byte, Float, Float],    // TargetImageFogged
        0x16 | 0x17 => &[Byte, Word, ArrayPrep, Dword, Dword], // Selection{Modify,DefineControlGroup}
        0x18 => &[Byte, Byte],                                 // SelectControlGroup
        0x19 => &[Dword, Dword, Dword],                        // SelectSubGroup
        0x1b | 0x1c => &[Byte, Dword, Dword],                  // SelectionEvent/Selectable
        0x1d => &[Dword, Dword],                               // ReviveCancel
        0x1e => &[Byte, Dword],                                // TrainCancel
        0x21 => &[Dword, Dword],                               // CheatCritter
        0x27 | 0x28 | 0x2d => &[Byte, Dword],                  // CheatGold/Lumber/Resources
        0x2e => &[Float],                                      // CheatSetTOD
        0x50 => &[Byte, Dword],                                // TeamChangeAlliance
        0x51 => &[Byte, Dword, Dword],                         // TeamTradeResources
        0x60 => &[Dword, Dword],                               // PlayerChatMatch
        0x62 => &[Dword, Dword, Dword],                        // ResumeTriggerExec
        0x63..=0x65 => &[Dword, Dword],                        // TriggerSyncReady/Trackable×2
        0x68 => &[Float, Float, Float],                        // AllyPing
        0x6b | 0x6d | 0x6e => &[Dword],                        // SyncStore{Int,Bool,Unit}
        0x6c => &[Float],                                      // SyncStoreReal
        0x75 => &[Byte],                                       // ArrowKey
        _ => &[],
    }
}

/// wire 序列的字节数下界（ArrayPrep 计 0——数组域定长未证）。
pub fn payload_min_size(sub: u8) -> usize {
    payload(sub)
        .iter()
        .map(|f| match f {
            WireField::Byte => 1,
            WireField::Word | WireField::ArrayPrep => 2,
            WireField::Dword | WireField::Float => 4,
        })
        .sum()
}

// ===== 发送侧（事实④） =====

/// 发送原语 FUN_6f30f1b0（env 查→玩家 turn 门 `+0x278+player*0x304>2` 拒→
/// 数据量门 **0x400 上限**→缓冲追加）。全库 67 发送体六带（表4；逐体归型未决③）。
pub const FN_SEND: u32 = 0x6f30_f1b0;
/// 发送缓冲上限（0x400；判定阈值 0x3ff——E-0213 发送门同锚）。
pub const SEND_LIMIT_BYTES: u32 = 0x400;
/// 打包带首体（0x6f24d990..0x6f24fa80，24 体 stride 0x170：构造+序列化+发送）。
pub const PACK_BAND_FIRST: u32 = 0x6f24_d990;
pub const PACK_BAND_STRIDE: u32 = 0x170;
/// 发送体总数（六带）。
pub const SEND_BODY_COUNT: usize = 67;
/// 对话框发送链一级入口（FUN_6f222600 → 发送对 0x6f2107d0/0x6f210800 →
/// 0x6f252400/0x6f252560 → 打包对；E-0178 收尾定案）。
pub const FN_DIALOG_ENTRY: u32 = 0x6f22_2600;

// ===== wire 载荷编解码（刀8；事实③载荷原语序的产品面） =====

/// 载荷值域（读原语四型；ArrayPrep 不入值域——读域语义未逐句沿留）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WireValue {
    Byte(u8),
    Word(u16),
    Dword(u32),
    Float(f32),
}

/// 载荷编解码错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WireError {
    /// 输入在字段中途耗尽（第 idx 个字段处缺 min_need 字节）。
    Truncated {
        idx: usize,
        need: usize,
        have: usize,
    },
    /// 输入在全部字段后仍有残余字节。
    Trailing(usize),
    /// ArrayPrep 字段（编解码面不解——SelectionModify/DefineControlGroup
    /// 的数组域读法未逐句，e0210.md 未决④关联）。
    ArrayPrepUnsupported,
}

impl std::fmt::Display for WireError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Truncated { idx, need, have } => {
                write!(f, "第 {idx} 字段截断（需 {need} 余 {have}）")
            }
            Self::Trailing(n) => write!(f, "载荷尾残余 {n}B"),
            Self::ArrayPrepUnsupported => write!(f, "ArrayPrep 域编解码沿留"),
        }
    }
}

impl std::error::Error for WireError {}

/// 按子码载荷序解码（读原语 LE：byte/word/dword/float IEEE 单精度）。
pub fn decode_payload(sub: u8, data: &[u8]) -> Result<Vec<WireValue>, WireError> {
    let fields = payload(sub);
    let mut out = Vec::with_capacity(fields.len());
    let mut pos = 0usize;
    for (idx, f) in fields.iter().enumerate() {
        let need = match f {
            WireField::Byte => 1,
            WireField::Word | WireField::ArrayPrep => 2,
            WireField::Dword | WireField::Float => 4,
        };
        let Some(slice) = data.get(pos..pos + need) else {
            return Err(WireError::Truncated {
                idx,
                need,
                have: data.len().saturating_sub(pos),
            });
        };
        match f {
            WireField::Byte => out.push(WireValue::Byte(slice[0])),
            WireField::Word => out.push(WireValue::Word(u16::from_le_bytes(
                slice.try_into().unwrap(),
            ))),
            WireField::Dword => out.push(WireValue::Dword(u32::from_le_bytes(
                slice.try_into().unwrap(),
            ))),
            WireField::Float => out.push(WireValue::Float(f32::from_le_bytes(
                slice.try_into().unwrap(),
            ))),
            WireField::ArrayPrep => return Err(WireError::ArrayPrepUnsupported),
        }
        pos += need;
    }
    if pos != data.len() {
        return Err(WireError::Trailing(data.len() - pos));
    }
    Ok(out)
}

/// 载荷序编码（`WireValue` 序须与 payload() 型序一致——型不匹配即编程错，
/// panic 语义；ArrayPrep 不支持）。
pub fn encode_payload(sub: u8, values: &[WireValue]) -> Result<Vec<u8>, WireError> {
    let fields = payload(sub);
    if fields.iter().any(|f| *f == WireField::ArrayPrep) {
        return Err(WireError::ArrayPrepUnsupported);
    }
    if values.len() != fields.len() {
        return Err(WireError::Truncated {
            idx: values.len(),
            need: fields.len(),
            have: values.len(),
        });
    }
    let mut out = Vec::with_capacity(payload_min_size(sub));
    for (v, f) in values.iter().zip(fields.iter()) {
        match (v, f) {
            (WireValue::Byte(b), WireField::Byte) => out.push(*b),
            (WireValue::Word(w), WireField::Word) => out.extend_from_slice(&w.to_le_bytes()),
            (WireValue::Dword(d), WireField::Dword) => out.extend_from_slice(&d.to_le_bytes()),
            (WireValue::Float(fl), WireField::Float) => out.extend_from_slice(&fl.to_le_bytes()),
            _ => unreachable!("值型与字段型不匹配（调用方契约）"),
        }
    }
    Ok(out)
}

// ===== 泵侧命令流解析（刀9；FUN_6f3086a0 循环结构的产品面） =====

/// 流内单条命令（子码+原始载荷）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamCommand {
    pub subcode: u8,
    pub payload: Vec<u8>,
}

/// 流解析终止原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamStop {
    /// 全部长度耗尽（正常）。
    Exhausted,
    /// 缺席子码 → default 退出整包循环（FUN_6f3086a0 switch default）。
    /// E-0210 刀G 定谳③（未决④ 前半收口）：default=**静默记录边界重同步**
    /// ——goto caseD_8→FUN_6f04de90 释放拷贝→`(*store vt+0x18)()` 队列推进
    /// →return 消费字节数；**非错误、无重扫**（外层 `[子码][N u16][载荷]`
    /// 定界保证下一记录起点）。ParseError（FUN_6f310e40）=越界守卫专用
    /// （游标越界→日志后 break），同走边界重同步——见文末刀F4 节。
    DefaultExit(u8),
}

/// 流解析错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamError {
    /// 记录长度门前置拒（len==0 不入循环）。
    EmptyRecord,
    /// 载荷在记录长度前截断。
    Overrun {
        subcode: u8,
        need: usize,
        left: usize,
    },
    /// ArrayPrep 变长族（SelectionModify/DefineControlGroup）——流推进
    /// 依赖读域语义，未逐句沿留。
    ArrayPrepUnsupported(u8),
}

/// 解析一条泵侧记录的命令串：`len!=0` 循环 `[子码][载荷]`；载荷固定长=
/// [`payload_min_size`]；缺席子码退出整包。`len` 为记录命令域长度（记录头
/// u32 的 `>>8 & 0xffff` 域——发送者/低 8 位域归记录层，不在本函数）。
/// 实时门（FUN_6f30e460，param_2==0 宿主层）与门后推进行为未证不入。
pub fn parse_command_stream(
    len: u16,
    data: &[u8],
) -> Result<(Vec<StreamCommand>, StreamStop), StreamError> {
    if len == 0 {
        return Err(StreamError::EmptyRecord);
    }
    if data.len() < len as usize {
        return Err(StreamError::Overrun {
            subcode: 0,
            need: len as usize,
            left: data.len(),
        });
    }
    let body = &data[..len as usize];
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < body.len() {
        let sub = body[pos];
        pos += 1;
        if is_pump_default(sub) {
            return Ok((out, StreamStop::DefaultExit(sub)));
        }
        if payload(sub).contains(&WireField::ArrayPrep) {
            return Err(StreamError::ArrayPrepUnsupported(sub));
        }
        let need = payload_min_size(sub);
        let Some(slice) = body.get(pos..pos + need) else {
            return Err(StreamError::Overrun {
                subcode: sub,
                need,
                left: body.len() - pos,
            });
        };
        pos += need;
        out.push(StreamCommand {
            subcode: sub,
            payload: slice.to_vec(),
        });
    }
    Ok((out, StreamStop::Exhausted))
}

// ===== 发送侧六带逐体归型（刀18；E-0210 未决③闭合） =====
//
// 证据面（docs/evidence/e0210.md 刀18 节）：
// - 表4 六带 67 体逐体反编译（raw `out-20261113023430-e0210d18-send1-cem9.json`
//   62 体 + job-d 5 体）：带体=「构造 CDataStore(FUN_6f2522a0)→写 this+0x14
//   子码字节(FUN_6f04dfa0)→家族序列化助手→发送原语 FUN_6f30f1b0」模板；
// - 序列化助手 65 体（raw `out-20261113023850-e0210d18-serializers-akpp.json`）；
// - 零桥构造扫描 `evidence/summaries/e0210d18-sendband.txt`（双跑同哈希）：
//   调用方栈对象码 imm32/vt 写位点（[D4]，严格窗=体起..调用点）；E8+E9 尾调边；
// - 宿主伪码（raw `out-20261113025928-e0210d18-xrefs-callers-yh85.json`）+
//   ctor 内码 imm32 字节直读（SyncStore 四 ctor 钉定）；
// - 收侧 case→读域体映射（e0210-commands.txt 表2/表3）对合族码。
// 未在六带的命令：0x01（仅 ESC 动态域带见调用方构造）、0x81/0x82/0x83
// （ReplayData 三族=泵录像捕获带 FUN_6f310b70/0x6f310c70，不经六带发送体）。

/// 发送带（表4 六带）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendBand {
    /// 打包带 0x6f24d990..0x6f24fa80（24 体，stride 0x170）。
    Pack,
    /// ESC 恢复带 0x6f27df60（1 体；子码=调用方传入域）。
    EscResume,
    /// 速度/恢复带 0x6f349xxx（5 体：GameSpeed/ReplayViewSpeed 增减+Unpause）。
    Speed,
    /// Cheat 带 0x6f35axxx（19 体：Cheat 0x20-0x32 全 19 族；wrapper 带 0x6f35a360..
    /// 0x6f35a6c0 经 E9 尾调传入 UI 对象）。
    Cheat,
    /// 杂项带 0x6f37cxxx（3 体：GameSpeed+Team×2）。
    Misc,
    /// Unit 大对象带 0x6f699xxx（15 体：Unit 族 0x10-0x1e 全 15 族）。
    Unit,
}

impl SendBand {
    pub const fn from_va(va: u32) -> SendBand {
        match va {
            0x6f24_d990..=0x6f24_fa80 => SendBand::Pack,
            0x6f27_df60 => SendBand::EscResume,
            0x6f34_9000..=0x6f34_9fff => SendBand::Speed,
            0x6f35_a000..=0x6f35_c0ff => SendBand::Cheat,
            0x6f37_c000..=0x6f37_dfff => SendBand::Misc,
            _ => SendBand::Unit,
        }
    }

    pub const fn count(self) -> usize {
        match self {
            SendBand::Pack => 24,
            SendBand::EscResume => 1,
            SendBand::Speed => 5,
            SendBand::Cheat => 19,
            SendBand::Misc => 3,
            SendBand::Unit => 15,
        }
    }
}

/// 归型强度（铁律证据面：码 imm32/vt 写/ctor 调用/pack shim 指向）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendTyping {
    /// 直证——近链调用方构造面，形态见 [`SendEvidence`]。
    Direct(SendEvidence),
    /// 形候选集收缩余项（序列化助手 shape+67 体全表余项；非直证，显式标注）。
    Collapsed(u8),
    /// 动态子码域（带体仅转发 this+0x14；子码=调用方构造传入）。
    DynamicDomain,
}

/// 直证形态（ctor_site 语义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendEvidence {
    /// ctor_site=调用方栈对象码 imm32 VA：Game.dll 直读 4B == `0x000a0000|子码`（LE）。
    CodeImm,
    /// ctor_site=家族 ctor 入口：入口起 64B 窗含 `0x000a0000|子码`（LE）。
    HostCtor,
    /// ctor_site=E8 调用位点（该字节==0xE8）：目标=家族 ctor 入口（note 记录）。
    CtorCall,
}

/// 发送路径行（表4 67 体逐体归型）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SendPath {
    pub body_va: u32,
    pub band: SendBand,
    pub typing: SendTyping,
    /// 命令（名+码）；DynamicDomain 行=None。
    pub command: Option<(&'static str, u8)>,
    /// 构造证据位点（语义随 SendEvidence；Collapsed/Dynamic 行=None）。
    pub ctor_site: Option<u32>,
    /// 家族序列化助手 VA（pack/序列化对）；无载荷体=None（2 体）。
    pub pack_call: Option<u32>,
    pub note: &'static str,
}

/// 67 发送体逐体归型表（表4 权威清单全序）。
pub const SEND_PATHS: [SendPath; 67] = [
    p(0x6f24d990, SendBand::Pack, Direct(CodeImm), Some(("AllyPing", 0x68)), Some(0x6f2522ff), Some(0x6f313b50), "调用方栈构造码imm32（写0xa0068@0x6f2522ff）"),
    p(0x6f24db00, SendBand::Pack, Collapsed(0x75), Some(("ArrowKey", 0x75)), None, Some(0x6f313b80), "形候选{0x03,0x75}（助手0x6f313b80=byte写@+0x18）；0x03已由0x6f37cf50码imm直证；0x75全表无他体→余项"),
    p(0x6f24dc70, SendBand::Pack, Direct(CodeImm), Some(("DialogButtonClick", 0x69)), Some(0x6f252436), Some(0x6f313ba0), "调用方栈构造码imm32（写0xa0069@0x6f252436）"),
    p(0x6f24dde0, SendBand::Pack, Direct(CodeImm), Some(("DialogClick", 0x6a)), Some(0x6f252596), Some(0x6f313be0), "调用方栈构造码imm32（写0xa006a@0x6f252596）"),
    p(0x6f24df50, SendBand::Pack, Direct(CodeImm), Some(("PlayerChatMatch", 0x60)), Some(0x6f2526fb), Some(0x6f313c20), "调用方栈构造码imm32（写0xa0060@0x6f2526fb）"),
    p(0x6f24e0c0, SendBand::Pack, Direct(CodeImm), Some(("PlayerEndCinematic", 0x61)), Some(0x6f2527bf), Some(0x6f313c50), "调用方栈构造码imm32（写0xa0061@0x6f2527bf）"),
    p(0x6f24e230, SendBand::Pack, Direct(CodeImm), Some(("ResumeTriggerExec", 0x62)), Some(0x6f252836), Some(0x6f313c60), "调用方栈构造码imm32（写0xa0062@0x6f252836）"),
    p(0x6f24e3a0, SendBand::Pack, Direct(CodeImm), Some(("Save", 0x06)), Some(0x6f25292b), Some(0x6f313760), "调用方栈构造码imm32（写0xa0006@0x6f25292b）"),
    p(0x6f24e510, SendBand::Pack, Direct(CodeImm), Some(("SaveDone", 0x07)), Some(0x6f251945), Some(0x6f313770), "调用方栈构造码imm32（写0xa0007@0x6f251945）"),
    p(0x6f24e680, SendBand::Pack, Direct(CodeImm), Some(("ShowSkill", 0x66)), Some(0x6f2529cf), Some(0x6f313c90), "调用方栈构造码imm32（写0xa0066@0x6f2529cf）"),
    p(0x6f24e7f0, SendBand::Pack, Direct(CodeImm), Some(("ShowSubmenu", 0x67)), Some(0x6f252a3f), Some(0x6f313ca0), "调用方栈构造码imm32（写0xa0067@0x6f252a3f）"),
    p(0x6f24e960, SendBand::Pack, Direct(CodeImm), Some(("SyncClearBoolean", 0x72)), Some(0x6f252ac2), Some(0x6f313ce0), "调用方栈构造码imm32（写0xa0072@0x6f252ac2）+vt写CNetCommandSyncClearBoolean@0x6f252afe"),
    p(0x6f24ead0, SendBand::Pack, Direct(CodeImm), Some(("SyncClearInteger", 0x70)), Some(0x6f252bb2), Some(0x6f313cf0), "调用方栈构造码imm32（写0xa0070@0x6f252bb2）+vt写CNetCommandSyncClearInteger@0x6f252bee"),
    p(0x6f24ec40, SendBand::Pack, Direct(CodeImm), Some(("SyncClearReal", 0x71)), Some(0x6f252ca2), Some(0x6f313d00), "调用方栈构造码imm32（写0xa0071@0x6f252ca2）+vt写CNetCommandSyncClearReal@0x6f252cde"),
    p(0x6f24edb0, SendBand::Pack, Direct(CodeImm), Some(("SyncClearString", 0x74)), Some(0x6f252d92), None, "调用方栈构造码imm32（写0xa0074@0x6f252d92）+vt写CNetCommandSyncClearString@0x6f252dce"),
    p(0x6f24ef10, SendBand::Pack, Direct(CodeImm), Some(("SyncClearUnit", 0x73)), Some(0x6f252e82), Some(0x6f313d20), "调用方栈构造码imm32（写0xa0073@0x6f252e82）+vt写CNetCommandSyncClearUnit@0x6f252ebe"),
    p(0x6f24f080, SendBand::Pack, Direct(CtorCall), Some(("SyncStoreBoolean", 0x6d)), Some(0x6f252f6b), Some(0x6f313d30), "E8调CNetCommandSyncStoreBoolean ctor入口0x6f250110（ctor调紧邻发送调用）"),
    p(0x6f24f1f0, SendBand::Pack, Direct(HostCtor), Some(("SyncStoreInteger", 0x6b)), Some(0x6f250180), Some(0x6f313d50), "宿主0x6f252ff0调SyncStoreInteger ctor 0x6f250180（码0xa006b直读@0x6f25018c）"),
    p(0x6f24f360, SendBand::Pack, Direct(HostCtor), Some(("SyncStoreReal", 0x6c)), Some(0x6f2501f0), Some(0x6f313d70), "宿主0x6f2530b0调SyncStoreReal ctor 0x6f2501f0（码0xa006c直读@0x6f2501fc）"),
    p(0x6f24f4d0, SendBand::Pack, Direct(HostCtor), Some(("SyncStoreString", 0x6f)), Some(0x6f250260), None, "宿主0x6f253170调SyncStoreString ctor 0x6f250260（码0xa006f直读@0x6f250295）；SyncStore族五类型同型Store+Clear对"),
    p(0x6f24f630, SendBand::Pack, Direct(HostCtor), Some(("SyncStoreUnit", 0x6e)), Some(0x6f250330), Some(0x6f313dc0), "宿主0x6f253260调SyncStoreUnit ctor 0x6f250330（码0xa006e直读@0x6f250343）"),
    p(0x6f24f7a0, SendBand::Pack, Direct(CodeImm), Some(("TrackableHit", 0x64)), Some(0x6f2533b3), Some(0x6f313e00), "调用方栈构造码imm32（写0xa0064@0x6f2533b3）"),
    p(0x6f24f910, SendBand::Pack, Direct(CodeImm), Some(("TrackableTrack", 0x65)), Some(0x6f2534a3), Some(0x6f313e20), "调用方栈构造码imm32（写0xa0065@0x6f2534a3）"),
    p(0x6f24fa80, SendBand::Pack, Direct(CodeImm), Some(("TriggerSyncReady", 0x63)), Some(0x6f253593), Some(0x6f313e40), "调用方栈构造码imm32（写0xa0063@0x6f253593）"),
    p(0x6f27df60, SendBand::EscResume, DynamicDomain, None, None, Some(0x6f313750), "子码=调用方传入（0x6f38ba80栈构造0xa0001@0x6f38bb22+子码0x01@0x6f38bb34；8调用方含E-0192 MainPanel case0=0x6f3a53b0）"),
    p(0x6f3490f0, SendBand::Speed, Direct(CtorCall), Some(("GameSpeedDecrement", 0x05)), Some(0x6f3513a4), Some(0x6f313730), "E8调CNetCommandGameSpeedDecrement ctor入口0x6f300990（ctor调紧邻发送调用）"),
    p(0x6f349260, SendBand::Speed, Direct(CtorCall), Some(("GameSpeedIncrement", 0x04)), Some(0x6f35143e), Some(0x6f313740), "E8调CNetCommandGameSpeedIncrement ctor入口0x6f3009d0（ctor调紧邻发送调用）"),
    p(0x6f3493d0, SendBand::Speed, Direct(CtorCall), Some(("ReplayViewSpeedDecrement", 0x85)), Some(0x6f351354), Some(0x6f314d20), "E8调CNetCommandReplayViewSpeedDecrement ctor入口0x6f300b30（ctor调紧邻发送调用）"),
    p(0x6f349540, SendBand::Speed, Direct(CtorCall), Some(("ReplayViewSpeedIncrement", 0x84)), Some(0x6f3513f8), Some(0x6f314d30), "E8调CNetCommandReplayViewSpeedIncrement ctor入口0x6f300b70（ctor调紧邻发送调用）"),
    p(0x6f3496b0, SendBand::Speed, Direct(CodeImm), Some(("Unpause", 0x02)), Some(0x6f390850), Some(0x6f313780), "调用方栈构造码imm32（写0xa0002@0x6f390850）"),
    p(0x6f35a6f0, SendBand::Cheat, Direct(CodeImm), Some(("CheatCooldown", 0x20)), Some(0x6f35d76f), Some(0x6f314960), "调用方栈构造码imm32（写0xa0020@0x6f35d76f）"),
    p(0x6f35a860, SendBand::Cheat, Direct(CodeImm), Some(("CheatCritter", 0x21)), Some(0x6f35df43), Some(0x6f314970), "调用方栈构造码imm32（写0xa0021@0x6f35df43）"),
    p(0x6f35a9d0, SendBand::Cheat, Direct(CodeImm), Some(("CheatDefeat", 0x22)), Some(0x6f35d7df), Some(0x6f314990), "调用方栈构造码imm32（写0xa0022@0x6f35d7df）"),
    p(0x6f35ab40, SendBand::Cheat, Direct(CodeImm), Some(("CheatFastBuild", 0x23)), Some(0x6f35d84f), Some(0x6f3149a0), "调用方栈构造码imm32（写0xa0023@0x6f35d84f）"),
    p(0x6f35acb0, SendBand::Cheat, Direct(CodeImm), Some(("CheatFastDeath", 0x24)), Some(0x6f35d8bf), Some(0x6f3149b0), "调用方栈构造码imm32（写0xa0024@0x6f35d8bf）"),
    p(0x6f35ae20, SendBand::Cheat, Direct(CodeImm), Some(("CheatFood", 0x25)), Some(0x6f35d92f), Some(0x6f3149c0), "调用方栈构造码imm32（写0xa0025@0x6f35d92f）"),
    p(0x6f35af90, SendBand::Cheat, Direct(CodeImm), Some(("CheatGod", 0x26)), Some(0x6f35d99f), Some(0x6f3149d0), "调用方栈构造码imm32（写0xa0026@0x6f35d99f）"),
    p(0x6f35b100, SendBand::Cheat, Direct(CodeImm), Some(("CheatGold", 0x27)), Some(0x6f35dda3), Some(0x6f3149e0), "调用方栈构造码imm32（写0xa0027@0x6f35dda3）"),
    p(0x6f35b270, SendBand::Cheat, Direct(CodeImm), Some(("CheatLumber", 0x28)), Some(0x6f35de33), Some(0x6f314a00), "调用方栈构造码imm32（写0xa0028@0x6f35de33）"),
    p(0x6f35b3e0, SendBand::Cheat, Direct(CodeImm), Some(("CheatMana", 0x29)), Some(0x6f35da0f), Some(0x6f314a20), "调用方栈构造码imm32（写0xa0029@0x6f35da0f）"),
    p(0x6f35b550, SendBand::Cheat, Direct(CodeImm), Some(("CheatNoDefeat", 0x2a)), Some(0x6f35da7f), Some(0x6f314a30), "调用方栈构造码imm32（写0xa002a@0x6f35da7f）"),
    p(0x6f35b6c0, SendBand::Cheat, Direct(CodeImm), Some(("CheatNoVictory", 0x2b)), Some(0x6f35daef), Some(0x6f314a40), "调用方栈构造码imm32（写0xa002b@0x6f35daef）"),
    p(0x6f35b830, SendBand::Cheat, Direct(CodeImm), Some(("CheatResearch", 0x2c)), Some(0x6f35db5f), Some(0x6f314a70), "调用方栈构造码imm32（写0xa002c@0x6f35db5f）"),
    p(0x6f35b9a0, SendBand::Cheat, Direct(CodeImm), Some(("CheatResources", 0x2d)), Some(0x6f35dec3), Some(0x6f314a80), "调用方栈构造码imm32（写0xa002d@0x6f35dec3）"),
    p(0x6f35bb10, SendBand::Cheat, Collapsed(0x2e), Some(("CheatSetTOD", 0x2e)), None, Some(0x6f314aa0), "形候选{0x2e,0x6c}（助手0x6f314aa0=float写）；0x6c已由0x6f24f360归；0x2e=Cheat带0x20-0x32唯一余项"),
    p(0x6f35bc80, SendBand::Cheat, Direct(CodeImm), Some(("CheatShowMap", 0x2f)), Some(0x6f35dbcf), Some(0x6f314ab0), "调用方栈构造码imm32（写0xa002f@0x6f35dbcf）"),
    p(0x6f35bdf0, SendBand::Cheat, Direct(CodeImm), Some(("CheatTechTree", 0x30)), Some(0x6f35dc3f), Some(0x6f314ac0), "调用方栈构造码imm32（写0xa0030@0x6f35dc3f）"),
    p(0x6f35bf60, SendBand::Cheat, Direct(CodeImm), Some(("CheatUpgrade", 0x31)), Some(0x6f35dcaf), Some(0x6f314ad0), "调用方栈构造码imm32（写0xa0031@0x6f35dcaf）"),
    p(0x6f35c0d0, SendBand::Cheat, Direct(CodeImm), Some(("CheatVictory", 0x32)), Some(0x6f35dd1f), Some(0x6f314ae0), "调用方栈构造码imm32（写0xa0032@0x6f35dd1f）"),
    p(0x6f37cf50, SendBand::Misc, Direct(CodeImm), Some(("GameSpeed", 0x03)), Some(0x6f3ae296), Some(0x6f313710), "调用方栈构造码imm32（写0xa0003@0x6f3ae296）"),
    p(0x6f37d0c0, SendBand::Misc, Direct(CodeImm), Some(("TeamChangeAlliance", 0x50)), Some(0x6f38dda2), Some(0x6f314b60), "调用方栈构造码imm32（写0xa0050@0x6f38dda2）"),
    p(0x6f37d230, SendBand::Misc, Direct(CodeImm), Some(("TeamTradeResources", 0x51)), Some(0x6f38de29), Some(0x6f314b80), "调用方栈构造码imm32（写0xa0051@0x6f38de29；宿主0x6f38dbf0同体双码imm50/51按邻位分派）"),
    p(0x6f699950, SendBand::Unit, Direct(CodeImm), Some(("ReviveCancel", 0x1d)), Some(0x6f69f73f), Some(0x6f3142c0), "调用方栈构造码imm32（写0xa001d@0x6f69f73f）"),
    p(0x6f699ac0, SendBand::Unit, Direct(CodeImm), Some(("SelectableSelectionModify", 0x1c)), Some(0x6f69f97f), Some(0x6f3142e0), "调用方栈构造码imm32（写0xa001c@0x6f69f97f）"),
    p(0x6f699c30, SendBand::Unit, Direct(CodeImm), Some(("TrainCancel", 0x1e)), Some(0x6f69fc6f), Some(0x6f314310), "调用方栈构造码imm32（写0xa001e@0x6f69fc6f）"),
    p(0x6f699da0, SendBand::Unit, Collapsed(0x17), Some(("UnitDefineControlGroup", 0x17)), None, Some(0x6f314340), "ArrayPrep形={0x16,0x17}（助手0x6f314340=byte+count+数组对）；0x16已由0x6f69ad70码imm直证→余项"),
    p(0x6f699f10, SendBand::Unit, Direct(CodeImm), Some(("UnitOrderBasic", 0x10)), Some(0x6f69ffcf), Some(0x6f3143a0), "调用方栈构造码imm32（写0xa0010@0x6f69ffcf）"),
    p(0x6f69a080, SendBand::Unit, Direct(CodeImm), Some(("UnitOrderTargetImage2", 0x13)), Some(0x6f69fdcf), Some(0x6f3143e0), "调用方栈构造码imm32（写0xa0013@0x6f69fdcf）"),
    p(0x6f69a1f0, SendBand::Unit, Direct(CodeImm), Some(("UnitOrderTargetImage", 0x12)), Some(0x6f69fedf), Some(0x6f314410), "调用方栈构造码imm32（写0xa0012@0x6f69fedf）"),
    p(0x6f69a360, SendBand::Unit, Direct(CodeImm), Some(("UnitOrderTargetImageFogged2", 0x15)), Some(0x6f6a02df), Some(0x6f314440), "调用方栈构造码imm32（写0xa0015@0x6f6a02df）"),
    p(0x6f69a4d0, SendBand::Unit, Direct(CodeImm), Some(("UnitOrderTargetImageFogged", 0x14)), Some(0x6f6a01af), Some(0x6f314470), "调用方栈构造码imm32（写0xa0014@0x6f6a01af）"),
    p(0x6f69a640, SendBand::Unit, Collapsed(0x11), Some(("UnitOrderTargetPoint", 0x11)), None, Some(0x6f3144c0), "0x6f699带=Unit族0x10-0x1e恰15族15体，14族码imm直证；助手0x6f3144c0=Basic域+2float写→Unit族余项"),
    p(0x6f69a7b0, SendBand::Unit, Direct(CodeImm), Some(("UnitRefreshSubGroup", 0x1a)), Some(0x6f69fbff), Some(0x6f3144f0), "调用方栈构造码imm32（写0xa001a@0x6f69fbff）"),
    p(0x6f69a920, SendBand::Unit, Direct(CodeImm), Some(("UnitSelectControlGroup", 0x18)), Some(0x6f69f8ff), Some(0x6f314500), "调用方栈构造码imm32（写0xa0018@0x6f69f8ff）"),
    p(0x6f69aa90, SendBand::Unit, Direct(CodeImm), Some(("UnitSelectSubGroup", 0x19)), Some(0x6f69fb6f), Some(0x6f314530), "调用方栈构造码imm32（写0xa0019@0x6f69fb6f）"),
    p(0x6f69ac00, SendBand::Unit, Direct(CodeImm), Some(("UnitSelectionEvent", 0x1b)), Some(0x6f69faef), Some(0x6f314560), "调用方栈构造码imm32（写0xa001b@0x6f69faef）"),
    p(0x6f69ad70, SendBand::Unit, Direct(CodeImm), Some(("UnitSelectionModify", 0x16)), Some(0x6f69fa02), Some(0x6f314590), "调用方栈构造码imm32（写0xa0016@0x6f69fa02）"),
];

/// 表行构造简写（表内专用）。
#[allow(clippy::too_many_arguments)]
const fn p(
    body_va: u32,
    band: SendBand,
    typing: SendTyping,
    command: Option<(&'static str, u8)>,
    ctor_site: Option<u32>,
    pack_call: Option<u32>,
    note: &'static str,
) -> SendPath {
    SendPath {
        body_va,
        band,
        typing,
        command,
        ctor_site,
        pack_call,
        note,
    }
}

use SendEvidence::{CodeImm, CtorCall, HostCtor};
use SendTyping::{Collapsed, Direct, DynamicDomain};

/// 按命令子码查发送路径（0x81/0x82/0x83 无六带发送体→空；0x01=ESC 动态域行）。
pub fn send_path_by_command(sub: u8) -> impl Iterator<Item = &'static SendPath> {
    SEND_PATHS
        .iter()
        .filter(move |path| matches!(path.command, Some((_, s)) if s == sub))
}

/// 按发送体 VA 查路径行。
pub fn send_body_path(body_va: u32) -> Option<&'static SendPath> {
    SEND_PATHS.iter().find(|path| path.body_va == body_va)
}

// ===== 命令泵→fire 接线（刀D，2026-11-13；E-0210 事实②+E-0178 H3+E-0219 定谳② 消费） =====
//
// 分发序（E-0178 H3 定案，E-0210 事实② 扩全）：泵 FUN_6f3086a0（批文法
// E-0219 定谳②：`[发送者键 byte][命令流长 u16 LE][命令流 len 字节]`，键经
// FUN_6f30c590 哈希查出发送者字节——机制未证 e0219 u3）→ 逐命令
// `switch(子码)` → case 体（表2：shim 体内栈构造→读域体→`param_4==0` 门→
// fire 尾；Sync 大对象族=带内 ctor→读域→门→fire→dtor）→ fire 尾（日志带 +
// `[obj+0x15]!=-1` 发送者门 → FUN_6f30ada0）→ 双成员 fire：成员 +0x4 与
// +0x10 各自 `→vt+0x10`（槽4）虚调命令对象，**两成员恒皆调**，返回
// `iVar2!=0 || iVar1!=0`（raw 体级：两调用均求值——E-0178 摘要「||」为
// 返回值语义，非短路）。
//
// 实时门（仅 param_2==0 分支；FUN_6f30e460 体级 raw=job e0210-b-send）：
// 返回 true=弃/false=放（shim `param_4==0` 才 fire）——
// - {0x62,0x68,0x69,0x6a} 恒放；
// - {0x01,0x02,0x06} 仅当 `FUN_6f249330()==0`（[env+0x2a8] 惰门）放；
// - 其余恒弃；
// - 前置支：`[env+0x270]==1 ∧ FUN_6f039860()==0` → 恒放（**全放行**；
//   两成分各自语义未证，落 [`GateEnv::admit_all`]）。
// 泵内两条强弃带（raw 泵体在档：e0210-a-consume/e0178-d raw；e0210.md
// 事实② 蒸馏未含，差量登记未决）：`env+0x2dd≠-1` → 单位族集
// {0x01,0x10..0x15,0x1d,0x1e} 强弃；`env+0x1c74≠0` → Cheat 带 0x20..=0x32
// 强弃。发送者≥0x0d（玩家域外）恒弃；fire 尾发送者==-1 恒不 fire。
// param_2!=0 分支无实时门（case 0x81/0x82 的 `param_2==1∧发送者==0` 录像
// 捕获带 FUN_6f310b70/0x6f310c70 语义未证沿留）。泵入口门（`param_2!=0 ∨
// DAT_6fbe4238!=0`）与批头探测循环=宿主层，不入本面（未决②关联）。

/// fire 终端（E-0178 H3/E-0210 事实②）：双成员 fire 体
/// （`(*(this+4)→vt+0x10)(obj)`、`(*(this+0x10)→vt+0x10)(obj)` 恒皆调）。
pub const FN_FIRE_TERMINAL: u32 = 0x6f30_ada0;
/// 批头 dword→发送者字节解析（E-0210 事实②：哈希桶记录 +0x36；机制未证
/// e0219 u3——本面以「已解析发送者」为输入）。
pub const FN_SENDER_RESOLVE: u32 = 0x6f30_c590;
/// ParseError 日志体（`"CNetObserver::ParseError (%s)\n"`，E-0178 H3）。
pub const FN_PARSE_ERROR: u32 = 0x6f31_0e40;
/// 玩家域上限（泵 raw：`(byte)发送者 < 0x0d` 门；FUN_6f1c3330 槽表域 0..0xc，
/// E-0109/E-0145 消息码族同锚）。
pub const SENDER_PLAYER_DOMAIN: u8 = 0x0d;
/// 发送者未置位哨兵（fire 尾 `[obj+0x15]!=-1` 玩家门；命令对象 ctor
/// +0x15 初始化为 -1——E-0178 H3 构造体字节定案）。
pub const SENDER_UNSET: u8 = 0xff;
/// 泵内强弃带一（raw 泵体：`env+0x2dd≠-1` 时按下集强弃；业务名未证）。
pub const UNIT_ORDER_SUPPRESS_SET: [u8; 9] = [0x01, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x1d, 0x1e];
/// 泵内强弃带二（raw 泵体：`env+0x1c74≠0` 时 `(子码-0x20)<0x13` 字节域
/// = Cheat 带 0x20..=0x32 强弃；业务名未证）。
pub const CHEAT_SUPPRESS_BAND: std::ops::RangeInclusive<u8> = 0x20..=0x32;

/// 泵 case 分支行（表2 全表：case→shim→类→栈 ctor→读域→fire 尾→dtor）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PumpArm {
    pub subcode: u8,
    /// RTTI 类名（表1/表2 类列）。
    pub class: &'static str,
    /// case 体 VA：64 shim 行=shim 入口；内联 4 行=泵 case 段助体（表2 尾注）。
    pub case_va: u32,
    /// 表2 内联构造 4 分支（0x06/0x81/0x82/0x83——构造+读域+fire 内联于泵体）。
    pub inline_ctor: bool,
    /// Sync 大对象族带内栈 ctor（表2 栈ctor 列；0=无）。
    pub sync_ctor_va: u32,
    /// 读域体（表2 读域列；内联 4 行=0。0x69/0x6a 由 E-0178 H3 补档：
    /// FUN_6f3137f0/0x6f313830 四字段 dword 读——表2 记 "?" 的互补）。
    pub read_body_va: u32,
    /// fire 尾（表2 fire 列；内联 4 行=0）。
    pub fire_tail_va: u32,
    /// dtor（仅 Sync 大对象族 FUN_6f2033xx；0=无）。
    pub dtor_va: u32,
}

/// 表行构造简写（表内专用）。
const fn pa(
    subcode: u8,
    class: &'static str,
    case_va: u32,
    inline_ctor: bool,
    sync_ctor_va: u32,
    read_body_va: u32,
    fire_tail_va: u32,
    dtor_va: u32,
) -> PumpArm {
    PumpArm {
        subcode,
        class,
        case_va,
        inline_ctor,
        sync_ctor_va,
        read_body_va,
        fire_tail_va,
        dtor_va,
    }
}

/// 泵 68 分支全表（表2；64 shim + 4 内联 = 70 码 − SyncString×2 收侧不派发）。
/// 排版=表2 逐行对照单行形态（rustfmt 数组一致性会炸开长行，跳过格式化）。
#[rustfmt::skip]
pub const PUMP_ARMS: [PumpArm; 68] = [
    pa(0x01, "CNetCommandPause", 0x6f2f_a430, false, 0, 0x6f31_36b0, 0x6f2f_cf10, 0),
    pa(0x02, "CNetCommandUnpause", 0x6f2f_c310, false, 0, 0x6f31_3700, 0x6f2f_d890, 0),
    pa(0x03, "CNetCommandGameSpeed", 0x6f2f_a1f0, false, 0, 0x6f31_3680, 0x6f2f_ce50, 0),
    pa(0x04, "CNetCommandGameSpeedIncrement", 0x6f2f_a370, false, 0, 0x6f31_36a0, 0x6f2f_ced0, 0),
    pa(0x05, "CNetCommandGameSpeedDecrement", 0x6f2f_a2b0, false, 0, 0x6f31_3690, 0x6f2f_ce90, 0),
    pa(0x06, "CNetCommandSave", 0x6f31_36c0, true, 0, 0, 0, 0),
    pa(0x07, "CNetCommandSaveDone", 0x6f2f_a9c0, false, 0, 0x6f31_36f0, 0x6f2f_d110, 0),
    pa(0x10, "CNetCommandUnitOrderBasic", 0x6f2f_b960, false, 0, 0x6f31_4070, 0x6f2f_d5d0, 0),
    pa(0x11, "CNetCommandUnitOrderTargetPoint", 0x6f2f_be30, false, 0, 0x6f31_4190, 0x6f2f_d710, 0),
    pa(0x12, "CNetCommandUnitOrderTargetImage", 0x6f2f_bb30, false, 0, 0x6f31_40e0, 0x6f2f_d650, 0),
    pa(0x13, "CNetCommandUnitOrderTargetImage2", 0x6f2f_ba30, false, 0, 0x6f31_40b0, 0x6f2f_d610, 0),
    pa(0x14, "CNetCommandUnitOrderTargetImageFogged", 0x6f2f_bd30, false, 0, 0x6f31_4140, 0x6f2f_d6d0, 0),
    pa(0x15, "CNetCommandUnitOrderTargetImageFogged2", 0x6f2f_bc20, false, 0, 0x6f31_4110, 0x6f2f_d690, 0),
    pa(0x16, "CNetCommandUnitSelectionModify", 0x6f2f_c230, false, 0, 0x6f31_4250, 0x6f2f_d850, 0),
    pa(0x17, "CNetCommandUnitDefineControlGroup", 0x6f2f_b880, false, 0, 0x6f31_4000, 0x6f2f_d590, 0),
    pa(0x18, "CNetCommandUnitSelectControlGroup", 0x6f2f_bfd0, false, 0, 0x6f31_41d0, 0x6f2f_d790, 0),
    pa(0x19, "CNetCommandUnitSelectSubGroup", 0x6f2f_c090, false, 0, 0x6f31_41f0, 0x6f2f_d7d0, 0),
    pa(0x1a, "CNetCommandUnitRefreshSubGroup", 0x6f2f_bf10, false, 0, 0x6f31_41c0, 0x6f2f_d750, 0),
    pa(0x1b, "CNetCommandUnitSelectionEvent", 0x6f2f_c160, false, 0, 0x6f31_4220, 0x6f2f_d810, 0),
    pa(0x1c, "CNetCommandSelectableSelectionModify", 0x6f2f_aa80, false, 0, 0x6f31_3fa0, 0x6f2f_d150, 0),
    pa(0x1d, "CNetCommandReviveCancel", 0x6f2f_a8f0, false, 0, 0x6f31_3f80, 0x6f2f_d090, 0),
    pa(0x1e, "CNetCommandTrainCancel", 0x6f2f_b6f0, false, 0, 0x6f31_3fd0, 0x6f2f_d510, 0),
    pa(0x20, "CNetCommandCheatCooldown", 0x6f2f_91e0, false, 0, 0x6f31_47c0, 0x6f2f_c910, 0),
    pa(0x21, "CNetCommandCheatCritter", 0x6f2f_92a0, false, 0, 0x6f31_47d0, 0x6f2f_c950, 0),
    pa(0x22, "CNetCommandCheatDefeat", 0x6f2f_9370, false, 0, 0x6f31_47f0, 0x6f2f_c990, 0),
    pa(0x23, "CNetCommandCheatFastBuild", 0x6f2f_9430, false, 0, 0x6f31_4800, 0x6f2f_c9d0, 0),
    pa(0x24, "CNetCommandCheatFastDeath", 0x6f2f_94f0, false, 0, 0x6f31_4810, 0x6f2f_ca10, 0),
    pa(0x25, "CNetCommandCheatFood", 0x6f2f_95b0, false, 0, 0x6f31_4820, 0x6f2f_ca50, 0),
    pa(0x26, "CNetCommandCheatGod", 0x6f2f_9670, false, 0, 0x6f31_4830, 0x6f2f_ca90, 0),
    pa(0x27, "CNetCommandCheatGold", 0x6f2f_9730, false, 0, 0x6f31_4840, 0x6f2f_cad0, 0),
    pa(0x28, "CNetCommandCheatLumber", 0x6f2f_97f0, false, 0, 0x6f31_4860, 0x6f2f_cb10, 0),
    pa(0x29, "CNetCommandCheatMana", 0x6f2f_98b0, false, 0, 0x6f31_4880, 0x6f2f_cb50, 0),
    pa(0x2a, "CNetCommandCheatNoDefeat", 0x6f2f_9970, false, 0, 0x6f31_4890, 0x6f2f_cb90, 0),
    pa(0x2b, "CNetCommandCheatNoVictory", 0x6f2f_9a30, false, 0, 0x6f31_48a0, 0x6f2f_cbd0, 0),
    pa(0x2c, "CNetCommandCheatResearch", 0x6f2f_9af0, false, 0, 0x6f31_48d0, 0x6f2f_cc10, 0),
    pa(0x2d, "CNetCommandCheatResources", 0x6f2f_9bb0, false, 0, 0x6f31_48e0, 0x6f2f_cc50, 0),
    pa(0x2e, "CNetCommandCheatSetTOD", 0x6f2f_9c70, false, 0, 0x6f31_4900, 0x6f2f_cc90, 0),
    pa(0x2f, "CNetCommandCheatShowMap", 0x6f2f_9d30, false, 0, 0x6f31_4910, 0x6f2f_ccd0, 0),
    pa(0x30, "CNetCommandCheatTechTree", 0x6f2f_9df0, false, 0, 0x6f31_4920, 0x6f2f_cd10, 0),
    pa(0x31, "CNetCommandCheatUpgrade", 0x6f2f_9eb0, false, 0, 0x6f31_4930, 0x6f2f_cd50, 0),
    pa(0x32, "CNetCommandCheatVictory", 0x6f2f_9f70, false, 0, 0x6f31_4940, 0x6f2f_cd90, 0),
    pa(0x50, "CNetCommandTeamChangeAlliance", 0x6f2f_b3c0, false, 0, 0x6f31_4b00, 0x6f2f_d410, 0),
    pa(0x51, "CNetCommandTeamTradeResources", 0x6f2f_b480, false, 0, 0x6f31_4b20, 0x6f2f_d450, 0),
    pa(0x60, "CNetCommandPlayerChatMatch", 0x6f2f_a4f0, false, 0, 0x6f31_3870, 0x6f2f_cf50, 0),
    pa(0x61, "CNetCommandPlayerEndCinematic", 0x6f2f_a5e0, false, 0, 0x6f31_38b0, 0x6f2f_cf90, 0),
    pa(0x62, "CNetCommandResumeTriggerExec", 0x6f2f_a820, false, 0, 0x6f31_38c0, 0x6f2f_d050, 0),
    pa(0x63, "CNetCommandTriggerSyncReady", 0x6f2f_b7b0, false, 0, 0x6f31_3b10, 0x6f2f_d550, 0),
    pa(0x64, "CNetCommandTrackableHit", 0x6f2f_b550, false, 0, 0x6f31_3ad0, 0x6f2f_d490, 0),
    pa(0x65, "CNetCommandTrackableTrack", 0x6f2f_b620, false, 0, 0x6f31_3af0, 0x6f2f_d4d0, 0),
    pa(0x66, "CNetCommandShowSkill", 0x6f2f_ab50, false, 0, 0x6f31_38f0, 0x6f2f_d190, 0),
    pa(0x67, "CNetCommandShowSubmenu", 0x6f2f_ac10, false, 0, 0x6f31_3900, 0x6f2f_d1d0, 0),
    pa(0x68, "CNetCommandAllyPing", 0x6f2f_9050, false, 0, 0x6f31_37b0, 0x6f2f_c890, 0),
    pa(0x69, "CNetCommandDialogButtonClick", 0x6f2f_a030, false, 0, 0x6f31_37f0, 0x6f2f_cdd0, 0),
    pa(0x6a, "CNetCommandDialogClick", 0x6f2f_a110, false, 0, 0x6f31_3830, 0x6f2f_ce10, 0),
    pa(0x6b, "CNetCommandSyncStoreInteger", 0x6f2f_b150, false, 0x6f25_0180, 0x6f31_39f0, 0x6f2f_d350, 0x6f20_33f0),
    pa(0x6c, "CNetCommandSyncStoreReal", 0x6f2f_b210, false, 0x6f25_01f0, 0x6f31_3a10, 0x6f2f_d390, 0x6f20_3480),
    pa(0x6d, "CNetCommandSyncStoreBoolean", 0x6f2f_b090, false, 0x6f25_0110, 0x6f31_39d0, 0x6f2f_d310, 0x6f20_3360),
    pa(0x6e, "CNetCommandSyncStoreUnit", 0x6f2f_b2d0, false, 0x6f25_0330, 0x6f31_3a90, 0x6f2f_d3d0, 0x6f20_35a0),
    pa(0x70, "CNetCommandSyncClearInteger", 0x6f2f_adc0, false, 0, 0x6f31_3990, 0x6f2f_d250, 0),
    pa(0x71, "CNetCommandSyncClearReal", 0x6f2f_aeb0, false, 0, 0x6f31_39a0, 0x6f2f_d290, 0),
    pa(0x72, "CNetCommandSyncClearBoolean", 0x6f2f_acd0, false, 0, 0x6f31_3980, 0x6f2f_d210, 0),
    pa(0x73, "CNetCommandSyncClearUnit", 0x6f2f_afa0, false, 0, 0x6f31_39c0, 0x6f2f_d2d0, 0),
    pa(0x75, "CNetCommandArrowKey", 0x6f2f_9120, false, 0, 0x6f31_37e0, 0x6f2f_c8d0, 0),
    pa(0x81, "CNetCommandReplayDataUncompressed", 0x6f31_4c70, true, 0, 0, 0, 0),
    pa(0x82, "CNetCommandReplayDataCompressed", 0x6f31_4c50, true, 0, 0, 0, 0),
    pa(0x83, "CNetCommandReplayDataDone", 0x6f31_4c60, true, 0, 0, 0, 0),
    pa(0x84, "CNetCommandReplayViewSpeedIncrement", 0x6f2f_a760, false, 0, 0x6f31_4c90, 0x6f2f_d010, 0),
    pa(0x85, "CNetCommandReplayViewSpeedDecrement", 0x6f2f_a6a0, false, 0, 0x6f31_4c80, 0x6f2f_cfd0, 0),
];

/// 按子码查泵分支行（缺席子码=None——switch default 退整包语义）。
pub fn pump_arm(sub: u8) -> Option<&'static PumpArm> {
    PUMP_ARMS.iter().find(|arm| arm.subcode == sub)
}

/// 按子码查命令名（COMMANDS 表查询；缺席子码=None）。
pub fn command_name(sub: u8) -> Option<&'static str> {
    COMMANDS.iter().find(|(s, _)| *s == sub).map(|(_, n)| *n)
}

// ---- 观察者面（FUN_6f30ada0 双成员 fire 的产品侧） ----

/// fire 进观察者的命令对象产品面（命令对象布局的值域投影：
/// 子码/+0x08 命令码/+0x15 发送者/读域值——对象偏移面见 [`obj_layout`]）。
#[derive(Debug, Clone, PartialEq)]
pub struct CommandDispatch {
    pub subcode: u8,
    pub name: &'static str,
    /// 命令码 dword（`0x000a0000|子码`）。
    pub code: u32,
    /// 发送者字节（批头解析出的记录发送者）。
    pub sender: u8,
    /// 读域值（[`payload`] 序解码）。
    pub values: Vec<WireValue>,
}

/// 网络命令观察者（FUN_6f30ada0 成员 `→vt+0x10`（槽4）虚调的产品面——
/// CAgent 槽5 fire 公共入口 FUN_6f056300 家族同机制，E-0178/E-0102）。
/// 返回值=handled 位（FUN_6f30ada0 返回 `iVar2||iVar1` 的成员贡献）。
pub trait NetCommandObserver {
    fn on_net_command(&mut self, cmd: &CommandDispatch) -> bool;
}

/// 观察者成员位（FUN_6f30ada0 的 +0x4/+0x10 两成员）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObserverSlot {
    /// 成员一（this+0x4）。
    MemberA,
    /// 成员二（this+0x10）。
    MemberB,
}

/// 观察者对（FUN_6f30ada0 的双成员宿主；两成员**恒皆调**、无短路——
/// raw 体级两调用均求值，返回或）。成员缺位=产品侧未注册（引擎成员恒在），
/// 该成员按未处理（false）计。
#[derive(Default)]
pub struct ObserverPair {
    member_a: Option<Box<dyn NetCommandObserver>>,
    member_b: Option<Box<dyn NetCommandObserver>>,
}

impl ObserverPair {
    pub fn new() -> Self {
        Self::default()
    }

    /// 注册成员（顶替旧者并返回）。
    pub fn subscribe(
        &mut self,
        slot: ObserverSlot,
        observer: Box<dyn NetCommandObserver>,
    ) -> Option<Box<dyn NetCommandObserver>> {
        let cell = match slot {
            ObserverSlot::MemberA => &mut self.member_a,
            ObserverSlot::MemberB => &mut self.member_b,
        };
        cell.replace(observer)
    }

    pub fn is_subscribed(&self, slot: ObserverSlot) -> bool {
        match slot {
            ObserverSlot::MemberA => self.member_a.is_some(),
            ObserverSlot::MemberB => self.member_b.is_some(),
        }
    }

    /// 双成员 fire（FUN_6f30ada0 体级语义：A 先 B 后恒皆调，返回 `B||A`）。
    pub fn fire(&mut self, cmd: &CommandDispatch) -> bool {
        let a = self
            .member_a
            .as_mut()
            .map(|o| o.on_net_command(cmd))
            .unwrap_or(false);
        let b = self
            .member_b
            .as_mut()
            .map(|o| o.on_net_command(cmd))
            .unwrap_or(false);
        b || a
    }
}

/// 共享句柄观察者（产品侧注册形态：同一观察者多处持柄——引擎无此面，纯 API）。
pub struct SharedObserver<T: NetCommandObserver + ?Sized>(pub std::rc::Rc<std::cell::RefCell<T>>);

impl<T: NetCommandObserver> NetCommandObserver for SharedObserver<T> {
    fn on_net_command(&mut self, cmd: &CommandDispatch) -> bool {
        self.0.borrow_mut().on_net_command(cmd)
    }
}

// ---- 泵运行期模型 ----

/// 泵模式（FUN_6f3086a0 param_2 契约）。E-0210 刀G 定谳②（未决② 收口）：
/// param_2=**玩家槽位透传**（FUN_6f310c80(store,slot,mode)→FUN_6f3086a0
/// (param_1,param_2)，实参二源 {0, env+0x610 本机槽}，无第三源）——原
/// 「三模式（0=门控/1=录像捕获/其他=全通）」重定性为**按槽行为**：槽 0=
/// 门控带、非零槽=全通（槽 1 的 case 0x81/0x82 录像捕获带为正向捕获支，
/// 见 [`replay_capture_band`]）。兼容映射：[`PumpMode::Gated`]=槽 0、
/// [`PumpMode::PassThrough`]=非零槽（槽值未承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PumpMode {
    /// param_2==0（槽 0）：实时门控（FUN_6f30e460 + 泵内强弃带 + 玩家域门）。
    /// ≡ [`PumpMode::Slot`]`(0)`。
    Gated,
    /// param_2!=0（非零槽，槽值未承载）：无实时门（槽 1 的 0x81/0x82 录像
    /// 捕获带语义见 [`replay_capture_band`] 静态契约）。
    PassThrough,
    /// 玩家槽位透传形态（E-0210 刀G 追加）：`Slot(0)`≡Gated、`Slot(n≠0)`
    /// ≡PassThrough——[`CommandPump::admit`] 判序不变，按槽值归并两带。
    Slot(u8),
}

/// 门输入（泵环境槽的产品面；各槽业务名未证，按 raw 偏移登记）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GateEnv {
    /// `[env+0x2a8]==0`（FUN_6f249330 纯 getter）——{0x01,0x02,0x06} 惰门
    /// 输入。E-0210 刀G 定谳⑤（未决⑤ 收窄）：0x2a8=**封锁许可位**——非零
    /// =封锁 Pause/Unpause/Save 发射（泵门 FUN_6f30e460 case1/2/6 惰门+
    /// 发送门 FUN_6f251820）与聊天/装载/菜单许可（11 消费站形状定性）；
    /// 写站未定位沿留（直接 [env+0x2a8] 写不经 getter 带），业务名不猜。
    /// 字段名 idle=刀D 历史名保留（true ⟺ [env+0x2a8]==0）。
    pub idle: bool,
    /// e460 前置全放行旗（raw：`[env+0x270]==1 ∧ FUN_6f039860()==0`——
    /// 两成分各自语义未证）。
    pub admit_all: bool,
    /// `env+0x2dd != -1` → 单位族强弃带（业务名未证）。
    pub unit_order_block: bool,
    /// `env+0x1c74 != 0` → Cheat 带强弃（业务名未证）。
    pub cheat_block: bool,
}

/// 门抑制原因（结果分类：对象构造+读域已完成，未 fire）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuppressReason {
    /// 实时门丢弃（FUN_6f30e460 不放行——其余子码全部丢弃）。
    RealtimeGate,
    /// 发送者≥0x0d（玩家域外，泵 raw sender 门）。
    SenderDomain,
    /// 发送者==-1（fire 尾玩家门 `[obj+0x15]!=-1`）。
    SenderUnset,
    /// 单位族强弃带（env+0x2dd）。
    UnitOrderBand,
    /// Cheat 带强弃（env+0x1c74）。
    CheatBand,
}

/// 单命令分发事件。
#[derive(Debug, Clone, PartialEq)]
pub enum DispatchEvent {
    /// fire 进观察者对（双成员 fire 已执行）。
    Fired(CommandDispatch),
    /// 门抑制：构造+读域完成，未 fire（param_4!=0）。
    Suppressed {
        subcode: u8,
        name: &'static str,
        reason: SuppressReason,
    },
}

/// 泵错误（流/解码层包装；前缀已派发差异沿留——引擎 ParseError 前缀已
/// fire，本面沿刀9 解析面整错返回）。
#[derive(Debug, Clone, PartialEq)]
pub enum PumpError {
    Stream(StreamError),
    /// 解码层（解析面保证定长精确，正常不可达——防御面）。
    Decode(WireError),
}

/// 一次记录的分发结果。
#[derive(Debug, Clone, PartialEq)]
pub struct PumpOutcome {
    /// 逐命令事件（流序）。
    pub events: Vec<DispatchEvent>,
    /// 终止原因（刀9 [`StreamStop`] 透传：Exhausted/DefaultExit=缺席退整包）。
    pub stop: StreamStop,
}

/// 命令泵（FUN_6f3086a0 单记录处理的产品侧：批文法输入为已解析发送者+
/// 命令流；批头哈希机制〔FUN_6f30c590〕未证不入）。
pub struct CommandPump {
    mode: PumpMode,
    env: GateEnv,
    observers: ObserverPair,
}

impl CommandPump {
    pub fn new(mode: PumpMode) -> Self {
        CommandPump {
            mode,
            env: GateEnv::default(),
            observers: ObserverPair::new(),
        }
    }

    pub fn mode(&self) -> PumpMode {
        self.mode
    }

    /// 带门输入构造（builder 形态）。
    pub fn with_gate_env(mut self, env: GateEnv) -> Self {
        self.env = env;
        self
    }

    pub fn gate_env(&self) -> &GateEnv {
        &self.env
    }

    pub fn set_gate_env(&mut self, env: GateEnv) {
        self.env = env;
    }

    pub fn observers_mut(&mut self) -> &mut ObserverPair {
        &mut self.observers
    }

    /// 门判定（纯谓词）：Ok(())=放行（fire），Err=抑制原因。
    /// 判序沿泵 raw：发送者门 → e460（含 admit_all 前置）→ 单位族带 →
    /// Cheat 带；非零槽（PassThrough/Slot(n≠0)，E-0210 刀G param_2!=0 分支
    /// 无实时门）仅发送者==-1 门（fire 尾）。槽 1 的 0x81/0x82 录像捕获带
    /// 为正向捕获支（非抑制），不入本判定（[`replay_capture_band`]）。
    pub fn admit(&self, sub: u8, sender: u8) -> Result<(), SuppressReason> {
        if sender == SENDER_UNSET {
            return Err(SuppressReason::SenderUnset);
        }
        if !self.mode.is_gated_band() {
            return Ok(());
        }
        if sender >= SENDER_PLAYER_DOMAIN {
            return Err(SuppressReason::SenderDomain);
        }
        let e460_admit = self.env.admit_all
            || match realtime_admit(sub) {
                Some(RealtimeAdmit::Always) => true,
                Some(RealtimeAdmit::WhenIdle) => self.env.idle,
                None => false,
            };
        if !e460_admit {
            return Err(SuppressReason::RealtimeGate);
        }
        if self.env.unit_order_block && UNIT_ORDER_SUPPRESS_SET.contains(&sub) {
            return Err(SuppressReason::UnitOrderBand);
        }
        if self.env.cheat_block && CHEAT_SUPPRESS_BAND.contains(&sub) {
            return Err(SuppressReason::CheatBand);
        }
        Ok(())
    }

    /// 泵一条记录：`sender`=批头解析出的发送者字节；`len`=记录头
    /// `>>8&0xffff` 的 16 位命令流长；`data`=命令流（`len` 字节起）。
    /// len==0 不入循环（引擎 local_95c 门=整记录跳过，非错误——刀9
    /// 解析面 EmptyRecord 为流层契约，泵层按引擎语义回为空结果）。
    pub fn pump_record(
        &mut self,
        sender: u8,
        len: u16,
        data: &[u8],
    ) -> Result<PumpOutcome, PumpError> {
        if len == 0 {
            return Ok(PumpOutcome {
                events: Vec::new(),
                stop: StreamStop::Exhausted,
            });
        }
        let (cmds, stop) = parse_command_stream(len, data).map_err(PumpError::Stream)?;
        let mut events = Vec::with_capacity(cmds.len());
        for cmd in cmds {
            let values = decode_payload(cmd.subcode, &cmd.payload).map_err(PumpError::Decode)?;
            let name = command_name(cmd.subcode).expect("非缺席子码必有命令名（case 表互补性）");
            match self.admit(cmd.subcode, sender) {
                Ok(()) => {
                    let dispatch = CommandDispatch {
                        subcode: cmd.subcode,
                        name,
                        code: code(cmd.subcode),
                        sender,
                        values,
                    };
                    self.observers.fire(&dispatch);
                    events.push(DispatchEvent::Fired(dispatch));
                }
                Err(reason) => events.push(DispatchEvent::Suppressed {
                    subcode: cmd.subcode,
                    name,
                    reason,
                }),
            }
        }
        Ok(PumpOutcome { events, stop })
    }
}

// ===== 命令泵按槽位语义校准 + 记录表/封锁位/装填方静态表（刀F4，2026-11-13；
// E-0210 刀G 增补消费——docs/evidence/e0210.md「增补（2026-11-13 取证班刀G）」
// 节：未决①②④收口、未决⑤收窄） =====
//
// 证据面（raw=evidence/raw/out-20261113124458-e0210g-hashgate-ycdt.json ×24 调
// +out-20261113124519-e0210g-syncstring-fhcr.json ×9 调，摘要
// evidence/summaries/e0210g-pump-syncstring.txt；库复用 E-0219 raw e2219e/f
// =FUN_6f3098d0 20759B 全文+FUN_6f310c80 全文/callers）。

// ---- 泵模式槽位承载（定谳②：param_2=玩家槽位透传，二源 {0, env+0x610}） ----

impl PumpMode {
    /// 按玩家槽位构造（E-0210 刀G：泵 param_2=槽位；0=门控带、非零=全通带；
    /// 槽值原样承载，[`Self::slot`] 可读回）。
    pub const fn for_slot(slot: u8) -> Self {
        PumpMode::Slot(slot)
    }

    /// 槽位读出：`Gated`=Some(0)、`Slot(s)`=Some(s)、`PassThrough`=None
    /// （非零槽历史形态，槽值未承载）。
    pub const fn slot(self) -> Option<u8> {
        match self {
            PumpMode::Gated => Some(0),
            PumpMode::Slot(s) => Some(s),
            PumpMode::PassThrough => None,
        }
    }

    /// 是否门控带（槽 0：实时门 FUN_6f30e460+泵内强弃带+玩家域门生效）。
    /// `Gated`≡`Slot(0)` 归并；PassThrough/`Slot(n≠0)`=非门控带。
    pub const fn is_gated_band(self) -> bool {
        matches!(self.slot(), Some(0))
    }
}

impl CommandPump {
    /// 按玩家槽位构造泵（[`PumpMode::for_slot`] 便捷入口；E-0210 刀G 追加）。
    pub fn for_slot(slot: u8) -> Self {
        CommandPump::new(PumpMode::for_slot(slot))
    }
}

/// 游戏单例门数据（泵入口 `(param_2!=0)||(DAT_6fbe4238!=0)`——游戏单例在档
/// 才处理槽 0 批；非零槽恒过门）。
pub const DAT_GAME_SINGLETON: u32 = 0x6fbe_4238;

/// 泵入口门（宿主层 FUN_6f310c80→FUN_6f3086a0 入口）：槽 0 批仅当游戏单例
/// 在档；非零槽恒入。
pub const fn pump_entry_admit(slot: u8, game_singleton_present: bool) -> bool {
    slot != 0 || game_singleton_present
}

/// 录像捕获带子码（槽 1：case 0x81/0x82 `param_2==1 ∧ 发送者==0` → 录像
/// 捕获；正向捕获支，非抑制）。
pub const REPLAY_CAPTURE_SUBS: [u8; 2] = [0x81, 0x82];

/// 录像捕获函数对（带级配对 {FUN_6f310b70, FUN_6f310c70}；0x6f310c70 于
/// case 0x83 ReplayDataDone 亦有记录——刀D INLINE_ARMS 注）。
pub const REPLAY_CAPTURE_FNS: [u32; 2] = [0x6f31_0b70, 0x6f31_0c70];

/// 录像捕获带判定（泵内联 0x81/0x82 分支的捕获门：槽 1 ∧ 子码 ∈
/// [`REPLAY_CAPTURE_SUBS`] ∧ 发送者==0）。
pub const fn replay_capture_band(slot: u8, sub: u8, sender: u8) -> bool {
    slot == 1 && matches!(sub, 0x81 | 0x82) && sender == 0
}

// ---- 泵宿主回合计量与上游驱动（FUN_6f310c80 mode 语义 + FUN_6f3098d0 六段） ----

/// 泵驱动对（FUN_6f3098d0 D 段主 switch：CNetEvent 槽 0x1e→FUN_6f310c80
/// (store,uVar5,**mode=0**)、0x1f→(store,uVar5,**mode=1**)）。
pub const PUMP_DRIVE_CASES: [(u8, u8); 2] = [(0x1e, 0), (0x1f, 1)];

/// 驱动事件槽→泵 mode 参（D 段 case 表查询；其余事件槽不驱动泵→None）。
pub const fn pump_drive_mode(event_slot: u8) -> Option<u8> {
    match event_slot {
        0x1e => Some(0),
        0x1f => Some(1),
        _ => None,
    }
}

/// 回合计量域（FUN_6f310c80；env 相对偏移）。
pub mod turn_metering {
    /// 本机槽（env+0x610；param_2 第二源——A 段 uVar5=记录+0x15!=0?本槽:0）。
    pub const LOCAL_SLOT: u32 = 0x610;
    /// 槽 0 回合计数（宿主每记录 +1=CNetEvent 构造第 6 参+「NET_COMMAND_SAVE」
    /// 日志域）。
    pub const ROUND_COUNT: u32 = 0x1c68;
    /// 折叠哈希（mode!=0：`env+0x2258 = env+0x2258*7 + 消费字节数>>3`）。
    pub const FOLD_HASH: u32 = 0x2258;
    /// 消费字节数玩家域累加（+0x284 字节计数，param_2*0x304 记录带）。
    pub const PLAYER_CONSUMED: u32 = 0x284;
    /// 消费字节数全局冲销域（env+0x225c）。
    pub const CONSUMED_RETIRE: u32 = 0x225c;
    /// 预算域（mode!=0 耗尽→FUN_6f30b460=save 完成事件）。
    pub const BUDGET: u32 = 0x2e0;
    /// save 完成事件构造体（预算耗尽支）。
    pub const FN_SAVE_COMPLETE: u32 = 0x6f30_b460;
    /// 本机回合收尾带首体（`槽==env+0x610 ∧ mode!=0` 支：FUN_6f3023c0/
    /// 0x6f304920/0x6f840bd0/0x6f3041c0——尾三体沿记录）。
    pub const FN_LOCAL_TURN_TAIL: u32 = 0x6f30_23c0;

    /// 折叠哈希步进（FUN_6f310c80 mode!=0：`prev*7 + consumed>>3`，环绕语义）。
    pub const fn fold_step(prev: u32, consumed: u32) -> u32 {
        prev.wrapping_mul(7).wrapping_add(consumed >> 3)
    }
}

/// 泵上游记录头字段（FUN_6f3098d0 A 段：记录 {+8 数据, +0xc 长,
/// +0x14 slot, +0x15 泵旗标}；uVar5=+0x15!=0?env+0x610:0=泵 param_2 唯一二源）。
pub mod upstream_record {
    pub const DATA: u32 = 0x08;
    pub const LEN: u32 = 0x0c;
    pub const SLOT: u32 = 0x14;
    pub const PUMP_FLAG: u32 = 0x15;
    /// 槽归一阈值（A 段：slot>0x3f 归一 0x32）。
    pub const SLOT_CLAMP_MAX: u8 = 0x3f;
    /// 归一目标值。
    pub const SLOT_CLAMP_TO: u8 = 0x32;

    /// 槽归一（A 段：`slot > 0x3f → 0x32`）。
    pub const fn normalize_slot(slot: u8) -> u8 {
        if slot > SLOT_CLAMP_MAX {
            SLOT_CLAMP_TO
        } else {
            slot
        }
    }
}

/// B 段 GameStart（slot 0x1b）TempReplay.w3g 自动启动门：
/// `env+0xbe0==0 ∧ FUN_6f311b60()!=0`（E-0214 事实⑧ 上游在此）。
pub const AUTOSTART_REPLAY_FLAG: u32 = 0xbe0;
/// 自动启动门函数（!=0 成分）。
pub const FN_AUTOSTART_GATE: u32 = 0x6f31_1b60;

/// GameStart 自动启动门判定（`be0_clear`=env+0xbe0==0、`gate_nonzero`=
/// FUN_6f311b60()!=0）。
pub const fn gamestart_autostart(be0_clear: bool, gate_nonzero: bool) -> bool {
    be0_clear && gate_nonzero
}

/// C 段录像再串行化槽集（uVar5==0 ∧ env+0xbe4==1〔录像态〕∧ slot∈本集 →
/// FUN_6f311750 重写线上帧；0x1c 另受 be0==0 限制）。
pub const REPLAY_RESERIALIZE_SLOTS: [u8; 8] = [0x1c, 0x1f, 0x17, 0x1e, 0x20, 0x21, 0x23, 0x2f];
/// 录像态旗标（env+0xbe4==1）。
pub const REPLAY_STATE_OFF: u32 = 0xbe4;
/// 再串行化体（E-0219 事实② 写侧原语）。
pub const FN_REPLAY_RESERIALIZE: u32 = 0x6f31_1750;

/// 第二命令泵（D 段 case 0x20→FUN_6f30b1a0：switch 子码 {0x10-0x14,0x20}
/// →CNetMessage 构造带 {0x6f2fc4b0,0x6f2fc7d0,0x6f2fc590,0x6f2fc710,
/// 0x6f2fc650,0x6f2fc3d0}，门参恒 0、无 default；**0x6f/0x74 亦缺席**——
/// 与主泵互补性同构。构造体语义归 E-0109/E-0145 消息域沿留）。
pub const FN_SECOND_PUMP: u32 = 0x6f30_b1a0;
/// 第二泵子码集（6 case）。
pub const SECOND_PUMP_SUBS: [u8; 6] = [0x10, 0x11, 0x12, 0x13, 0x14, 0x20];

// ---- netId→玩家记录哈希表全链（定谳④：未决①⑤ 前半收口） ----

/// 哈希链 VA：装填体 FUN_6f306e60 / 插入原语 FUN_6f30cc70(netId,0,0) /
/// 桶查 FUN_6f30c1f0 / 注销体 FUN_6f3078c0 / PlayerLeave 回调 FUN_6f310380。
pub const FN_RECORD_FILL: u32 = 0x6f30_6e60;
pub const FN_RECORD_INSERT: u32 = 0x6f30_cc70;
pub const FN_HASH_LOOKUP: u32 = 0x6f30_c1f0;
pub const FN_RECORD_DEREG: u32 = 0x6f30_78c0;
pub const FN_PLAYER_LEAVE_CB: u32 = 0x6f31_0380;

/// 玩家记录字段布局（FUN_6f306e60 装填序；记录域偏移）。
pub mod player_record {
    /// +0x00=netId 键（桶链匹 `*record == key&0xff`）。
    pub const KEY: u32 = 0x00;
    /// +0x18=netId u8。
    pub const NET_ID: u32 = 0x18;
    /// +0x19..=0x28=16B 玩家名内联。
    pub const NAME: u32 = 0x19;
    pub const NAME_LEN: usize = 16;
    /// +0x29=副名长（≤8）。
    pub const SECONDARY_LEN: u32 = 0x29;
    pub const SECONDARY_LEN_MAX: u32 = 8;
    /// +0x2a..=0x31=副名。
    pub const SECONDARY: u32 = 0x2a;
    /// +0x36=槽位字节（`(netId−1)|0x80`；泵侧取为 sender——obj+0x15、
    /// 日志 `from %u`）。
    pub const SLOT_BYTE: u32 = 0x36;
    /// +0x38/+0x3c/+0x40/+0x44=0（四 dword 清零域）。
    pub const ZERO_DWORDS: [u32; 4] = [0x38, 0x3c, 0x40, 0x44];
}

/// 记录 +0x36 装填旗标（高位 0x80=经 env+0x40 槽数组装填路）。
pub const SLOT_FILL_FLAG: u8 = 0x80;

/// 槽位字节编码（FUN_6f306e60：`(netId−1)|0x80`）。netId 为 1 基
/// （装填同步写 env+0x40 槽数组 `slot_array[netId−1]`）；编码域
/// netId∈1..=128（低 7 位可逆回 netId−1），netId=0 无档（1 基索引外，
/// 机械编码返回 0xff 不做域断言）。
pub const fn encode_slot_byte(net_id: u8) -> u8 {
    net_id.wrapping_sub(1) | SLOT_FILL_FLAG
}

/// 装填旗标在位（注销体：高位→env+0x40 槽数组路）。
pub const fn slot_byte_is_fill(byte: u8) -> bool {
    byte & SLOT_FILL_FLAG != 0
}

/// 槽 index 读出（低 7 位；注销体 `env+0x40[+0x36&0x7f]` 同式）。
pub const fn slot_byte_index(byte: u8) -> u8 {
    byte & 0x7f
}

/// 槽位字节解码（装填旗标在位才有编码语义；回槽 index=netId−1）。
pub const fn decode_slot_byte(byte: u8) -> Option<u8> {
    if slot_byte_is_fill(byte) {
        Some(slot_byte_index(byte))
    } else {
        None
    }
}

/// 注销路（FUN_6f3078c0 按 +0x36 高位选择；双数组并存=双插路证据）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeregPath {
    /// 高位 0x80 在位 → 清 env+0x40 槽数组 `[+0x36&0x7f]`。
    SlotArray(u8),
    /// 无高位 → env+0x30 数组路（插方=FUN_6f30cc70 其他 callers，未取证沿留）。
    PlainArray,
}

/// 注销路选择（+0x36 槽位字节→双数组之一）。
pub const fn dereg_path(slot_byte: u8) -> DeregPath {
    if slot_byte_is_fill(slot_byte) {
        DeregPath::SlotArray(slot_byte_index(slot_byte))
    } else {
        DeregPath::PlainArray
    }
}

/// 哈希表 env 偏移（FUN_6f30c1f0 桶式）。
pub mod hash_env {
    /// 桶表基（[env+0x1c]）。
    pub const BUCKET_BASE: u32 = 0x1c;
    /// 桶掩码（[env+0x24]；==-1 未装填门）。
    pub const BUCKET_MASK: u32 = 0x24;
    /// 桶项大小 0xc（{int0, int1, 链头+8}）。
    pub const BUCKET_ENTRY_SIZE: u32 = 0xc;
    /// 槽数组（env+0x40；装填路 slot_array[netId−1]）。
    pub const SLOT_ARRAY: u32 = 0x40;
    /// 槽数组计数（env+0x3c）。
    pub const SLOT_ARRAY_COUNT: u32 = 0x3c;
    /// 无高位注销路数组（env+0x30；插方未取证沿留）。
    pub const PLAIN_ARRAY: u32 = 0x30;
    /// 记录总数（env+0x48；装填+1/注销−1）。
    pub const RECORD_TOTAL: u32 = 0x48;
}

/// 桶定位式（FUN_6f30c1f0：`桶项 = [env+0x1c] + (([env+0x24]&key&0xff)*0xc)`，
/// 返回相对桶基偏移；链匹 `*record == key&0xff`）。
pub const fn bucket_entry_off(mask: u32, key: u32) -> u32 {
    (mask & key & 0xff) * hash_env::BUCKET_ENTRY_SIZE
}

/// 装填现场（FUN_6f306e60 callers——**CNetEvent 加入族回调=装填现场**）。
pub const RECORD_FILL_SITES: [(&str, u32); 4] = [
    ("GameCreate 回调", 0x6f31_07d0),
    ("GameJoin 回调", 0x6f31_0870),
    (
        "PlayerJoin 回调（薄壳：FUN_6f04efb0+FUN_6f306e60(record+0x14,record+0x15)）",
        0x6f31_0ac0,
    ),
    ("（业务名未证，沿留）", 0x6f30_d7a0),
];

/// 哈希表三消费体（FUN_6f30c1f0 callers）。
pub const HASH_CONSUMERS: [(&str, u32); 3] = [
    ("注销体（+0x36 高位双数组选择）", FN_RECORD_DEREG),
    (
        "泵 sender 查（无记录返 0xff；=FN_SENDER_RESOLVE）",
        FN_SENDER_RESOLVE,
    ),
    ("PlayerLeave 回调（读 +0x19 名字）", FN_PLAYER_LEAVE_CB),
];

// ---- 0x2a8 封锁许可位（定谳⑤：未决⑤ 收窄不闭合——写站未定位沿留） ----

/// [env+0x2a8] 偏移（封锁许可位）。
pub const BLOCK_PERMIT_OFF: u32 = 0x2a8;
/// 纯 getter（=FN_IDLE_GATE 同体 FUN_6f249330；体级字节
/// `mov eax,[ecx+0x2a8]; ret`——纯读返回，无写无副作用）。
pub const FN_BLOCK_PERMIT: u32 = FN_IDLE_GATE;
/// Save 发送门（FUN_6f251820：槽在档 ∧ 0x2a8==0 才发）。
pub const FN_SAVE_SEND_GATE: u32 = 0x6f25_1820;
/// 消费站计数（形状定性：泵门 FUN_6f30e460 case1/2/6+发送门 FUN_6f251820+
/// 许可谓词×2+原值读+聊天显示门+装载槽带+菜单可用性+玩家槽数组带构造等
/// 11 站——非零=封锁 Pause/Unpause/Save 发射与聊天/装载/菜单许可）。
pub const BLOCK_PERMIT_CONSUMER_COUNT: usize = 11;

// ---- SyncString 收侧零消费站定案（定谳③：未决④ 后半收口） ----

/// 收侧零消费双码（SyncStoreString 0x6f / SyncClearString 0x74）：有发送侧
/// ctor+发送体，**主泵 64+4 case 与第二泵 6 case 均无分支**——全库无第二
/// 构造/比较体=收侧零消费站（码级+泵级双证）。
pub const SYNCSTRING_SUBS: [u8; 2] = [0x6f, 0x74];

/// 码级全库 imm32 位点（0x000a006f 全库**唯一**位点=FUN_6f250260 ctor 码写；
/// 0x000a0074 **双**位点=ctor 带 0x6f25009c+发送带 0x6f252d92）。
pub const SYNCSTRING_IMM_SITES: [(u8, u32); 3] = [
    (0x6f, 0x6f25_0295),
    (0x74, 0x6f25_009c),
    (0x74, 0x6f25_2d92),
];

/// SyncStoreString ctor（FUN_6f250260；内嵌 RCstring::vftable@+0x330——
/// Sync 大对象 0x330B 带内 ctor 定案）。
pub const FN_SYNCSTRING_CTOR: u32 = 0x6f25_0260;
/// 发送带体（FUN_6f252d50：Ordinal_501 三串拷贝 0x100 截断；上游
/// JASS native 名 5 枚 @0x6f96c714..75c→FUN_6f22d4d0→本体→FUN_6f24edb0）。
pub const FN_SYNCSTRING_SEND: u32 = 0x6f25_2d50;

// ---- default=静默记录边界重同步（定谳③：未决④ 前半收口） ----

/// store 拷贝释放体（default/ParseError 共同出口 caseD_8 第一步：
/// FUN_6f04de90）。
pub const FN_RELEASE_COPY: u32 = 0x6f04_de90;
/// 队列推进虚槽（caseD_8 第二步：`(*store vt+0x18)()` 弹记录）。
pub const QUEUE_ADVANCE_VT: u32 = 0x18;
/// 越界守卫日志格式串（FUN_6f310e40=FN_PARSE_ERROR 体：
/// `_vsnprintf 256B+FUN_6f18cb00〔内层沿留〕`；守卫专用——游标越界/
/// 入口长越界才走，break 后同 default 边界重同步）。
pub const PARSE_ERROR_FORMAT: &str = "CNetObserver::ParseError (%s)\n";
