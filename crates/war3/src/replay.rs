//! 录像 .w3g 容器读侧（E-0214 P2 写码刀2）。
//!
//! 证据锚：docs/evidence/e0214.md（读取侧静态链 + 容器格式面 + 记录侧/泵交叉）。
//! 字段表=事实②（读侧 FUN_6f2f2600/FUN_6f2240 ↔ 写侧 FUN_6f2f2c40/FUN_6f2f2a80
//! 对合）；crc32 与块 deflate 复用在库实现（`save::crc32`〔E-0082，表 0x6fa69168
//! 同源〕× `mpq::inflate::zlib_decompress`〔E-0043 zlib 1.1.3〕）。
//! 块内命令流文法=外层帧 0x1e/0x1f 文法已闭合（E-0219 定谳①，见下
//! [`RecordHead`] 段）；**记录层=bac0 typed 分派全表闭合**（E-0219 增补
//! 2026-11-19 w36 判读刀：0x10/0x16/0x17/0x19/0x1a/0x1b/0x1c/0x20/0x21/0x22/
//! 0x23/0x2f typed 读器逐型定谳+装载循环极性勘误——装完一条 0x1f 含尾退出、
//! 非 0x1f 记录续读；0x30/0x31 计数数组族=u8 收口后 typed 全表完备）。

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

impl Replay {
    /// 全流明文（跨块拼接）：块=zlib 压缩分段（8192 明文一段）**非记录边界**
    /// ——记录跨块界切开延续（E-0230 增补4：runA2 0x1f 帧头/runA3 0x22 记录
    /// 体切半实证）——回放走查域=全块明文单一连续流（[`next_load_group`]）。
    pub fn plaintext(&self) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        for b in &self.blocks {
            out.extend_from_slice(&b.plain()?);
        }
        Ok(out)
    }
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
/// （刀16 定谳）。仅 0x1e/0x1f 帧带 N 域；其余子码帧头 1B，载荷定界=
/// typed 读器族（E-0219 增补 typed 全表，[`typed_body_len`]）不在本结构。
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

// ===== 回放读侧流走查（E-0219 定谳①+增补 typed 分派 × E-0230 增补4 跨块连续） =====
// ===== 2026-11-16 P2 录像回放刀；2026-11-19 w36 判读刀极性勘误+typed 全流解锁 ========

/// 回放流走查止步（结构化；引擎侧=止流/域外，**非错误**）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaybackStop {
    /// 帧头（子码+N u16）/载荷/typed 体在流尾截断或 cap 越限（bac0 止流形：
    /// 读原语置游标=end+1〔`env+0x62c = env+0x628+1`——截断与 blob/cstr
    /// cap 越限同哨兵〕；真档尾截尾 {2,3}B=0x1f 帧头前缀=记录中段截断，
    /// E-0230 增补4——残量在未落盘的下一块缓冲）。
    Truncated { offset: usize },
}

impl std::fmt::Display for PlaybackStop {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Truncated { offset } => write!(f, "记录在流尾截断（偏移 {offset:#x}）"),
        }
    }
}

/// 装载组单帧（bac0 帧路装链记录 `[子码][N u16][载荷 N]` 的走查投影）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamFrame<'a> {
    /// 外层帧头（子码+载荷长 N）。
    pub head: RecordHead,
    /// 载荷（记录体）。
    pub payload: &'a [u8],
    /// 记录校验值（[`time_event_checksum`]——ade0 0x1e/0x1f 校验链值，
    /// 审计面；运行链折叠 `env+0x227c` 的门控=运行期域，走查器不自动折）。
    pub checksum: u32,
    /// 帧头起点（全流偏移）。
    pub offset: usize,
}

/// 非帧类型记录（bac0 typed 分派装载；E-0219 增补 typed 全表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypedRecord {
    /// 子码（0x10/0x16/0x17/0x19/0x1a/0x1b/0x1c/0x20/0x21/0x22/0x23/0x2f
    /// 或 default 域 <0x10/>0x31）。
    pub subcode: u8,
    /// 记录起点（全流偏移，含子码字节）。
    pub offset: usize,
    /// 消费字节数（含子码；default 分支=1——FUN_6f30e9c0 玩家态清理无体）。
    pub len: usize,
}

/// 装载组（bac0 一次调用装载的记录集；E-0219 增补极性勘误：循环旗标
/// =(子码==0x1f)，**装完一条 0x1f 含尾即退出装载循环；0x1e 与一切非 0x1f
/// 记录续读**——原「0x1f 续链/0x1e 断链」倒置）。组内记录序=流序；
/// 走查侧（ade0）在处理完一条 0x1e 或 0x1f 后 break（0x1e 留链）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadGroup<'a> {
    /// 0x1e/0x1f 帧（命令帧）。
    pub frames: Vec<StreamFrame<'a>>,
    /// 非帧 typed 记录（0x22 缓存回声/0x10 游戏创建/…；走查分派=98d0 域，
    /// 本结构只承载定界与审计）。
    pub others: Vec<TypedRecord>,
    /// 组尾全流偏移（下一组起点=末记录尾；止步时=止步位置原样）。
    pub end: usize,
    /// 止步原因（None=组以 0x1f 含尾退出或流尽自然收尾）。
    pub stop: Option<PlaybackStop>,
}

/// typed 读器族读取结果（bac0 typed 分派；见 [`typed_body_len`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TypedRead {
    /// 体消费字节数（含子码字节）。
    Len(usize),
    /// default 分支：仅消费子码 1B（FUN_6f30e9c0）。
    DefaultSkip,
    /// 止流（截断/cap 越限——EOF 哨兵）。
    Stop,
}

/// cstr 读原语定界（6f04dcb0）：NUL 含消费；cap 内无 NUL（或流先尽）=止流。
fn cstr_len(stream: &[u8], pos: usize, cap: usize) -> Option<usize> {
    let end = (pos + cap).min(stream.len());
    stream[pos..end].iter().position(|&b| b == 0).map(|i| i + 1)
}

/// blob 读原语定界（6f83d410/6f83d4b0 族）：`[len u8][len 字节]`，len>cap=止流。
fn blob_u8_len(stream: &[u8], pos: usize, cap: u8) -> Option<usize> {
    let len = *stream.get(pos)? as usize;
    if len > cap as usize {
        return None;
    }
    stream.get(pos + 1..pos + 1 + len).map(|_| 1 + len)
}

/// blob 读原语定界（6f22f880/6f83d500 族）：`[len u16 LE][len 字节]`，len>cap=止流。
fn blob_u16_len(stream: &[u8], pos: usize, cap: u16) -> Option<usize> {
    let b = stream.get(pos..pos + 2)?;
    let len = u16::from_le_bytes([b[0], b[1]]) as usize;
    if len > cap as usize {
        return None;
    }
    stream.get(pos + 2..pos + 2 + len).map(|_| 2 + len)
}

/// 计数头定界（6f83d8b0/6f83d930/6f83d680 计数读器族）：
/// `[n u8]`，n>cap=止流；返回 (头跨距, n)。
fn count_header(stream: &[u8], pos: usize, cap: u8) -> Option<(usize, usize)> {
    let n = *stream.get(pos)? as usize;
    (n <= cap as usize).then_some((1, n))
}

/// 0x30 元素扫描（6f83eaa0：blob≤0x60 + 6f83d680(0x10)=`[m u8≤0x10][m 字节]`）。
fn elements_0x30_len(stream: &[u8], pos: usize, n: usize) -> Option<usize> {
    let mut cur = pos;
    for _ in 0..n {
        let blob = blob_u8_len(stream, cur, 0x60)?;
        let (hdr, m) = count_header(stream, cur + blob, 0x10)?;
        stream.get(cur + blob + hdr..cur + blob + hdr + m)?;
        cur += blob + hdr + m;
    }
    Some(cur - pos)
}

/// 0x31 元素扫描（6f83eac0：`[byte][dword][dword]`=9B 定长）。
fn elements_0x31_len(stream: &[u8], pos: usize, n: usize) -> Option<usize> {
    let end = pos.checked_add(n.checked_mul(9)?)?;
    stream.get(pos..end).map(|_| end - pos)
}

/// bac0 typed 分派单记录定界（E-0219 增补 typed 全表；跳表 0x6f30c0fc 索引
/// subcode-0x10∈[0,0x21]，体级读器逐型定谳——摘要
/// `evidence/summaries/e0219h-typed-dispatch.txt` 二节）。
///
/// 读原语：dword=6f04d4f0（4B）/byte=6f04d3b0/cstr=6f04dcb0（NUL 含消费或
/// cap 封顶=EOF 哨兵）/blob=读 len（u8/u16）→cap 校验→读 len 字节。
/// 返回值不含子码字节（[`TypedRead::Len`] 为**体+子码**合计——调用方直接
/// 推进游标）。
fn typed_read(stream: &[u8], pos: usize, subcode: u8) -> TypedRead {
    // pos=子码后一字节；流先尽（连子码都读不到）由调用方先行处理。
    let p = pos + 1;
    let rd = |n: usize| -> Option<usize> { stream.get(p..p + n).map(|_| n) };
    let body = match subcode {
        // 0x10（6f83e290）：
        // [dword][byte][cstr≤16][blob≤8][cstr≤32][cstr≤16][cstr≤128][dword×3]
        0x10 => rd(4)
            .and_then(|n| cstr_len(stream, p + n + 1, 16).map(|m| n + 1 + m))
            .and_then(|n| blob_u8_len(stream, p + n, 8).map(|m| n + m))
            .and_then(|n| cstr_len(stream, p + n, 32).map(|m| n + m))
            .and_then(|n| cstr_len(stream, p + n, 16).map(|m| n + m))
            .and_then(|n| cstr_len(stream, p + n, 128).map(|m| n + m))
            .and_then(|n| rd4(stream, p + n).map(|m| n + m))
            .and_then(|n| rd4(stream, p + n).map(|m| n + m))
            .and_then(|n| rd4(stream, p + n).map(|m| n + m)),
        // 0x16（6f83e450）：[byte][cstr≤16][blob≤8][dword]
        0x16 => cstr_len(stream, p + 1, 16)
            .and_then(|n| blob_u8_len(stream, p + 1 + n, 8).map(|m| n + m))
            .and_then(|n| rd4(stream, p + 1 + n).map(|m| n + m))
            .map(|n| 1 + n),
        // 0x17（6f83e480）：[dword][byte][dword][dword]（12B 体）
        0x17 => rd(4 + 1 + 4 + 4),
        // 0x19（6f83e400→6f22f880）：[u16 L≤0x80][L 字节]
        0x19 => blob_u16_len(stream, p, 0x80),
        // 0x1a/0x1b/0x1c（6f83e280/410/3f0）：[dword]
        0x1a | 0x1b | 0x1c => rd(4),
        // 0x20（6f83e420→6f83d500）：[byte][u16 L≤0x100][L 字节]
        0x20 => blob_u16_len(stream, p + 1, 0x100).map(|n| 1 + n),
        // 0x21（6f83e540）：[byte][byte]
        0x21 => rd(2),
        // 0x22（6f83e780→6f83d4b0）：[len u8≤0x60][len 字节]（缓存回声 blob）
        0x22 => blob_u8_len(stream, p, 0x60),
        // 0x23（6f83e790）：[dword][blob≤0x60][cnt u8≤0x10][cnt 字节]
        0x23 => blob_u8_len(stream, p + 4, 0x60)
            .and_then(|n| {
                let cnt = *stream.get(p + 4 + n)? as usize;
                (cnt <= 0x10)
                    .then(|| stream.get(p + 5 + n..p + 5 + n + cnt).map(|_| cnt))
                    .flatten()
                    .map(|c| n + 1 + c)
            })
            .map(|n| 4 + n),
        // 0x2f（6f83e670）：[dword][dword]
        0x2f => rd(4 + 4),
        // 0x30（6f83e690→6f83d8b0(0x10)，E-0219 增补二 u8 收口）：
        // [dword][dword][n u8≤0x10][n×{blob≤0x60+[m u8≤0x10][m bytes]}]
        0x30 => rd(8).and_then(|n| {
            let (hdr, cnt) = count_header(stream, p + n, 0x10)?;
            let elems = elements_0x30_len(stream, p + n + hdr, cnt)?;
            Some(n + hdr + elems)
        }),
        // 0x31（6f83e6c0→6f83d930(0x10)）：[dword][n u8≤0x10]
        // [n×{[byte][dword][dword]}]（元素=9B 定长）
        0x31 => rd(4).and_then(|n| {
            let (hdr, cnt) = count_header(stream, p + n, 0x10)?;
            let elems = elements_0x31_len(stream, p + n + hdr, cnt)?;
            Some(n + hdr + elems)
        }),
        // default（<0x10 或 >0x31）：消费子码 1B+FUN_6f30e9c0（玩家态清理）。
        _ => return TypedRead::DefaultSkip,
    };
    match body {
        Some(n) => TypedRead::Len(n + 1), // +1=子码字节
        None => TypedRead::Stop,
    }
}

/// dword 定界助手（6f04d4f0）。
fn rd4(stream: &[u8], pos: usize) -> Option<usize> {
    stream.get(pos..pos + 4).map(|_| 4)
}

/// 从全流明文 `pos` 起装载下一组（bac0 装载循环产品面，E-0219 增补极性）：
/// 逐记录 typed 分派（帧路 0x1e/0x1f=`[子码][N u16 LE][载荷 N]`，其余
/// typed 读器族逐型定界），**装完一条 0x1f（含尾）退出**；0x1e 与一切非
/// 0x1f 记录续读；止流（截断/cap 越限）即止——已装载记录保留在组内
///（typed 全表完备——无未证子码面）。
pub fn next_load_group(stream: &[u8], pos: usize) -> LoadGroup<'_> {
    let mut frames = Vec::new();
    let mut others = Vec::new();
    let mut cur = pos;
    let mut stop = None;
    loop {
        let Some(&subcode) = stream.get(cur) else {
            break; // 流尽（pos==len 或空流）
        };
        if subcode == SUBCODE_TIME_EVENT || subcode == SUBCODE_TIME_SLOT {
            // 帧路（判读① 维持）：帧头 3B（子码+N u16）+载荷 N，不足即止流
            //（bac0 end+1 形）。
            let Some(head) = RecordHead::read_at(stream, cur) else {
                stop = Some(PlaybackStop::Truncated { offset: cur });
                break;
            };
            let n = head.payload_len.expect("0x1e/0x1f 帧头必带 N 域") as usize;
            let Some(payload) = stream.get(cur + head.head_len()..cur + head.head_len() + n) else {
                stop = Some(PlaybackStop::Truncated { offset: cur });
                break;
            };
            frames.push(StreamFrame {
                head,
                payload,
                checksum: time_event_checksum(subcode, payload),
                offset: cur,
            });
            cur += head.head_len() + n;
            if subcode == SUBCODE_TIME_SLOT {
                break; // 0x1f 含尾退出（E-0219 增补极性勘误）
            }
            // 0x1e 续读（留链——ade0 走查侧才在 0x1e/0x1f 后 break）
            continue;
        }
        match typed_read(stream, cur, subcode) {
            TypedRead::Len(len) => {
                others.push(TypedRecord {
                    subcode,
                    offset: cur,
                    len,
                });
                cur += len;
            }
            TypedRead::DefaultSkip => {
                others.push(TypedRecord {
                    subcode,
                    offset: cur,
                    len: 1,
                });
                cur += 1;
            }
            TypedRead::Stop => {
                stop = Some(PlaybackStop::Truncated { offset: cur });
                break;
            }
        }
    }
    LoadGroup {
        frames,
        others,
        end: cur,
        stop,
    }
}

// ===== 记录侧编排（刀C；E-0214 事实③ 记录链五步序 × E-0219 外层格式写序） =====

//
// 证据链（全部在库，零新取证）：
// - E-0214 事实③：泵带触发点 FUN_6f3098d0 命令类型字节 *(param_1+0x14)==0x1b
//   （玩家离开族）∧ 记录态 +0x278==1 → FUN_6f2f3000("TempReplay.w3g", 魔数,
//   0x1b, 0x17ab|旗标)——网络侧自动开录；编排=FUN_6f2f1980(0x800,1) ctor →
//   FUN_6f2f3050 开档（游标初值 0x44=头先行）→ FUN_6f2f3000 写 {+0x230 魔数,
//   +0x234 版本, +0x238 构建} → FUN_6f2f2a80 逐块追加 → FUN_6f2f2c40 头落盘
//   （Ordinal_401(0x44)）→ FUN_6f2f3170 分片冲刷（≤0x8000 mode 3）；记录终点
//   FUN_6f311f50(0) → FUN_6f3122c0：TempReplay → "Replay\LastReplay.w3g" 落位
//   + FUN_6f3128d0(0)=SetRecordState(0) + 复位块。
// - E-0219 定谳①/②：外层帧写序三原语 FUN_6f311750（6f04dfa0 子码 byte →
//   6f04e050 N u16 LE → 6f04e350 载荷 N 字节）；载荷内层=泵批次链
//   [发送者键 byte][命令流长 u16 LE][命令流]（FUN_6f3086a0 asm 定谳）。
//
// 产品边界（UNPROVEN 显式在册，不写猜测字节）：
// 1. 块界驱动站点未证（FUN_6f2f2a80 静态调用方=0，E-0214 未决①），但**块宽
//    已由语料定案**（E-0230 增补3：三档原版 TempReplay 全部块 usize=8192 满块；
//    记录期块界=明文满 8192 即封、残量缓冲不落盘；帧可跨界切半——runA2 0x1f
//    帧头/runA3 0x22 记录体切半实证）——产品面=8192 阈值**自动封块**
//    （[`RECORD_BLOCK_WIDTH`]，含帧跨界切半）+ 显式 `seal_block`（提前封，
//    调用方定界）+ 收尾残量自动成尾块（真档尾块部分量形态：LastReplay blk1
//    3360/8192<块宽）。
// 2. deflate 压缩泵（FUN_6f78a4a0）无产品实现——本 Recorder 只产存储态块
//    （usize==csize 读侧合法，FUN_6f2240 usize≥csize 允许），压缩块沿留。
// 3. 块 0（游戏信息块，子码 0x00-0x1d 族）格式未证（E-0219 未决③）——Recorder
//    只写 0x1e/0x1f 命令帧块，不伪造游戏信息块；其余子码帧体 schema 未证
//    （E-0219 UNPROVEN u2）→ 写入门拒绝。
// 4. 逐 tick 记录驱动/真档对拍/运行期观察=K4 他机（E-0214 环境阻塞#3）。
// 5. 分片冲刷（FUN_6f2f3170 ≤0x8000 mode 3）为异步写线程冲刷面——同步模型下
//    落盘已即时，仅保留全序占位（SlicesFlushed 步）。

use std::fs::{self, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// 记录链触发命令（FUN_6f3098d0 命令类型字节 ==0x1b 玩家离开族；∧ 记录态
/// +0x278==1 才开录）。
pub const RECORD_START_COMMAND: u8 = 0x1b;
/// 记录块宽（明文字节；E-0230 增补3 语料定案：三档原版 TempReplay 全部块
/// usize=8192 满块，尾块部分量只在收尾出现——记录期块界=明文满 8192 即封、
/// 残量缓冲不落盘）。块界**驱动站点**静态未锚（E-0214 未决①）——产品面=
/// 固定阈值自动封块，与真档满块形态对合；真档压缩态块 csize<usize，本模型
/// 存储态 csize==usize（deflate 泵沿留，见模块尾边界 2）。
pub const RECORD_BLOCK_WIDTH: usize = 8192;
/// 开录档名（FUN_6f2f3000 参数 1，字面 @0x6fb69450）。
pub const TEMP_REPLAY_FILE: &str = "TempReplay.w3g";
/// 终点落位相对路径（FUN_6f3122c0 落点串族 "Replay\LastReplay.w3g"）。
pub const LAST_REPLAY_RELPATH: &str = "Replay\\LastReplay.w3g";
/// 落位目录/文件名分量（路径拼装用；证据串见 [`LAST_REPLAY_RELPATH`]）。
pub const LAST_REPLAY_DIR: &str = "Replay";
pub const LAST_REPLAY_NAME: &str = "LastReplay.w3g";

/// 记录链五步静态全序的阶段留痕（序=E-0214 事实③ 编排序）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordPhase {
    /// ①命令 0x1b 触发（FUN_6f3098d0 门：命令字节==0x1b ∧ 记录态==1）。
    Triggered,
    /// ②开录 TempReplay.w3g（FUN_6f2f1980 ctor → FUN_6f2f3050 游标初值 0x44
    /// 头先行 → FUN_6f2f3000 写 {魔数, 版本, 构建} 进 store 对象）。
    TempOpened { temp_path: Option<PathBuf> },
    /// ③块追加（FUN_6f2f2a80：目录项双 crc16+数据；存储态块）。
    BlockAppended { index: usize, bytes: usize },
    /// ④头落盘（FUN_6f2f2c40，Ordinal_401(0x44)——头域终值 pos/块数/展开合计）。
    HeaderFlushed { data_pos: u32 },
    /// ④′分片冲刷（FUN_6f2f3170 ≤0x8000 mode 3——同步模型已即时落盘，占位）。
    SlicesFlushed,
    /// ⑤落位 Replay\LastReplay.w3g + SetRecordState(0)+复位块（FUN_6f3122c0）。
    Placed { blocks: usize, bytes: usize },
}

/// Recorder 状态机（记录态门的产品面：+0x278 记录旗标 ↔ Idle/Recording；
/// SetRecordState(0) → Finalized 一次性终态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecorderState {
    /// 未开录（记录态 0）。
    Idle,
    /// 记录中（记录态 1，FUN_6f3098d0 门右支）。
    Recording,
    /// 已落位（FUN_6f3122c0 终点带后；本实例一次性，不回卷）。
    Finalized,
}

/// 记录侧错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordError {
    /// 触发门不中：命令字节 != 0x1b（FUN_6f3098d0 门左支=不开录）。
    NotTriggerCommand(u8),
    /// 状态机违例（当前态；各 API 期望态见契约注）。
    State(RecorderState),
    /// 帧子码写序未证（E-0219 UNPROVEN u2：仅 0x1e/0x1f 帧文法定谳）。
    UnprovenFrame(u8),
    /// 外层帧 N 域（u16）越界。
    PayloadTooLarge(usize),
    /// 批次命令流 len 域（u16）越界。
    BatchTooLarge(usize),
    /// 空块封块（csize 非零门，FUN_6f2240/FUN_6f2f2a80）。
    EmptyBlock,
    /// 块数据超目录项 csize/usize 字段宽（u16）。
    BlockTooLarge(usize),
    /// 落盘 IO 失败。
    Io(String),
    /// typed 记录体构造违例（cap 越限/内嵌 NUL/子码域外——E-0219 增补
    /// typed 全表写侧对偶的门面）。
    InvalidTypedBody(&'static str),
}

impl std::fmt::Display for RecordError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotTriggerCommand(c) => {
                write!(f, "非开录触发命令 0x1b（得 {c:#x}）")
            }
            Self::State(s) => write!(f, "记录状态机违例（当前 {s:?}）"),
            Self::InvalidTypedBody(what) => {
                write!(f, "typed 记录体违例（{what}）")
            }
            Self::UnprovenFrame(c) => {
                write!(f, "子码 {c:#x} 帧写序未证（仅 0x1e/0x1f）")
            }
            Self::PayloadTooLarge(n) => write!(f, "载荷 {n} 超 N 域 u16"),
            Self::BatchTooLarge(n) => write!(f, "命令流 {n} 超 len 域 u16"),
            Self::EmptyBlock => write!(f, "空块封块"),
            Self::BlockTooLarge(n) => write!(f, "块 {n} 超 csize/usize 域 u16"),
            Self::Io(e) => write!(f, "落盘 IO：{e}"),
        }
    }
}

impl std::error::Error for RecordError {}

/// 泵批次写入输入（命令流字节作为输入，命令域解析归 netcmd/E-0210 面不在此消费）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatchInput<'a> {
    /// 批次头 byte0（FUN_6f30c590 以此查发送者）。
    pub sender_key: u8,
    /// 命令流（首字节=子码；逐 case 体不解析）。
    pub commands: &'a [u8],
}

/// 收尾产物（头落盘序产出=LastReplay 内容；严格读侧可直接解析）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordOutcome {
    /// 终态容器字节（=头落盘后的 TempReplay 内容=落位的 LastReplay 内容）。
    pub bytes: Vec<u8>,
    /// 头终值快照（闭环校验用）。
    pub header: W3gHeader,
    /// 封块数（含收尾残块）。
    pub blocks: usize,
    /// TempReplay.w3g 落盘路径（纯内存=None；已迁出至 LastReplay）。
    pub temp_path: Option<PathBuf>,
    /// Replay\LastReplay.w3g 落位路径（纯内存=None）。
    pub last_replay_path: Option<PathBuf>,
}

/// 块 0 游戏创建记录（0x10）体输入（E-0219 增补 typed 全表写侧对偶——
/// 读器 6f83e290 定谳的 11 域；字段名=证据锚定位名〔引擎业务名未逐域
/// 定名〕，真档 runA 对拍值见 e0219h-typed-dispatch.txt 四节）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameCreateInfo<'a> {
    /// 域 1（dword；真档=1）。
    pub dword1: u32,
    /// 域 2（byte；真档=1）。
    pub byte1: u8,
    /// 域 3（cstr≤16；真档="WorldEdit"）。
    pub str1: &'a str,
    /// 域 4（blob≤8：[len u8][data]；真档 len=1 `00`）。
    pub blob4: &'a [u8],
    /// 域 5（cstr≤32；真档=中文名 27B）。
    pub str5: &'a str,
    /// 域 6（cstr≤16；真档=空串）。
    pub str6: &'a str,
    /// 域 7（cstr≤128；真档=79B 设置串）。
    pub str7: &'a str,
    /// 域 8/9/10（dword×3；真档=12/9/0x0135f758）。
    pub dword8: u32,
    pub dword9: u32,
    pub dword10: u32,
}

/// cstr 写入（6f04dcb0 读侧对偶：NUL 含消费；内嵌 NUL/cap 越限=违例）。
fn record_write_cstr(out: &mut Vec<u8>, text: &str, cap: usize) -> Result<(), RecordError> {
    let bytes = text.as_bytes();
    if bytes.contains(&0) {
        return Err(RecordError::InvalidTypedBody("cstr 内嵌 NUL"));
    }
    if bytes.len() + 1 > cap {
        return Err(RecordError::InvalidTypedBody("cstr cap 越限"));
    }
    out.extend_from_slice(bytes);
    out.push(0);
    Ok(())
}

/// blob≤8 写入（6f83d410 对偶：[len u8][data]，len>cap=违例）。
fn record_write_blob8(out: &mut Vec<u8>, data: &[u8]) -> Result<(), RecordError> {
    if data.len() > 8 {
        return Err(RecordError::InvalidTypedBody("blob8 越限"));
    }
    out.push(data.len() as u8);
    out.extend_from_slice(data);
    Ok(())
}

/// E-0219 定谳① 写序原语①：子码 byte（FUN_6f04dfa0）。
fn record_write_subcode(out: &mut Vec<u8>, subcode: u8) {
    out.push(subcode);
}

/// E-0219 定谳① 写序原语②：N u16 LE（FUN_6f04e050——刀16 定谳：实写值为
/// 载荷字节数 N）。
fn record_write_len_u16(out: &mut Vec<u8>, n: u16) {
    out.extend_from_slice(&n.to_le_bytes());
}

/// E-0219 定谳① 写序原语③：载荷 N 字节（FUN_6f04e350）。
fn record_write_payload(out: &mut Vec<u8>, payload: &[u8]) {
    out.extend_from_slice(payload);
}

/// 存储态块目录项（FUN_6f2f2a80 写侧：csize=usize=len；entry_crc16=fold16
/// (crc32(校验 u32 置 0 的 8B 目录项))、data_crc16=fold16(crc32(数据))——
/// 与 [`W3gBuilder`] 逐块落盘序同一算式，块追加时即席计算）。
fn stored_entry_bytes(data: &[u8]) -> [u8; 8] {
    let mut entry = [0u8; 8];
    let n = data.len() as u16; // 调用方已保证 ≤u16::MAX（BlockTooLarge 门）
    entry[0..2].copy_from_slice(&n.to_le_bytes());
    entry[2..4].copy_from_slice(&n.to_le_bytes());
    let entry_crc16 = fold16(crc32(&entry));
    let data_crc16 = fold16(crc32(data));
    let chk = ((data_crc16 as u32) << 16) | entry_crc16 as u32;
    entry[4..8].copy_from_slice(&chk.to_le_bytes());
    entry
}

fn record_io_err(e: std::io::Error) -> RecordError {
    RecordError::Io(e.to_string())
}

/// 录像记录编排器：E-0214 事实③ 记录链五步静态全序的产品面。
///
/// 内部即用 [`W3gBuilder`]（头落盘序复用刀10 既有面）；序列化三层=纯内存
/// （帧流→存储态块→容器字节）+ 可选落盘原语（`begin` 传 `Some(dir)` 时：
/// 开录建 `dir/TempReplay.w3g`〔头空间预留 0x44B〕→ 逐封块追加 → 收尾头回写
/// → 落位 `dir/Replay/LastReplay.w3g`）。
///
/// 全序（`steps` 留痕可断言）：
/// [`RecordPhase::Triggered`] → [`RecordPhase::TempOpened`] →
/// [`RecordPhase::BlockAppended`]×n → [`RecordPhase::HeaderFlushed`] →
/// [`RecordPhase::SlicesFlushed`] → [`RecordPhase::Placed`]。
#[derive(Debug)]
pub struct Recorder {
    state: RecorderState,
    dir: Option<PathBuf>,
    magic: u32,
    builder: W3gBuilder,
    /// 当前块累积（外层帧字节流；块界=调用方显式封）。
    current: Vec<u8>,
    sealed: usize,
    steps: Vec<RecordPhase>,
}

impl Default for Recorder {
    fn default() -> Self {
        Self::new()
    }
}

impl Recorder {
    pub fn new() -> Self {
        Recorder {
            state: RecorderState::Idle,
            dir: None,
            magic: 0,
            builder: W3gBuilder::new(),
            current: Vec::new(),
            sealed: 0,
            steps: Vec::new(),
        }
    }

    pub fn state(&self) -> RecorderState {
        self.state
    }

    /// 五步序留痕（静态全序断言面）。
    pub fn steps(&self) -> &[RecordPhase] {
        &self.steps
    }

    /// 已封块数。
    pub fn block_count(&self) -> usize {
        self.sealed
    }

    /// 当前块累积字节数。
    pub fn current_len(&self) -> usize {
        self.current.len()
    }

    /// 步骤①②③：开录。门=触发命令字节 ==0x1b（FUN_6f3098d0；不中即不开录，
    /// 与引擎左支同形）+ 状态门 Idle→Recording。
    ///
    /// `dir`=开录基目录（None=纯内存；Some 则 TempReplay.w3g 建于其下，证据
    /// 面为相对名〔游戏 CWD〕，产品面显式给基目录）。`build_flag`=+0x1c74 非零
    /// 支（`0x17ab|0x8000_0000`，事实③；真档 LastReplay 实测 0x800017ab）。
    pub fn begin(
        &mut self,
        dir: Option<&Path>,
        command: u8,
        magic: u32,
        build_flag: bool,
    ) -> Result<(), RecordError> {
        if self.state != RecorderState::Idle {
            return Err(RecordError::State(self.state));
        }
        if command != RECORD_START_COMMAND {
            return Err(RecordError::NotTriggerCommand(command));
        }
        // FUN_6f2f3050 开档：游标初值 0x44=头先行的直接字节证据——先落 0x44B
        // 头空间（内容为 store 对象域，头落盘在收尾）。
        let temp_path = dir.map(|d| d.to_path_buf().join(TEMP_REPLAY_FILE));
        if let Some(p) = &temp_path {
            let mut f = fs::File::create(p).map_err(record_io_err)?;
            f.write_all(&[0u8; 0x44]).map_err(record_io_err)?;
        }
        // FUN_6f2f3000：{+0x230 魔数, +0x234 版本 0x1b, +0x238 构建} 进 store
        // 对象（版本/构建常量由 W3gBuilder 头落盘序写）。
        self.magic = magic;
        let mut builder = W3gBuilder::new();
        builder.build_flag(build_flag);
        self.builder = builder;
        self.dir = dir.map(|d| d.to_path_buf());
        self.state = RecorderState::Recording;
        self.steps.push(RecordPhase::Triggered);
        self.steps.push(RecordPhase::TempOpened { temp_path });
        Ok(())
    }

    /// 步骤③（帧级）：外层帧写入（E-0219 定谳① 写序三原语：子码 byte →
    /// N u16 LE → 载荷 N 字节），累积进当前块；累积跨 [`RECORD_BLOCK_WIDTH`]
    /// 即**自动封满块**（E-0230 增补3：明文满 8192 即封——帧可跨界切半，
    /// 真档 runA2 0x1f 帧头/runA3 记录体切半实证；残量留缓冲不落盘）。
    ///
    /// 仅收 0x1e/0x1f 帧（帧路文法）；其余子码 typed 文法已全表闭合
    /// （E-0219 增补+增补二）——非帧记录走专用写方（如 0x22 回声=
    /// [`Recorder::push_round_hash`]），不经本门（保持帧路单一入口）。
    pub fn push_frame(&mut self, subcode: u8, payload: &[u8]) -> Result<(), RecordError> {
        if self.state != RecorderState::Recording {
            return Err(RecordError::State(self.state));
        }
        if subcode != SUBCODE_TIME_EVENT && subcode != SUBCODE_TIME_SLOT {
            return Err(RecordError::UnprovenFrame(subcode));
        }
        let n = u16::try_from(payload.len())
            .map_err(|_| RecordError::PayloadTooLarge(payload.len()))?;
        record_write_subcode(&mut self.current, subcode);
        record_write_len_u16(&mut self.current, n);
        record_write_payload(&mut self.current, payload);
        // 块宽自动封（8192≤u16 域，无尺寸门；块界驱动站点未证〔E-0214 未决①〕
        // → 固定阈值承载，E-0230 增补3 语料形态）。
        while self.current.len() >= RECORD_BLOCK_WIDTH {
            self.seal_bytes(RECORD_BLOCK_WIDTH)?;
        }
        Ok(())
    }

    /// 步骤③（typed 前缀·0x10）：游戏创建记录写入（真档块 0 首记录——
    /// E-0219 增补 typed 全表：[dword][byte][cstr≤16][blob≤8][cstr≤32]
    /// [cstr≤16][cstr≤128][dword×3]；读侧 6f83e290 对偶）。
    pub fn push_game_create(&mut self, info: &GameCreateInfo<'_>) -> Result<(), RecordError> {
        if self.state != RecorderState::Recording {
            return Err(RecordError::State(self.state));
        }
        record_write_subcode(&mut self.current, 0x10);
        let mut body = Vec::new();
        body.extend_from_slice(&info.dword1.to_le_bytes());
        body.push(info.byte1);
        record_write_cstr(&mut body, info.str1, 16)?;
        record_write_blob8(&mut body, info.blob4)?;
        record_write_cstr(&mut body, info.str5, 32)?;
        record_write_cstr(&mut body, info.str6, 16)?;
        record_write_cstr(&mut body, info.str7, 128)?;
        body.extend_from_slice(&info.dword8.to_le_bytes());
        body.extend_from_slice(&info.dword9.to_le_bytes());
        body.extend_from_slice(&info.dword10.to_le_bytes());
        self.current.extend_from_slice(&body);
        while self.current.len() >= RECORD_BLOCK_WIDTH {
            self.seal_bytes(RECORD_BLOCK_WIDTH)?;
        }
        Ok(())
    }

    /// 步骤③（typed 前缀·0x19）：槽位设置 blob 记录（[u16 L≤0x80][L 字节]；
    /// 读侧 6f22f880 对偶——真档块 0 第二记录，79B 槽位数据）。
    pub fn push_slot_blob(&mut self, data: &[u8]) -> Result<(), RecordError> {
        if self.state != RecorderState::Recording {
            return Err(RecordError::State(self.state));
        }
        if data.len() > 0x80 {
            return Err(RecordError::InvalidTypedBody("0x19 blob cap 越限"));
        }
        record_write_subcode(&mut self.current, 0x19);
        record_write_len_u16(&mut self.current, data.len() as u16);
        record_write_payload(&mut self.current, data);
        while self.current.len() >= RECORD_BLOCK_WIDTH {
            self.seal_bytes(RECORD_BLOCK_WIDTH)?;
        }
        Ok(())
    }

    /// 步骤③（typed 前缀·0x1a/0x1b/0x1c）：dword 记录（读侧 6f83e280/
    /// 410/3f0 对偶——真档块 0 三连记 dword=1）。
    pub fn push_typed_dword(&mut self, subcode: u8, value: u32) -> Result<(), RecordError> {
        if self.state != RecorderState::Recording {
            return Err(RecordError::State(self.state));
        }
        if !matches!(subcode, 0x1a | 0x1b | 0x1c) {
            return Err(RecordError::InvalidTypedBody("dword 记录子码域外"));
        }
        record_write_subcode(&mut self.current, subcode);
        record_write_payload(&mut self.current, &value.to_le_bytes());
        while self.current.len() >= RECORD_BLOCK_WIDTH {
            self.seal_bytes(RECORD_BLOCK_WIDTH)?;
        }
        Ok(())
    }

    /// 步骤③（0x22 回声）：回合哈希记录写入（E-0219 增补二 u9 定谳：引擎
    /// 在 0x1f 帧处理后以 CDataStoreCache<97> 写 [env+0x1c64] dword → 读回
    /// {len=4,data} → FUN_6f2feb10(0x22, blob) 落 `[0x22][04][hash LE]`）。
    /// 哈希值=宿主显式供给（引擎 FUN_6f3130c0 五项 rotl3 折叠=运行期域：
    /// env+0x1c70〔0x2f8≠0 时 6f3071d0 覆写〕/6f025d00 枚举折叠^0x17ab/
    /// DAT_6fbe40a4+0x40·+0x50/6f3131a0 RNG 项——公式在档 e0219.md 增补二）。
    /// 真档对齐：逐 0x1f 帧后跟 0x22 记录（E-0230 增补6 主流形态）。
    pub fn push_round_hash(&mut self, hash: u32) -> Result<(), RecordError> {
        if self.state != RecorderState::Recording {
            return Err(RecordError::State(self.state));
        }
        record_write_subcode(&mut self.current, 0x22);
        self.current.push(4);
        self.current.extend_from_slice(&hash.to_le_bytes());
        // 块宽自动封（同 push_frame）。
        while self.current.len() >= RECORD_BLOCK_WIDTH {
            self.seal_bytes(RECORD_BLOCK_WIDTH)?;
        }
        Ok(())
    }
    /// 步骤③（批次级）：泵批次链帧——载荷=批次链拼接（每批 [发送者键 byte]
    /// [命令流长 u16 LE][命令流]，E-0219 定谳②；读侧 `next_batch` 逐批消费）。
    /// 命令流字节作为输入，命令域不解析（netcmd/E-0210 面）。
    pub fn push_command_batch(
        &mut self,
        subcode: u8,
        batches: &[BatchInput<'_>],
    ) -> Result<(), RecordError> {
        let mut payload = Vec::new();
        for b in batches {
            let len = u16::try_from(b.commands.len())
                .map_err(|_| RecordError::BatchTooLarge(b.commands.len()))?;
            payload.push(b.sender_key);
            payload.extend_from_slice(&len.to_le_bytes());
            payload.extend_from_slice(b.commands);
        }
        self.push_frame(subcode, &payload)
    }

    /// 步骤③（块级）：封块——当前帧流累积全部成一个存储态块（FUN_6f2f2a80：
    /// 目录项双 crc16+数据）。提前封块面（块界驱动站点未证〔E-0214 未决①〕→
    /// 调用方显式定界）；满块自动封见 [`Self::push_frame`]；返回块序号。
    pub fn seal_block(&mut self) -> Result<usize, RecordError> {
        if self.state != RecorderState::Recording {
            return Err(RecordError::State(self.state));
        }
        if self.current.is_empty() {
            return Err(RecordError::EmptyBlock);
        }
        if self.current.len() > u16::MAX as usize {
            return Err(RecordError::BlockTooLarge(self.current.len()));
        }
        self.seal_bytes(self.current.len())
    }

    /// 封块内核：取当前帧流**前 `take` 字节**成块（目录项双 crc16+数据+落盘
    /// 追加），余量留缓冲。`take` 由调用方保证 >0 ∧ ≤u16 域 ∧ ≤current.len()
    /// （[`seal_block`] 门后全量；[`push_frame`] 自动封恒
    /// [`RECORD_BLOCK_WIDTH`]≤u16 域）。跨界切半形态=真档实证（E-0230 增补4：
    /// 块=zlib 压缩分段非记录边界，0x1f 帧头/0x22 记录体切半跨界）。
    fn seal_bytes(&mut self, take: usize) -> Result<usize, RecordError> {
        debug_assert!(take > 0 && take <= self.current.len() && take <= u16::MAX as usize);
        // 异步写 mode 0（目录项）/1（数据）的同步模型：追加即落。
        if let Some(dir) = self.dir.as_ref() {
            let entry = stored_entry_bytes(&self.current[..take]);
            let mut f = OpenOptions::new()
                .append(true)
                .open(dir.join(TEMP_REPLAY_FILE))
                .map_err(record_io_err)?;
            f.write_all(&entry).map_err(record_io_err)?;
            f.write_all(&self.current[..take]).map_err(record_io_err)?;
        }
        let block: Vec<u8> = self.current.drain(..take).collect();
        self.builder.push_stored(&block);
        let index = self.sealed;
        let bytes = block.len();
        self.sealed += 1;
        self.steps.push(RecordPhase::BlockAppended { index, bytes });
        Ok(index)
    }

    /// 步骤④④′⑤：收尾——残量自动成尾块（真档尾块部分量形态：LastReplay
    /// blk1 3360/8192）→ 头落盘（FUN_6f2f2c40）→ 分片冲刷占位（FUN_6f2f3170）
    /// → 落位 Replay\LastReplay.w3g + SetRecordState(0)+复位块（FUN_6f3122c0）。
    ///
    /// 引擎终点带挂于 CNetData 会话末段（FUN_6f311f50(0)）；产品面显式收口。
    /// 产物经严格读侧 [`parse`] 自检（不合法即 [`RecordError::Io`]——编程错误面）。
    pub fn finish(&mut self) -> Result<RecordOutcome, RecordError> {
        if self.state != RecorderState::Recording {
            return Err(RecordError::State(self.state));
        }
        if !self.current.is_empty() {
            self.seal_block()?;
        }
        // ④ 头落盘：W3gBuilder 既有头落盘序（游标 0x44 先行 → 终值头
        // {pos=尾位置, 展开量合计, 块数, 魔数/版本/构建} + CRC 清零窗）。
        let bytes = self.builder.build(self.magic);
        if let Some(dir) = self.dir.as_ref() {
            let temp = dir.join(TEMP_REPLAY_FILE);
            let mut f = OpenOptions::new()
                .write(true)
                .open(&temp)
                .map_err(record_io_err)?;
            let flen = f.metadata().map_err(record_io_err)?.len();
            if flen != bytes.len() as u64 {
                return Err(RecordError::Io(format!(
                    "TempReplay 长度不符：盘 {flen} vs 内存 {}",
                    bytes.len()
                )));
            }
            f.seek(SeekFrom::Start(0)).map_err(record_io_err)?;
            f.write_all(&bytes[..0x44]).map_err(record_io_err)?;
        }
        // 严格读侧自检（收尾产物必须全门通过）。
        let replay = parse(&bytes).map_err(|e| RecordError::Io(format!("收尾自检失败：{e}")))?;
        self.steps.push(RecordPhase::HeaderFlushed {
            data_pos: replay.header.data_pos,
        });
        self.steps.push(RecordPhase::SlicesFlushed);
        // ⑤ 落位：TempReplay → Replay\LastReplay.w3g（既有则覆盖——真机每局
        // 重写 LastReplay 形态）。
        let last_replay_path = match self.dir.as_ref() {
            None => None,
            Some(dir) => {
                let p = dir.join(LAST_REPLAY_DIR).join(LAST_REPLAY_NAME);
                fs::create_dir_all(p.parent().expect("两段 join 必有父")).map_err(record_io_err)?;
                if p.exists() {
                    fs::remove_file(&p).map_err(record_io_err)?;
                }
                fs::rename(dir.join(TEMP_REPLAY_FILE), &p).map_err(record_io_err)?;
                Some(p)
            }
        };
        self.steps.push(RecordPhase::Placed {
            blocks: self.sealed,
            bytes: bytes.len(),
        });
        self.state = RecorderState::Finalized;
        // 复位块（FUN_6f3122c0 终点带）；Finalized 一次性，builder 不复用。
        self.builder = W3gBuilder::new();
        Ok(RecordOutcome {
            bytes,
            header: replay.header,
            blocks: self.sealed,
            temp_path: self.dir.as_ref().map(|d| d.join(TEMP_REPLAY_FILE)),
            last_replay_path,
        })
    }
}
