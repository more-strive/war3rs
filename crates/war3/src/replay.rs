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

/// 外层记录帧头：`[子码 byte][0x1e/0x1f：载荷字节数 N u16 LE][载荷 N 字节]`
/// （刀16 定谳）。仅 0x1e/0x1f 帧带 N 域；其余子码帧头 1B，载荷定界属
/// schema 域（bac0 逐 case 体，未证）不在本结构。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordHead {
    pub subcode: u8,
    /// 仅 0x1e/0x1f 帧：紧随子码的 u16 = 载荷字节数 N。
    ///
    /// 刀16 勘正：刀13 曾释为「时间增量 ms」——写侧 FUN_6f311750 的
    /// FUN_6f04e050(param_2) 实写 CDataStore vt+0x24 回写的长度值（指针值写入
    /// 不成立，唯一自洽读法）；读侧 FUN_6f30bac0 asm（0x6f30bfa2..0x6f30c031）
    /// FUN_6f04d420 读 u16 → FUN_6f04d5d0 读 N 字节 → FUN_6f30b940 参数 3=N。
    /// 非时间量。
    pub payload_len: Option<u16>,
}

impl RecordHead {
    /// 在块明文 `pos` 处读帧头（子码+载荷字节数 N）。不校验载荷、不推进。
    pub fn read_at(block: &[u8], pos: usize) -> Option<Self> {
        let subcode = *block.get(pos)?;
        let payload_len = match subcode {
            SUBCODE_TIME_EVENT | SUBCODE_TIME_SLOT => Some(u16::from_le_bytes(
                block.get(pos + 1..pos + 3)?.try_into().ok()?,
            )),
            _ => None,
        };
        Some(Self {
            subcode,
            payload_len,
        })
    }

    /// 帧头字节宽（1 或 3）。
    pub fn head_len(&self) -> usize {
        if self.payload_len.is_some() {
            3
        } else {
            1
        }
    }
}

// ===== 块明文记录载荷（E-0219 未决① 刀16 定谳） =====

/// 0x1e/0x1f 帧载荷（bac0 定谳文法：帧头后紧跟 N u16 → N 字节记录体）。
///
/// 记录体入链（FUN_6f30fbb0）：{+8 数据指针, +0xc 长=N, +0x10 分配量,
/// +0x14 slot, +0x15 本机泵旗标}；ade0 校验和按记录体整段计算。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordPayload<'a> {
    /// 载荷字节数 N（=RecordHead::payload_len）。
    pub len: u16,
    /// 载荷 N 字节（记录体）。
    pub bytes: &'a [u8],
}

impl<'a> RecordPayload<'a> {
    /// 在块明文 `head_pos` 处（帧头已定位）读载荷并返回 `(载荷, 下一帧位置)`。
    /// 载荷截断（N 越界）= None（引擎侧：bac0 记数穷尽即止流，+0x62c=end+1）。
    pub fn read_at(block: &'a [u8], head_pos: usize) -> Option<(Self, usize)> {
        let head = RecordHead::read_at(block, head_pos)?;
        let n = head.payload_len? as usize;
        let start = head_pos + head.head_len();
        let bytes = block.get(start..start.checked_add(n)?)?;
        Some((
            Self {
                len: n as u16,
                bytes,
            },
            start + n,
        ))
    }
}

/// 泵批次（FUN_6f3086a0 asm 定谳的记录体内层文法）：
/// `[发送者键 byte][命令流长 u16 LE][命令流 len 字节]`——批次共 3+len 字节，
/// 命令流首字节=子码（逐 case 体=E-0210 泵域，不属本解析面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandBatch<'a> {
    /// 批次头 byte0（FUN_6f30c590 以此查发送者，记录 +0x36 交叉）。
    pub sender_key: u8,
    /// 命令流字节数（u16 @批次 +1..+3）。
    pub len: u16,
    /// 命令流（首字节=子码；逐 case 体不解析）。
    pub commands: &'a [u8],
}

/// 迭代记录体内的泵批次：`pos` 起读一批，返回 `(批次, 下一位置)`。
///
/// 截断批次（头部/命令流不足）= None——引擎侧泵循环顶部探测（vt+0x18 调用，
/// 非零即退）对不完整批次静默容忍（真档 0x1f 空 N=2 记录 `6d 00` 即此形态：
/// len 域不齐 → 批次跳过 → 记录体无命令流，ade0 校验仍按整段计算）。
pub fn next_batch(payload: &[u8], pos: usize) -> Option<(CommandBatch<'_>, usize)> {
    let rest = payload.get(pos..)?;
    if rest.len() < 3 {
        return None;
    }
    let sender_key = rest[0];
    let len = u16::from_le_bytes([rest[1], rest[2]]) as usize;
    let commands = rest.get(3..3 + len)?;
    Some((
        CommandBatch {
            sender_key,
            len: len as u16,
            commands,
        },
        pos + 3 + len,
    ))
}

/// 0x7a2d 字节折叠原语（ade0 0x1e/0x1f 校验链的核心混合：
/// `(b * 0x7a2d) ^ b`，b 为零扩字节值，u32 算术）。
pub fn mix7a2d(b: u8) -> u32 {
    (u32::from(b) * 0x7a2d) ^ u32::from(b)
}

/// 0x1e/0x1f 记录校验值（FUN_6f30ade0 LAB_6f30aeb2 逐字转录，E-0212 rotate3
/// 同算法族）：
///
/// 1. `acc=0`；记录体按 dword 小端逐块 `acc = rotl32(acc ^ dword, 3)`
///    （`len>>2` 次）；
/// 2. 尾字节（`len&3` 个）`acc = (acc ^ b) << 3 | acc >> 29`——伪码原形高位
///    取 `acc` 自身；因 `b≤0xff` 不触位 29..31，与 `rotl32(acc ^ b, 3)` 代数
///    等价（探针向量 D' 钉定）；
/// 3. 校验值 = `子码 + Σ mix7a2d(acc 四字节)`（b3,b2,b1,b0）。
///
/// 门控（ade0 体，运行期域）：记录 slot<0x40、记录 +0x15 旗标与 env+0x610
/// 本机槽位形匹配、`env+0x278 > 3`（对局态）、`env+0x173c==0 ∨
/// +0x1744+slot*4 != 0`（逐槽记录使能）；param_1!=0 时校验值再按
/// [`checksum_fold_running`] 折进运行链 `env+0x227c`。
pub fn time_event_checksum(subcode: u8, payload: &[u8]) -> u32 {
    let mut acc: u32 = 0;
    let n_dword = payload.len() >> 2;
    for chunk in payload[..n_dword * 4].chunks_exact(4) {
        let d = u32::from_le_bytes(chunk.try_into().expect("chunks_exact(4) 4B"));
        acc = (acc ^ d).rotate_left(3);
    }
    for &b in &payload[n_dword * 4..] {
        // 伪码原形：(acc ^ b) << 3 | acc >> 29（== rotl3(acc^b)，见函数注）。
        acc = (acc ^ u32::from(b)).wrapping_shl(3) | acc.wrapping_shr(29);
    }
    let mut v = u32::from(subcode);
    for s in (0..32).step_by(8).rev() {
        v = v.wrapping_add(mix7a2d((acc >> s) as u8));
    }
    v
}

/// 校验值折叠进运行链（ade0 param_1!=0 支，`env+0x227c`）：
/// `running += Σ mix7a2d(value 四字节)`。
pub fn checksum_fold_running(running: u32, value: u32) -> u32 {
    let mut total = running;
    for s in (0..32).step_by(8).rev() {
        total = total.wrapping_add(mix7a2d((value >> s) as u8));
    }
    total
}

/// 0x1e/0x1f 帧链走查（bac0 文法）：从 `pos` 起逐帧（帧头+载荷），
/// 返回全部 `(帧头, 载荷, 帧尾位置)`；遇非 0x1e/0x1f 子码（schema 域）或
/// 截断即止。bac0 的 0x1f 续链/0x1e 断链语义属泵驱动域（循环旗标=(子码==0x1f)）
/// 不在此复刻。
pub fn walk_frames(block: &[u8], pos: usize) -> Vec<(RecordHead, RecordPayload<'_>, usize)> {
    let mut out = Vec::new();
    let mut cur = pos;
    while let Some(head) = RecordHead::read_at(block, cur) {
        if head.payload_len.is_none() {
            break;
        }
        let Some((payload, next)) = RecordPayload::read_at(block, cur) else {
            break;
        };
        out.push((head, payload, next));
        cur = next;
    }
    out
}
