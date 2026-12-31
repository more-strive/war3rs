//! wire 载荷族：域序表+读写原语锚+编解码产品面（事实③+刀8）。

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
    // E-0210: 0x11..0x13 share the point prefix and append reference pairs.
    const TARGET_IMAGE_2: [WireField; 10] = [
        Word, Dword, Dword, Dword, Float, Float, Dword, Dword, Dword, Dword,
    ];
    // 0x14 starts with the point prefix; 0x15 adds a pair to the fogged record.
    const TARGET_IMAGE_FOGGED_2: [WireField; 14] = [
        Word, Dword, Dword, Dword, Float, Float, Dword, Dword, Dword, Byte, Float, Float, Dword,
        Dword,
    ];
    match sub {
        0x03 => &[Byte],                      // GameSpeed
        0x10 => &[Word, Dword, Dword, Dword], // UnitOrderBasic
        // E-0250 事实G 勘误（收侧 FUN_6f314190+发侧 FUN_6f3144c0 双侧对合）：
        // 0x11=[u16][u32×3][f32×2]=22B——旧表3「[float,float]」丢失 Basic 前缀
        // 四域；+0x20/+0x24 两 dword=目标点 x/y 位型 f32（E-0250 增补事实I 消费
        // 带读法），末两 f32=次级域（消费带零读）。
        0x11 => &TARGET_IMAGE_2[..6],         // UnitOrderTargetPoint
        0x12 => &TARGET_IMAGE_2[..8],         // UnitOrderTargetImage
        0x13 => &TARGET_IMAGE_2,              // UnitOrderTargetImage2
        0x14 => &TARGET_IMAGE_FOGGED_2[..12], // UnitOrderTargetImageFogged
        0x15 => &TARGET_IMAGE_FOGGED_2,       // UnitOrderTargetImageFogged2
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
