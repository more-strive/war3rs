//! 录像 .w3g 容器读侧（E-0214 P2 写码刀2）。
//!
//! 证据锚：docs/evidence/e0214.md（读取侧静态链 + 容器格式面 + 记录侧/泵交叉）。
//! 字段表=事实②（读侧 FUN_6f2f2600/FUN_6f2240 ↔ 写侧 FUN_6f2f2c40/FUN_6f2f2a80
//! 对合）；crc32 与块 deflate 复用在库实现（`save::crc32`〔E-0082，表 0x6fa69168
//! 同源〕× `mpq::inflate::zlib_decompress`〔E-0043 zlib 1.1.3〕）。
//! 块内命令流文法（展开后消费侧）不在本刀（e0214.md 阻塞#4）。

use crate::mpq::inflate::zlib_decompress_segment;
use crate::save::crc32;

/// 头前缀串（28B @0x6f9863d8；FUN_6f2f2600 Ordinal_508 前缀必等）。
pub const HEADER_PREFIX: [u8; 28] = *b"Warcraft III recorded game\x1a\0";

/// 头尺寸 kind（@0x1c）：ROC 旧头 0x40 / TFT 头 0x44。
pub const KIND_ROC: u32 = 0x40;
pub const KIND_TFT: u32 = 0x44;
/// 魔数域（@0x30）："WAR3"（ROC）/ "PX3W"（TFT）。
pub const MAGIC_WAR3: u32 = 0x5741_5233;
pub const MAGIC_PX3W: u32 = 0x5733_5850;
/// 版本（@0x34）：恒 27（FUN_6f2293b0 写侧；FUN_6f2da7f0 读侧检查）。
pub const VERSION: u32 = 0x1b;
/// 构建（@0x38）：6059（PLAYERDATA_Net+0x58 检查；写侧可带 0x80000000 旗标位
/// ——事实③：+0x1c74 非零时 `0x17ab|0x80000000`）。
pub const BUILD: u32 = 0x17ab;

/// E-0039 版本闸魔数门复算：magic==0 ∨ ==WAR3 → DAT_6fb592f0=0；否则=1
/// （FUN_6f30e2b0 期望魔数 getter 的位形选择）。
pub fn gate_dat(magic: u32) -> u32 {
    if magic == 0 || magic == MAGIC_WAR3 {
        0
    } else {
        1
    }
}

/// crc16 折叠（FUN_6f2f1fc0：`fold16=(crc>>16)^crc` 取低 16 位）。
pub fn fold16(crc: u32) -> u16 {
    (((crc >> 16) ^ crc) & 0xffff) as u16
}

/// .w3g 头（kind 0x44 = 68B 全字段；事实②字段表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W3gHeader {
    /// @0x1c：∈{0x40,0x44}（写侧恒 0x44）。
    pub kind: u32,
    /// @0x20：位置界（FUN_6f2240 判据+错误码 0xe；写侧=最后写入位置低 dword）。
    pub data_pos: u32,
    /// @0x24：头版本 sub∈{0,1}（0→kind 0x40 ∧ size≥0x40；1→kind 0x44 ∧ size≥0x44）。
    pub sub_kind: u32,
    /// @0x28：展开量界（写侧 store+0x10；业务名未决④）。
    pub field28: u32,
    /// @0x2c：块数。
    pub n_blocks: u32,
    /// @0x30：魔数（0/WAR3/PX3W 位形）。
    pub magic: u32,
    /// @0x34：版本=0x1b。
    pub version: u32,
    /// @0x38：构建=0x17ab（可带 0x80000000 旗标位）。
    pub build: u32,
    /// @0x3c：写侧 store+0x23c。
    pub field3c: u32,
    /// @0x40：头校验 CRC32。
    pub head_crc32: u32,
}

/// 块目录项（8B；FUN_6f2240 读侧/FUN_6f2f2a80 写侧对称）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockEntry {
    /// +0：压缩尺寸（不得为 0）。
    pub c_size: u16,
    /// +2：展开尺寸（不得为 0；usize≥csize 允许存储态）。
    pub u_size: u16,
    /// +4 高 16：数据 crc16（fold16(crc32(数据))）。
    pub data_crc16: u16,
    /// +4 低 16：目录项 crc16（fold16(crc32(校验 u32 置 0 的 8B 目录项))）。
    pub entry_crc16: u16,
}

impl BlockEntry {
    /// 存储态判定（usize==csize：数据即明文，无压缩）。
    pub fn is_stored(&self) -> bool {
        self.u_size == self.c_size
    }
}

/// 单块（目录项 + 压缩数据体）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub entry: BlockEntry,
    pub data: Vec<u8>,
}

impl Block {
    /// 块明文展开：存储态直返；压缩态走 zlib（FUN_6f78b0a0 展开管道的消费面，
    /// 本模块复用 mpq::inflate 的 zlib 1.1.3 解码）。
    pub fn plain(&self) -> Result<Vec<u8>, String> {
        if self.entry.is_stored() {
            return Ok(self.data.clone());
        }
        zlib_decompress_segment(&self.data, self.entry.u_size as usize)
    }
}

/// 解析/校验错误（FUN_6f2f2600 错误码全集 {8,9,0xa,0xb,0xc,0xd,0xe,0xf}）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum W3gError {
    /// 0x9：尺寸门（size<0x28 / sub 与 kind 尺寸组合不符）。
    SizeGate,
    /// 0xc：头前缀 != "Warcraft III recorded game\x1a\0"。
    Prefix,
    /// 0xb：kind ∉ {0x40,0x44}。
    Kind,
    /// 0xf：sub 非法（∉{0,1} 或与 kind 组合矛盾）。
    SubKind,
    /// 0xd：头校验 CRC32 mismatch（sub=1 窗=全 0x44B 含 +0x40 清零；
    /// sub=0 旋转窗 [0x28..0x40)+[0..0x28)）。
    HeadCrc,
    /// 块目录 crc16（目录项/数据）mismatch。
    BlockCrc { index: usize },
    /// 块尺寸门（csize/usize 为 0 或 usize<csize）。
    BlockSize { index: usize },
    /// 0xe/+0x20 越界：数据不足或合计判界失败（csize 合计−当前 ≤ +0x20 ≤ usize 合计）。
    Bounds,
}

impl std::fmt::Display for W3gError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SizeGate => write!(f, "尺寸门（0x9）"),
            Self::Prefix => write!(f, "头前缀不符（0xc）"),
            Self::Kind => write!(f, "kind 非 0x40/0x44（0xb）"),
            Self::SubKind => write!(f, "sub-kind 非法（0xf）"),
            Self::HeadCrc => write!(f, "头校验 CRC32 mismatch（0xd）"),
            Self::BlockCrc { index } => write!(f, "块{index} crc16 mismatch（0xd）"),
            Self::BlockSize { index } => write!(f, "块{index} 尺寸门"),
            Self::Bounds => write!(f, "数据界越界（0xe）"),
        }
    }
}

impl std::error::Error for W3gError {}

/// 解析后的 .w3g 容器。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Replay {
    pub header: W3gHeader,
    pub blocks: Vec<Block>,
}

/// 读侧游标上限（读侧 in_ECX[0xe] 块限值来源未取证——e0214.md 未决⑦；
/// 本实现以文件实际长度与合计判界为准，不设固定上限）。

/// 解析并校验 .w3g 容器（FUN_6f2f2600 头门序 + FUN_6f2240 块序）。
pub fn parse(buf: &[u8]) -> Result<Replay, W3gError> {
    if buf.len() < 0x28 {
        return Err(W3gError::SizeGate);
    }
    if buf[..0x1c] != HEADER_PREFIX {
        return Err(W3gError::Prefix);
    }
    let u32at = |o: usize| u32::from_le_bytes(buf[o..o + 4].try_into().unwrap());
    let kind = u32at(0x1c);
    let sub = u32at(0x24);
    if kind != KIND_ROC && kind != KIND_TFT {
        return Err(W3gError::Kind);
    }
    // sub=0 → kind 0x40 ∧ size≥0x40；sub=1 → kind 0x44 ∧ size≥0x44。
    match sub {
        0 if kind == KIND_ROC && buf.len() >= 0x40 => {}
        1 if kind == KIND_TFT && buf.len() >= 0x44 => {}
        _ => return Err(W3gError::SubKind),
    }
    let header = W3gHeader {
        kind,
        data_pos: u32at(0x20),
        sub_kind: sub,
        field28: u32at(0x28),
        n_blocks: u32at(0x2c),
        magic: u32at(0x30),
        version: u32at(0x34),
        build: u32at(0x38),
        field3c: u32at(0x3c),
        head_crc32: u32at(0x40),
    };
    // 头校验窗（FUN_6f2f1fc0 → FUN_6f887830 CRC32）：
    // sub=1：窗=全 0x44B、+0x40 清零参与（asm 0x6f2f27f3..0x6f2f2805）。
    // sub=0：旋转窗 [0x28..0x40)+[0..0x28)——窗内容在案但**校验值字段位置未钉**
    // （e0214.md 事实①/②；写侧 puVar2[0x10] 非头内字段），旧头校验沿留不猜。
    if sub == 1 {
        let mut window = buf[..0x44].to_vec();
        window[0x40..0x44].copy_from_slice(&[0, 0, 0, 0]);
        if crc32(&window) != header.head_crc32 {
            return Err(W3gError::HeadCrc);
        }
    }
    // 块目录（FUN_6f2240 逐块）。
    let mut off = 0x44usize;
    let mut blocks = Vec::new();
    let (mut csum, mut usum) = (0usize, 0usize);
    for i in 0..header.n_blocks as usize {
        let Some(ent) = buf.get(off..off + 8) else {
            return Err(W3gError::Bounds);
        };
        let c_size = u16::from_le_bytes([ent[0], ent[1]]);
        let u_size = u16::from_le_bytes([ent[2], ent[3]]);
        let chk = u32::from_le_bytes(ent[4..8].try_into().unwrap());
        if c_size == 0 || u_size == 0 || u_size < c_size {
            return Err(W3gError::BlockSize { index: i });
        }
        // entry_crc16：校验 u32 置 0 的 8B 目录项。
        let mut zeroed = [0u8; 8];
        zeroed[..4].copy_from_slice(&ent[..4]);
        let entry_crc16 = fold16(crc32(&zeroed));
        let data_crc16 = fold16(crc32(
            buf.get(off + 8..off + 8 + c_size as usize)
                .ok_or(W3gError::Bounds)?,
        ));
        if chk & 0xffff != entry_crc16 as u32 || chk >> 16 != data_crc16 as u32 {
            return Err(W3gError::BlockCrc { index: i });
        }
        let data = buf[off + 8..off + 8 + c_size as usize].to_vec();
        csum += c_size as usize;
        usum += u_size as usize;
        blocks.push(Block {
            entry: BlockEntry {
                c_size,
                u_size,
                data_crc16,
                entry_crc16,
            },
            data,
        });
        off += 8 + c_size as usize;
    }
    // 位置界（+0x20，错误码 0xe）：保守门=位置界不小于已读数据尾。
    // FUN_6f2240 的流式汇总判界（csize 合计−当前 ≤ +0x20 ≤ usize 合计）是逐块
    // 游标判据，语义未逐句取证——终态等值门（样本/真档 data_pos==数据尾）按
    // 保守 ≥ 实现，流式逐块式沿留消费刀核对。
    if (header.data_pos as usize) < off {
        return Err(W3gError::Bounds);
    }
    let _ = usum; // usize 合计=展开量界（field28/读侧 local_30）判据；静态面未定值，不设门
    let _ = csum;
    Ok(Replay { header, blocks })
}

/// 构造最小样本（e0214_w3g_parse.py v1 同款：kind 0x44 头 + 1 存储态块，
/// payload=bytes(0..64)，pos=0x44+8+64，field28=64——样本 sha256
/// `16dfcc09a9fb71c0…`，取证档登记值逐字节复现）。
pub fn build_sample() -> Vec<u8> {
    let payload: Vec<u8> = (0..64u8).collect();
    let mut entry = [0u8; 8];
    entry[0..2].copy_from_slice(&(payload.len() as u16).to_le_bytes());
    entry[2..4].copy_from_slice(&(payload.len() as u16).to_le_bytes());
    let entry_crc16 = fold16(crc32(&entry));
    let data_crc16 = fold16(crc32(&payload));
    let chk = ((data_crc16 as u32) << 16) | entry_crc16 as u32;
    entry[4..8].copy_from_slice(&chk.to_le_bytes());

    let mut h = [0u8; 0x44];
    h[..0x1c].copy_from_slice(&HEADER_PREFIX);
    fn put(h: &mut [u8; 0x44], o: usize, v: u32) {
        h[o..o + 4].copy_from_slice(&v.to_le_bytes());
    }
    put(&mut h, 0x1c, KIND_TFT);
    put(&mut h, 0x20, (0x44 + 8 + payload.len()) as u32);
    put(&mut h, 0x24, 1);
    put(&mut h, 0x28, payload.len() as u32);
    put(&mut h, 0x2c, 1);
    put(&mut h, 0x30, MAGIC_WAR3);
    put(&mut h, 0x34, VERSION);
    put(&mut h, 0x38, BUILD);
    put(&mut h, 0x3c, 0);
    let head_crc = crc32(&h); // +0x40 清零窗（此刻仍 0）
    put(&mut h, 0x40, head_crc);
    let mut out = Vec::with_capacity(0x44 + 8 + payload.len());
    out.extend_from_slice(&h);
    out.extend_from_slice(&entry);
    out.extend_from_slice(&payload);
    out
}

// ===== 写侧构造器（刀10；FUN_6f2f2c40/FUN_6f2f2a80 写序的产品面） =====

/// w3g 容器构造器（存储态块——写侧 deflate 泵〔FUN_6f78a4a0〕无产品实现，
/// usize==csize 存储态读侧合法〔FUN_6f2240 usize≥csize 允许〕；压缩块沿留）。
#[derive(Debug, Default)]
pub struct W3gBuilder {
    blocks: Vec<Vec<u8>>,
    /// +0x3c 写侧 store+0x23c（默认 0）。
    field3c: u32,
    /// 构建旗标位（+0x1c74 非零写侧语义→build|0x80000000；默认 0）。
    build_flag: bool,
}

impl W3gBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    /// 附加一个存储态块（数据即明文；usize==csize）。
    pub fn push_stored(&mut self, data: &[u8]) {
        self.blocks.push(data.to_vec());
    }

    /// +0x3c 域（store+0x23c）。
    pub fn field3c(&mut self, v: u32) -> &mut Self {
        self.field3c = v;
        self
    }

    /// 构建旗标位（+0x1c74 非零 → `0x17ab|0x8000_0000`）。
    pub fn build_flag(&mut self, on: bool) -> &mut Self {
        self.build_flag = on;
        self
    }

    /// 落盘序（FUN_6f2f3050 游标初值 0x44=头先行 → FUN_6f2f2a80 逐块目录项+数据
    /// → FUN_6f2f2c40 头落盘）：头 0x44B + 每块 {8B 目录项 + csize B}。
    pub fn build(&self, magic: u32) -> Vec<u8> {
        let build = if self.build_flag {
            BUILD | 0x8000_0000
        } else {
            BUILD
        };
        let data_pos = 0x44 + self.blocks.iter().map(|b| 8 + b.len()).sum::<usize>();
        let mut h = [0u8; 0x44];
        h[..0x1c].copy_from_slice(&HEADER_PREFIX);
        fn put(h: &mut [u8; 0x44], o: usize, v: u32) {
            h[o..o + 4].copy_from_slice(&v.to_le_bytes());
        }
        put(&mut h, 0x1c, KIND_TFT);
        put(&mut h, 0x20, data_pos as u32);
        put(&mut h, 0x24, 1);
        // +0x28 = 展开量合计（写侧 store+0x10）。
        put(
            &mut h,
            0x28,
            self.blocks.iter().map(|b| b.len() as u32).sum(),
        );
        put(&mut h, 0x2c, self.blocks.len() as u32);
        put(&mut h, 0x30, magic);
        put(&mut h, 0x34, VERSION);
        put(&mut h, 0x38, build);
        put(&mut h, 0x3c, self.field3c);
        let head_crc = crc32(&h); // +0x40 清零窗
        put(&mut h, 0x40, head_crc);
        let mut out = Vec::with_capacity(data_pos);
        out.extend_from_slice(&h);
        for b in &self.blocks {
            let mut entry = [0u8; 8];
            entry[0..2].copy_from_slice(&(b.len() as u16).to_le_bytes());
            entry[2..4].copy_from_slice(&(b.len() as u16).to_le_bytes());
            let entry_crc16 = fold16(crc32(&entry));
            let data_crc16 = fold16(crc32(b));
            let chk = ((data_crc16 as u32) << 16) | entry_crc16 as u32;
            entry[4..8].copy_from_slice(&chk.to_le_bytes());
            out.extend_from_slice(&entry);
            out.extend_from_slice(b);
        }
        out
    }
}

// ===== 块明文记录外层（E-0219 事实②；刀13） =====

/// 泵驱动对（0x6f3098d0 case 0x1e/0x1f → FUN_6f310c80(store, slot, 0/1)）。
pub const SUBCODE_TIME_EVENT: u8 = 0x1e;
pub const SUBCODE_TIME_SLOT: u8 = 0x1f;

/// 外层记录帧头：`[子码 byte][0x1e/0x1f：时间增量 u16 LE]`（写序三原语
/// FUN_6f04dfa0/6f04e050/6f04e350 的读侧）。载荷定界=E-0219 未决①沿留
/// （0x1f 内层槽结构未证）——本结构只承载帧头两域。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordHead {
    pub subcode: u8,
    /// 仅 0x1e/0x1f 帧有时间增量（FUN_6f04e050 专用写序）。
    pub time_increment_ms: Option<u16>,
}

impl RecordHead {
    /// 在块明文 `pos` 处读帧头（子码+时间增量）。不校验载荷、不推进。
    pub fn read_at(block: &[u8], pos: usize) -> Option<Self> {
        let subcode = *block.get(pos)?;
        let time_increment_ms = match subcode {
            SUBCODE_TIME_EVENT | SUBCODE_TIME_SLOT => Some(u16::from_le_bytes(
                block.get(pos + 1..pos + 3)?.try_into().ok()?,
            )),
            _ => None,
        };
        Some(Self {
            subcode,
            time_increment_ms,
        })
    }

    /// 帧头字节宽（1 或 3）。
    pub fn head_len(&self) -> usize {
        if self.time_increment_ms.is_some() {
            3
        } else {
            1
        }
    }
}
