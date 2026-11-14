//! 第十四面 JASS 类型 ID 码域（E-0197④：CDialogWar3 签名串↔common.j 三向对合+难度 native 族）。
/// CAgent 类型 ID（'aga+'，小端字节 `61 67 61 2b`；E-0178 H2 槽7 全体）。
pub const JASS_TYPE_ID_CAGENT: u32 = 0x2b61_6761;

/// JASS 方法分发器门码（'lga+'；E-0178 H2 槽6/E-0197 事实③ 同域）。
pub const JASS_DISPATCH_GATE: u32 = 0x2b61_676c;

/// 签名串句柄类型记号前缀（E-0191 串普查口径：`(I)Haidifficulty;`/
/// `(Hgamedifficulty;)V` 中 `H+类型名` = 句柄类型参数/返回记法）。
pub const SIG_HANDLE_PREFIX: u8 = b'H';

/// 签名串侧可证对合行：Game.dll 签名串记号（E-0191 串普查在档）↔ 语料
/// common.j `type` 声明名。对合判据=记号去 `H` 前缀后恰为语料类型名。
pub const SIG_ALIGNED_TYPES: [(&str, &str); 2] = [
    ("Haidifficulty", "aidifficulty"),
    ("Hgamedifficulty", "gamedifficulty"),
];

/// 签名串锚全文（E-0191 串普查原样；字节级复现见互证测试）。
pub const SIG_STRING_ANCHORS: [&str; 2] = ["(I)Haidifficulty;", "(Hgamedifficulty;)V"];

/// JASS 原语族名（E-0191 串普查 SetGameDifficulty/GetGameDifficulty/
/// GetDefaultDifficulty/SetDefaultDifficulty/GetAIDifficulty/
/// ConvertAIDifficulty/ConvertGameDifficulty；语料侧声明在 common.j，
/// 语料↔二进制逐名对合=互证测试）。
pub const JASS_DIFFICULTY_NATIVES: [&str; 7] = [
    "SetGameDifficulty",
    "GetGameDifficulty",
    "GetDefaultDifficulty",
    "SetDefaultDifficulty",
    "GetAIDifficulty",
    "ConvertAIDifficulty",
    "ConvertGameDifficulty",
];

/// 按签名记号查语料类型名（去 `H` 前缀判据；未登记记号返回 None——
/// 码域其余部分保持码域级，不猜）。
pub fn sig_aligned_type(sig: &str) -> Option<&'static str> {
    SIG_ALIGNED_TYPES
        .iter()
        .find(|(s, _)| *s == sig)
        .map(|(_, ty)| *ty)
}
