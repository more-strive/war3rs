//! 块格式与对象面（E-0081 zlib 会话契约+CRC_TABLE/crc32+ChunkHeader 8B+游标/CSaveGame 偏移+主/Chunked vtable 30 槽+两 chunked 表+字段模型）。

// ---------------------------------------------------------------------------
// zlib 会话契约（E-0081 §1；窗口/等级参数是否恒定见 E-0081 未决④）
// ---------------------------------------------------------------------------

/// ZLIB_VERSION（版本门比对串，E-0081）。
pub const ZLIB_VERSION: &str = "1.1.4";
/// z_stream 结构尺寸（zlib 1.1.x i386 布局，E-0081）。
pub const Z_STREAM_SIZE: u32 = 0x38;
/// Z_DEFLATED（method，E-0081：p1==8）。
pub const Z_DEFLATED: u32 = 8;
/// 压缩等级默认（level=EDX 默认 6=Z_DEFAULT_COMPRESSION，E-0081）。
pub const Z_DEFAULT_COMPRESSION_LEVEL: u32 = 6;
/// 存档会话① windowBits 实参（0xf=15；E-0092 §5 收口 E-0081 未决④：deflate
/// 初始化薄壳全引擎唯一调用点即槽 11 写会话开启体——写侧 15 为唯一实例）。
pub const SAVE_WINDOW_BITS: u32 = 15;
/// 存档会话① memLevel 实参（E-0081：p3∈1..9，传 8）。
pub const SAVE_MEM_LEVEL: u32 = 8;
/// Z_DEFAULT_STRATEGY（strategy<3，传 0，E-0081）。
pub const Z_DEFAULT_STRATEGY: u32 = 0;
/// Z_VERSION_ERROR（E-0081：0xfffffffa=-6 数值一致）。
pub const Z_VERSION_ERROR: i32 = -6;
/// Z_STREAM_ERROR（E-0081：-2）。
pub const Z_STREAM_ERROR: i32 = -2;
/// Z_BUF_ERROR（E-0081：-5）。
pub const Z_BUF_ERROR: i32 = -5;

/// 压缩流步进状态机三态（E-0080 §1；zlib 内部机制归位，E-0081）。
pub const STREAM_STATES: [u32; 3] = [0x2a, 0x71, 0x29a];

/// zlib 1.1.4 `z_errmsg[10]`（zutil.c；槽序活档直读互证：10 指针全命中，
/// 含两个空串槽）。
pub const Z_ERRMSG: [&str; 10] = [
    "need dictionary",
    "stream end",
    "",
    "file error",
    "stream error",
    "data error",
    "insufficient memory",
    "buffer error",
    "incompatible version",
    "",
];

/// zlib `ERR_MSG(err)` 索引式（`z_errmsg[Z_NEED_DICT - err]`，Z_NEED_DICT=2）；
/// 越界返回 `None`。
pub fn z_errmsg_for(err: i32) -> Option<&'static str> {
    let idx = 2 - err;
    if (0..10).contains(&idx) {
        Z_ERRMSG.get(idx as usize).copied()
    } else {
        None
    }
}

/// inflate 状态重置四初值（0xc 间隔直读转录，E-0081：FUN_6f886530）。
pub const INFLATE_INIT_QUAD: [u16; 4] = [0, 4, 4, 4];

// ---------------------------------------------------------------------------
// zlib crc32（E-0082 §1：FUN_6f887830 = 标准 zlib crc32；表 0x6fa69168
// 活档直读 256/256 与标准表全等——tests/save_e0082.rs 互证）
// ---------------------------------------------------------------------------

/// 反射多项式（zlib crc32 生成多项式）。
pub const CRC_POLY_REFLECTED: u32 = 0xEDB8_8320;

const fn build_crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut n = 0;
    while n < 256 {
        let mut c = n as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 {
                CRC_POLY_REFLECTED ^ (c >> 1)
            } else {
                c >> 1
            };
            k += 1;
        }
        table[n] = c;
        n += 1;
    }
    table
}

/// zlib crc 表（编译期生成；与冻结档 0x6fa69168 表逐值相等由测试锚定）。
pub const CRC_TABLE: [u32; 256] = build_crc_table();

/// zlib `crc32(crc, buf, len)` 语义：`~crc` 首尾、表驱动逐字节
/// （原版 8 字节展开 + 尾逐字节为同语义优化，E-0082 §1）。
pub fn crc32_update(crc: u32, data: &[u8]) -> u32 {
    let mut c = !crc;
    for &b in data {
        c = CRC_TABLE[((c ^ b as u32) & 0xff) as usize] ^ (c >> 8);
    }
    !c
}

/// 单段 crc32（等价 `crc32_update(0, data)`）。
pub fn crc32(data: &[u8]) -> u32 {
    crc32_update(0, data)
}

// ---------------------------------------------------------------------------
// 8B 块头（E-0080 §2；最终布局以 raw 伪码为准：4×u16）
// ---------------------------------------------------------------------------

/// 块头长度（字节）。
pub const CHUNK_HEADER_LEN: usize = 8;

/// 8B 块头 = **4×u16 `{类型, 序号, 校验1, 校验2}`**（raw `FUN_6f2f2a80` 伪码：
/// `buf` 为 `u16*`，`buf[0]=src[6]` 类型、`buf[1]=seq`、`buf[2]/buf[3]` 为两次
/// **独立** `FUN_6f2f1fc0()` 调用的折叠值——摘要中的 `*(u32*)(buf+2)=0` 是被
/// 校验对覆盖的瞬态清零，非终态字段；写长 8 = 4×u16 字节账吻合）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkHeader {
    /// 载荷长度低 16 位（源 +0xC 槽 `src[6]`，E-0119 事实②）；
    /// 同线 RTTI 直证该 8B 结构类型名 = `NetGameStore::ChunkHeader`。
    pub kind: u16,
    /// 块序号（域定案 E-0092 §5：会话 +0x54 u16 单调计数，回绕置 +0x58 旗标）。
    pub seq: u16,
    /// 校验对：清零双槽后的 8B 块头 CRC32、完整载荷 CRC32 各自 fold16
    /// （E-0092 增补取证注记结论②）。
    pub checksum: [u16; 2],
}

impl ChunkHeader {
    /// 块头校验折叠公式 `(v>>16)^v`（E-0082 §1：块头 u16 校验闭合形）。
    pub fn checksum_fold(v: u32) -> u16 {
        ((v >> 16) ^ v) as u16
    }

    /// 按原版写侧形态构造（两次独立校验源调用 v6/v7 各自折叠）。
    pub fn with_folds(kind: u16, seq: u16, v6: u32, v7: u32) -> Self {
        Self {
            kind,
            seq,
            checksum: [Self::checksum_fold(v6), Self::checksum_fold(v7)],
        }
    }

    /// 按载荷构造真实写侧块头（E-0092 增补结论②；FUN_6f2f2a80）。
    ///
    /// 先写 kind/seq、清零 +4 的完整 dword，再分别计算 8B 头与完整载荷
    /// 的 CRC32（0x6f2f2b00/0x6f2f2b0d），最后折叠写回 +4/+6。
    /// kind 仅承载长度低 16 位；大块的长度恢复限制见 E-0119 未决③。
    pub fn for_payload(payload: &[u8], seq: u16) -> Self {
        let header = Self {
            kind: payload.len() as u16,
            seq,
            checksum: [0, 0],
        };
        let header_crc = crc32(&header.encode());
        let payload_crc = crc32(payload);
        Self::with_folds(header.kind, seq, header_crc, payload_crc)
    }

    /// 编码为 8 字节小端布局（buf 写序：类型、序号、校验1、校验2）。
    pub fn encode(&self) -> [u8; CHUNK_HEADER_LEN] {
        let mut out = [0u8; CHUNK_HEADER_LEN];
        out[0..2].copy_from_slice(&self.kind.to_le_bytes());
        out[2..4].copy_from_slice(&self.seq.to_le_bytes());
        out[4..6].copy_from_slice(&self.checksum[0].to_le_bytes());
        out[6..8].copy_from_slice(&self.checksum[1].to_le_bytes());
        out
    }

    /// 从 8 字节小端布局解码。
    pub fn decode(bytes: &[u8; CHUNK_HEADER_LEN]) -> Self {
        Self {
            kind: u16::from_le_bytes([bytes[0], bytes[1]]),
            seq: u16::from_le_bytes([bytes[2], bytes[3]]),
            checksum: [
                u16::from_le_bytes([bytes[4], bytes[5]]),
                u16::from_le_bytes([bytes[6], bytes[7]]),
            ],
        }
    }
}

// ---------------------------------------------------------------------------
// 64 位文件偏移游标（E-0080 §2 算术 + E-0092 §3 语义勘误：+0x210/+0x214
// = 字节偏移而非位游标——工作者侧 SetFilePointer(h, low, &high) 实锚）
// ---------------------------------------------------------------------------

/// this+0x210：文件偏移低双字（E-0080/E-0092 §3）。
pub const CURSOR_POS_OFF: u32 = 0x210;
/// this+0x214：文件偏移高双字（E-0080/E-0092 §3）。
pub const CURSOR_CARRY_OFF: u32 = 0x214;
/// this+0x100：AsyncFile ctx 键 id 绑定域（非 0 = 已绑，兼写路径门——写
/// 分发三站 `mov ecx,[edi+0x100]` 直证 = FUN_6f879dd0 的 ECX 键 id 实参
/// @0x6f2f2b2e/0x6f2f2b56/0x6f2f2d47〔E-0092 增补结论①〕；失败路径前检
/// FUN_6f2f2f10 键门非零才走关闭对，收闭后清此位〔增补结论④〕）。
pub const WRITE_SESSION_GATE_OFF: u32 = 0x100;
/// this+0x208：末块载荷长（成功路径存 `src[6]` 长度；raw 伪码/E-0092 F5）。
pub const LAST_PAYLOAD_LEN_OFF: u32 = 0x208;
/// this+0x20c：块计数（每块成功 `+1`；raw 伪码/E-0092 F5——槽 14 回拷对
/// +0x218←+0x20c 的源字段即此）。
pub const BLOCK_COUNT_OFF: u32 = 0x20c;
/// 会话 +0x54：u16 序号计数器（ASYNCFILEOP 入队自增；回绕置 +0x58 旗标——
/// E-0092 事实①/§5：块头序号域即此单调计数）。
pub const SESSION_SEQ_COUNTER_OFF: u32 = 0x54;
pub const SESSION_SEQ_WRAP_FLAG_OFF: u32 = 0x58;
/// 槽 14 三对回拷 {目的, 源}（E-0076 §2：+0x21c←+0x210、+0x220←+0x214、
/// +0x218←+0x20c——文件偏移/块计数回退的双缓冲对拷）。
pub const SLOT14_ROLLBACK_COPIES: [(u32, u32); 3] =
    [(0x21c, 0x210), (0x220, 0x214), (0x218, 0x20c)];

/// 64 位文件偏移游标（+0x210 低双字 / +0x214 高双字的算术转录）。
///
/// 推进式按 raw `FUN_6f2f2a80` 原式：头写后 `lo += 8; hi += (0xffff_fff7 < 旧lo)`
/// （`0xffff_fff7 = !8`，条件等价于低双字加法回绕）；载荷写后同式
/// `CARRY4(lo, len)`。语义（字节文件偏移）经 E-0092 §3 工作者侧
/// SetFilePointer 实锚勘误 E-0080 的「位寻址流」口径。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileOffsetCursor {
    /// +0x210 偏移低双字。
    pub lo: u32,
    /// +0x214 偏移高双字。
    pub hi: u32,
}

impl FileOffsetCursor {
    pub const fn new() -> Self {
        Self { lo: 0, hi: 0 }
    }

    /// 写后推进（锚：8B 块头 n=8 / 载荷 n=长度；低双字回绕进高位）。
    pub fn advance(&mut self, n: u32) {
        let old = self.lo;
        self.lo = old.wrapping_add(n);
        if old.checked_add(n).is_none() {
            self.hi = self.hi.wrapping_add(1);
        }
    }
}

impl Default for FileOffsetCursor {
    fn default() -> Self {
        Self::new()
    }
}

// ---------------------------------------------------------------------------
// CSaveGame 主虚表 30 槽（E-0076 §0 零桥直读；活档互证见 tests/save_e0067.rs）
// ---------------------------------------------------------------------------

/// 槽 0-3：与 CDataStoreChunked 主表槽 0-3 逐址相同（继承链零覆写，E-0076 §1）。
pub const SLOT_DTORS: [usize; 4] = [0, 1, 2, 3];
/// 槽 2 = 分块 Seek / 槽 3 = 双块滑动窗口读写核（语义在分块层，E-0067 §3）。
pub const SLOT_CHUNK_SEEK: usize = 2;
pub const SLOT_CHUNK_READWRITE: usize = 3;
/// 槽 7-10：与分块主表槽 7-10 逐址相同（小件族，E-0076 §1）。
pub const SLOT_CHUNK_SMALL: [usize; 4] = [7, 8, 9, 10];
/// 槽 11 = 会话①开启（FUN_6f2f1db0：deflateInit2_ 压缩写会话；E-0076 §2）。
pub const SLOT_SESSION_OPEN_DEFLATE: usize = 11;
/// 槽 12 = 会话②开启（FUN_6f2f33c0：inflateInit2_ 解压读会话；E-0076 §2）。
pub const SLOT_SESSION_OPEN_INFLATE: usize = 12;
/// 槽 13 = 写编排执行 thunk（E-0082 §3 唯一入口）。
pub const SLOT_WRITE_EXEC: usize = 13;
/// 槽 14 = 位游标回退三对回拷（FUN_6f2f2060，E-0076 §2/E-0080 §3）。
pub const SLOT_CURSOR_ROLLBACK: usize = 14;
/// 槽 15 = 联机 GameSetup 槽位/哈希注册族（FUN_6f22fb40 4962B，E-0076 §3）。
pub const SLOT_GAMESETUP_REG: usize = 15;
/// 槽 16/20/25：非代码条目 0x6fa75168/0x6fa751b0/0x6fa751f8（0x48 等距，
/// 疑 COL/二级表穿插——语义未证记档，E-0076 未决②）。
pub const SLOT_NON_CODE: [usize; 3] = [16, 20, 25];

/// CSaveGame 主虚表 30 槽冻结转录（基址 [`CSAVEGAME_VTABLE_VA`]，E-0076）。
pub const SAVEGAME_VTABLE: [u32; 30] = [
    0x6f78ba90, // 0  分块层共享（析构/释放族）
    0x6f78b770, // 1  分块层共享
    0x6f78b7a0, // 2  分块 Seek
    0x6f78b8c0, // 3  双块滑动窗口读写核
    0x6f1bf1f0, // 4  CSaveGame 特有（语义名未证）
    0x6f1c32c0, // 5  CSaveGame 特有
    0x6f0344b0, // 6  与分块主表槽 6 同址（实测；E-0076 登记面为 0-3/7-10）
    0x6f78bd60, // 7  分块层共享（小件族）
    0x6f78b3e0, // 8  分块层共享
    0x6f78b730, // 9  分块层共享
    0x6f78b3d0, // 10 分块层共享
    0x6f2f1db0, // 11 会话①开启（deflate 压缩写会话）
    0x6f2f33c0, // 12 会话②开启（inflate 解压读会话）
    0x6f2f2050, // 13 写编排 thunk → FUN_6f2f2a80
    0x6f2f2060, // 14 位游标回退三对回拷
    0x6f22fb40, // 15 联机 GameSetup 槽位/哈希注册族
    0x6fa75168, // 16 非代码条目（0x48 等距族）
    0x6f210bc0, // 17 CSaveGame 特有（语义名未证）
    0x6f228980, // 18 CSaveGame 特有
    0x6f21e770, // 19 CSaveGame 特有
    0x6fa751b0, // 20 非代码条目
    0x6f1c43a0, // 21 CSaveGame 特有
    0x6f1c48f0, // 22 CSaveGame 特有
    0x6f1bef20, // 23 CSaveGame 特有
    0x6f1c1b00, // 24 CSaveGame 特有
    0x6fa751f8, // 25 非代码条目
    0x6f1c43c0, // 26 CSaveGame 特有
    0x6f1c49c0, // 27 CSaveGame 特有
    0x6f1bef50, // 28 CSaveGame 特有
    0x6f1c1b40, // 29 CSaveGame 特有
];

// ---------------------------------------------------------------------------
// CDataStoreChunked 两虚表（E-0067 §2/§3）
// ---------------------------------------------------------------------------

/// 回收器子件表 6 槽冻结转录（`TExtraInstanceRecycler<Chunk>`；槽 2 经
/// E-0080 raw 调用形状为分配入口、槽 5 = 0x6facca50 未定义过程——E-0067 未决②）。
pub const CHUNKED_RECYCLER_VTABLE: [u32; 6] = [
    0x6f78afe0, // 0
    0x6f78b1e0, // 1 → thunk 0x6f78a400
    0x6f78a3c0, // 2 allocate(size, tag)（调用形状实锚）
    0x6f78a670, // 3 回收族（E-0067 猜测名「释放」，未终裁）
    0x6f78a470, // 4 归还族
    0x6facca50, // 5 未定义过程（字节级定界可循 E-0054 配方）
];

/// 主表 15 槽冻结转录（槽 2/3 语义 = 分块 Seek / 双块滑动窗口读写核，
/// E-0067 §3；槽 4-14 小件族逐件语义名未证——E-0067 未决⑤）。
pub const CHUNKED_MAIN_VTABLE: [u32; 15] = [
    0x6f78ba90, // 0 析构/释放族（与回收器槽共享，基类槽）
    0x6f78b770, // 1
    0x6f78b7a0, // 2 分块 Seek
    0x6f78b8c0, // 3 双块滑动窗口读写核（3089B）
    0x6f78b010, // 4 小件族（48-628B）
    0x6f032c20, // 5
    0x6f0344b0, // 6
    0x6f78bd60, // 7
    0x6f78b3e0, // 8
    0x6f78b730, // 9
    0x6f78b3d0, // 10
    0x6f78b250, // 11
    0x6f78be60, // 12
    0x6f78b570, // 13
    0x6f78b6a0, // 14
];

/// `TInstanceRecycler<NetGameStore::ChunkHeader>` 自身虚表 5 槽冻结转录
/// （E-0092 §4：会话 +0xE8 域挂的块头回收器，vtable+0x10=释放槽——与
/// FUN_6f78a5c0 的 vcall 对齐）。
pub const CHUNKHEADER_RECYCLER_VTABLE: [u32; 5] = [
    0x6f2f1cd0, // 0
    0x6f2f1da0, // 1
    0x6f78a3c0, // 2 allocate（与回收器族同址）
    0x6f78a670, // 3（同址）
    0x6f78a470, // 4（同址）
];

// ---------------------------------------------------------------------------
// CDataStoreChunked 字段模型（E-0067 §3 构造+slot 体交叉定案）
// ---------------------------------------------------------------------------

/// +0x10 总长上限。
pub const FIELD_TOTAL_LEN_CAP: u32 = 0x10;
/// +0x38 chunk 容量（构造 param_1；双分配 1×/2× 容量双缓冲）。
pub const FIELD_CHUNK_CAPACITY: u32 = 0x38;
/// +0x40 块缓冲。
pub const FIELD_CHUNK_BUFFER: u32 = 0x40;
/// +0x44 位置。
pub const FIELD_POSITION: u32 = 0x44;
/// +0x48 当前块序。
pub const FIELD_CHUNK_SEQ: u32 = 0x48;
/// +0x4c 当前块。
pub const FIELD_CURRENT_CHUNK: u32 = 0x4c;
/// +0x50/+0x54 侵入式链表头 {self,~self}（块链）。
pub const FIELD_CHAIN_HEADS: [u32; 2] = [0x50, 0x54];

// ---------------------------------------------------------------------------
// 读写会话对字段布局（E-0076 §2）
// ---------------------------------------------------------------------------

/// 会话头尺寸（memset 0x38；z_stream 尺寸同值，E-0081）。
pub const SESSION_HEADER_SIZE: usize = 0x38;
/// 会话①（deflate）懒旗 this+0x70。
pub const SESSION1_LAZY_FLAG_OFF: u32 = 0x70;
/// 会话①头 this+0x78；填充布局 {+0x78=c, +0x7c=d, +0x84=a, +0x80=0,
/// +0x88=b, +0x8c=0}。
pub const SESSION1_HEADER_OFF: u32 = 0x78;
/// 会话①回调对 {FUN_6f2f3590 @+0x98, LAB_6f2f35b0 @+0x9c}（语义未证，
/// E-0076 未决④）。
pub const SESSION1_CALLBACKS: [u32; 2] = [0x98, 0x9c];
/// 会话②（inflate）懒旗 this+0x74、头 this+0xb0（同形分离，E-0076 §2）。
pub const SESSION2_LAZY_FLAG_OFF: u32 = 0x74;
pub const SESSION2_HEADER_OFF: u32 = 0xb0;
/// 会话②回调对 {+0xd0, +0xd4}（E-0076 raw 槽 12 体立即数
/// `mov [edi+0xd0],0x6f2f3590` / `mov [edi+0xd4],0x6f2f35b0`——活档字节互证见
/// tests/save_e0112.rs；相对会话头 +0x20/+0x24，与 zlib z_stream zalloc/zfree
/// 槽对合，E-0092：FUN_6f2f3590=Ordinal_401 分配回调单侧在案）。
pub const SESSION2_CALLBACKS: [u32; 2] = [0xd0, 0xd4];
