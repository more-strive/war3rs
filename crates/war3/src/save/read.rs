//! 读侧（E-0076 槽 12 体+E-0080 块写入器镜像：ReadSession/ChunkStream/SaveArchiveRead/read_save_archive）。
use super::*;

// ---------------------------------------------------------------------------
// 读侧（E-0076 raw 槽 12 体 + E-0080 raw 块写入器镜像 + E-0092 勘误/域定案 +
// E-0081 zlib 形态 + E-0082 crc32；零桥消费在库证据，未证处不实现）
// ---------------------------------------------------------------------------

/// 读会话步进体（E-0076 raw 槽 12 体调用 `FUN_6f887140()`；活档 call rel32
/// @0x6f2f344d 直锚、序言 `55 8b ec` 函数起点——tests/save_e0112.rs 互证）。
/// 体未开：inflate 逐态归 zlib 1.1.4 公开源码域（E-0081）。
pub const FN_READ_SESSION_STEP: u32 = 0x6f88_7140;
/// 读会话步进后件（同上，call rel32 @0x6f2f3468 直锚；`8b d1` 薄壳形）。
pub const FN_READ_SESSION_STEP_POST: u32 = 0x6f88_7660;
/// 槽 12 体 inflateInit2_ 薄壳调用点（E-0092 §5 在档 0x6f2f3405；call rel32 →
/// [`FN_SESSION_SHELL_INFLATE`]，前置 `mov edx,0x6f986768` 版本串注入——E-0081
/// 版本门目标串，tests/save_e0112.rs 活档互证）。
pub const SLOT12_INIT_CALL_SITE: u32 = 0x6f2f_3405;
/// 槽 12 体窗口上界（活档字节：`55 8b ec` 序言起、`c2 10 00` ret 0x10 于
/// 0x6f2f3471 收尾——本窗零桥直读登记；仅作测试扫描窗界）。
pub const SLOT12_BODY_END: u32 = 0x6f2f_3474;

/// z_stream 头相对字段偏移（会话头基相对；E-0076 槽 11/12 填充式
/// {+0=入址,+4=入长,+8=0,+0xc=出址,+0x10=出长,+0x14=0} × zlib 1.1.x i386
/// z_stream 布局（E-0081：尺寸 0x38）逐槽对合；+0x20/+0x24 = zalloc/zfree，
/// 两会话回调对落位同证——字段名归 zlib 公开源码域，E-0081）。
pub const ZSTREAM_NEXT_IN_OFF: usize = 0x00;
pub const ZSTREAM_AVAIL_IN_OFF: usize = 0x04;
pub const ZSTREAM_TOTAL_IN_OFF: usize = 0x08;
pub const ZSTREAM_NEXT_OUT_OFF: usize = 0x0c;
pub const ZSTREAM_AVAIL_OUT_OFF: usize = 0x10;
pub const ZSTREAM_TOTAL_OUT_OFF: usize = 0x14;
pub const ZSTREAM_ZALLOC_OFF: usize = 0x20;
pub const ZSTREAM_ZFREE_OFF: usize = 0x24;

/// 读会话对象（槽 12 `FUN_6f2f33c0` 形态转录，E-0076 raw）。
///
/// 原版签名的地址字段（a=出址/next_out、c=入址/next_in）在 Rust 侧以切片
/// 喂养、不存指针；长度/计数按填充式转录。步进本体 [`FN_READ_SESSION_STEP`]
/// 体未开，产品侧展开走 [`read_save_archive`] 的 zlib 形态同形复用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadSession {
    /// +0x74 懒旗：false → 开启路径（memset 头 0x38 + 装回调对 + inflateInit2_
    /// 薄壳，E-0076 raw；Rust 侧仅转录「已开启」状态，薄壳语义在原版侧）。
    pub opened: bool,
    /// 头+`ZSTREAM_AVAIL_IN_OFF`（填充式 param_4 = d：输入压缩字节长）。
    pub avail_in: u32,
    /// 头+`ZSTREAM_TOTAL_IN_OFF`（每次槽调用清零；步进后为累计读入）。
    pub total_in: u32,
    /// 头+`ZSTREAM_AVAIL_OUT_OFF`（填充式 param_2 = b：期望输出长）。
    pub avail_out: u32,
    /// 头+`ZSTREAM_TOTAL_OUT_OFF`（每次槽调用清零；步进成功判据对象）。
    pub total_out: u32,
}

impl ReadSession {
    /// 槽 12 开启填充式：`open(avail_out, avail_in)`（原版 (a,b,c,d) 的出长 b /
    /// 入长 d；地址对由切片承担）。懒旗未置时走开启路径后填
    /// {入长@+4, 0@+8, 出长@+0x10, 0@+0x14}（E-0076 raw）。
    pub fn open(avail_out: u32, avail_in: u32) -> Self {
        Self {
            opened: true,
            avail_in,
            total_in: 0,
            avail_out,
            total_out: 0,
        }
    }

    /// 步进成功判据（槽 12 raw 原式：`step 返 0 && total_out == avail_out`——
    /// 满额解压才计成功；不满足时槽 12 返 0）。
    pub fn step_success(&self, step_return: i32) -> bool {
        step_return == 0 && self.total_out == self.avail_out
    }
}

/// 读侧错误（每变体锚定证据事实；语料/域未证处见详情档未决族）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveReadError {
    /// 块头 8B 不完整（档尾截断；E-0080 §2 块头 8B）。
    TruncatedHeader {
        /// 截断处文件偏移（= 会话游标镜像，E-0092 §3：字节文件偏移）。
        at: u64,
    },
    /// 头 kind 声明的载荷越档尾（E-0080 raw：kind = 载荷长低 16 位——
    /// 载荷 >0xFFFF 时读侧无法自档恢复长度，详情档未决③）。
    TruncatedPayload {
        /// 块头起始文件偏移。
        at: u64,
        /// 头声明值 kind。
        kind: u16,
    },
    /// 块序号不连续（E-0092 §5：会话 +0x54 u16 单调 +1；u16 回绕合法）。
    SeqGap {
        /// 应为的下一序号。
        expected: u16,
        /// 实读序号。
        got: u16,
    },
    /// zlib 展开失败（RFC1950 带头/FCHECK/adler32/Z_FINISH 长度等式——
    /// `mpq::inflate::zlib_decompress` 产品线串回传，E-0006 证据线）。
    Inflate(String),
}

/// 块序号单调步进（E-0092 §5：+0x54 u16 单调计数、回绕置 +0x58 旗标——
/// u16 回绕为合法步进）。
pub fn seq_step_ok(prev: u16, next: u16) -> bool {
    next == prev.wrapping_add(1)
}

/// 块流游标：档内连续 {8B 头，kind 载荷} 的镜像读（E-0080 raw 块写入器
/// FUN_6f2f2a80 的读侧对合：头写 (cur,8,0) → 载荷写 (cur,len,1)，载荷长
/// = kind 口径见 [`SaveReadError::TruncatedPayload`]）。
pub struct ChunkStream<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> ChunkStream<'a> {
    /// 自档起点起扫（会话游标初值/档级头未证——详情档未决⑤，不发明魔数）。
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    /// 当前文件偏移（= 会话游标 +0x210/+0x214 的 64 位镜像，E-0092 §3）。
    pub fn offset(&self) -> u64 {
        self.pos as u64
    }

    /// 已至档尾。
    pub fn at_end(&self) -> bool {
        self.pos >= self.data.len()
    }

    /// 取下一块 {块头, 载荷}；档尾返 `Ok(None)`。
    pub fn next_chunk(&mut self) -> Result<Option<(ChunkHeader, &'a [u8])>, SaveReadError> {
        if self.at_end() {
            return Ok(None);
        }
        if self.data.len() - self.pos < CHUNK_HEADER_LEN {
            return Err(SaveReadError::TruncatedHeader { at: self.offset() });
        }
        let mut raw = [0u8; CHUNK_HEADER_LEN];
        raw.copy_from_slice(&self.data[self.pos..self.pos + CHUNK_HEADER_LEN]);
        let hdr = ChunkHeader::decode(&raw);
        let payload_start = self.pos + CHUNK_HEADER_LEN;
        let kind = hdr.kind as usize;
        if kind > self.data.len() - payload_start {
            return Err(SaveReadError::TruncatedPayload {
                at: self.offset(),
                kind: hdr.kind,
            });
        }
        let payload = &self.data[payload_start..payload_start + kind];
        self.pos = payload_start + kind;
        Ok(Some((hdr, payload)))
    }
}

/// 读侧装配结果（[`read_save_archive`] 产物）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveArchiveRead {
    /// 逐块头（校验对原样回显——被哈希域已定案 E-0092 增补结论②〔crc1=
    /// 块头 8B〔+4 槽清零参与〕/crc2=载荷〕，读侧行为面仍不校验·真域校验
    /// 待后续写码刀）。
    pub blocks: Vec<ChunkHeader>,
    /// 载荷总长（= 拼接压缩流长度；块数即会话 +0x20c 块计数语义）。
    pub payload_total: usize,
    /// zlib（RFC1950）展开输出（长度 == 槽 12 avail_out 语义）。
    pub inflated: Vec<u8>,
    /// 槽 12 形态读会话对象（total_in/total_out 已按步进成功终态回填）。
    pub session: ReadSession,
}

/// 读侧主入口：块流解析 → 载荷拼接 → zlib 展开 → 会话对象组装。
///
/// - 块流：[`ChunkStream`]（8B 头 + kind 载荷，E-0080 raw 镜像）；块序按
///   [`seq_step_ok`] 连续性校验（E-0092 §5）。
/// - 展开：`crate::mpq::inflate::zlib_decompress`（RFC1950 带头 + adler32 +
///   Z_FINISH 长度等式，E-0006 产品线）——存档 deflate 会话 windowBits=+15
///   的 zlib 形态与其同形（E-0081/E-0092 §5），零包装复用；槽 12 windowBits
///   实参值未钉死（域 8..15，取 15 域上界对合写侧——详情档未决①）。
/// - `expected_len`：槽 12 param_2（avail_out）语义——调用方提供的期望输出长。
pub fn read_save_archive(
    file: &[u8],
    expected_len: usize,
) -> Result<SaveArchiveRead, SaveReadError> {
    let mut stream = ChunkStream::new(file);
    let mut blocks = Vec::new();
    let mut payload = Vec::new();
    let mut prev_seq: Option<u16> = None;
    while let Some((hdr, chunk)) = stream.next_chunk()? {
        if let Some(prev) = prev_seq {
            if !seq_step_ok(prev, hdr.seq) {
                return Err(SaveReadError::SeqGap {
                    expected: prev.wrapping_add(1),
                    got: hdr.seq,
                });
            }
        }
        prev_seq = Some(hdr.seq);
        payload.extend_from_slice(chunk);
        blocks.push(hdr);
    }
    let inflated = crate::mpq::inflate::zlib_decompress(&payload, expected_len)
        .map_err(SaveReadError::Inflate)?;
    let mut session = ReadSession::open(expected_len as u32, payload.len() as u32);
    session.total_in = payload.len() as u32;
    session.total_out = inflated.len() as u32;
    Ok(SaveArchiveRead {
        blocks,
        payload_total: payload.len(),
        inflated,
        session,
    })
}
