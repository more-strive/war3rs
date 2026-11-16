//! 命令码表族（事实①②：COMMANDS 70/CODE_SITES/SHIM_ARMS 64/INLINE_ARMS+实时门）。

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

/// 单位操作族子码带（E-0210 表1：0x10..=0x1e 行 0x10-0x15 UnitOrder*、
/// 0x16-0x1b 选择/编队/子组族、0x1c SelectableSelectionModify、0x1d/0x1e
/// ReviveCancel/TrainCancel——全为单位域；输入起源未证=输入窗边界 3 沿留）。
/// 消费面（2026-11-16）：GameTick 只读面对族内出站条目**只登记不执行**。
pub const UNIT_ORDER_BAND: std::ops::RangeInclusive<u8> = 0x10..=0x1e;

/// 子码是否单位操作族。
pub fn is_unit_order(subcode: u8) -> bool {
    UNIT_ORDER_BAND.contains(&subcode)
}
