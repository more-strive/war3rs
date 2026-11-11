//! 存档线静态面 + 校验层（Game.dll 冻结档转录，E-0067/E-0076/E-0080/E-0081/
//! E-0082，勘误与收口对齐 E-0092）。
//!
//! 类链与虚表（E-0067 构造链 + E-0092 §4 RTTI 正名）：`CDataRecycler →
//! CDataStoreChunked → NetGameStore → CSaveGame`——CSaveGame 主虚表
//! （[`CSAVEGAME_VTABLE_VA`]，RTTI=`.?AVCSaveGame@@`）槽 0-3（及 7-10）与
//! 分块主表逐址相同实证零覆写衔接；存储层主虚表 `0x6f986410` RTTI 正名
//! **NetGameStore**（E-0067 所记「CDataStoreChunked 主表」0x6fa5d148 为基类表，
//! 事实面不变），前邻 5 槽小表 `0x6f9863f8` =
//! `TInstanceRecycler<NetGameStore::ChunkHeader>` 自身虚表——**8B 块头类型=
//! ChunkHeader 的 RTTI 直证**；NetGameStore 构造即拉起 TCP 传输栈
//! （FUN_6f878cb0 → FUN_6f161340，W32\OsTcp.cpp），存档与网络共用同一存储层。
//!
//! 写链（E-0082 §3 唯一性 + E-0092 落盘面收口）：CSaveGame 虚表**槽 13**
//! （thunk `FUN_6f2f2050`，字节级 `e9 rel32` → `FUN_6f2f2a80`，与 NetGameStore
//! 表槽 13 两表共享、零直接代码调用方）→ 块写入器（8B 块头 + 载荷）→
//! `FUN_6f878ec0`（纯 thunk）→ `FUN_6f879dd0`（锁 + `DAT_6fbf169c` AsyncFile
//! 上下文链走查 node+0xc==this、通知已绑才走）→ `FUN_6f878cc0` =
//! **ASYNCFILEOP 入队原语**（E-0092 事实①：≥0x30 节点 {+0x8=seq 桶键,
//! +0x10/+0x14=64 位文件偏移, +0x18=操作类型, +0x20=长度, +0x2C=buf}，按
//! (seq&7) 插 8 桶表）→ OsTcp 传输投递（FUN_6f164310/FUN_6f1642e0）→
//! **AsyncFile 工作者线程**（FUN_6f166c80：SetFilePointer(64 位偏移)+
//! WriteFile；IOCP/socket 变体在案）→ 完成回调入 +0xC0 完成链表。
//!
//! 会话层 = **静态链接 zlib 1.1.4**（E-0081 四线实锚：deflateInit2_/
//! inflateInit2_ 全签名 + 版本串 "1.1.4" + 错误码族 + z_stream 尺寸 0x38）；
//! 流态三迁 0x2a→0x71→0x29a 与 "stream error"/"buffer error" 串归位 zlib
//! 内部机制（E-0080）。存档 = deflate 压缩流 + 8B 块头 + 按文件偏移写出
//! （+0x210/+0x214 = **64 位文件偏移（字节）**——E-0080「位寻址流」口径经
//! E-0092 §3 工作者侧 SetFilePointer 实锚勘误；进位算术不变）。
//!
//! **未证处不实现**（存档线在案未决，E-0092 未决族）：
//! - 校验源 `FUN_6f2f1fc0` 的被哈希域（双 crc32 查询在案，EDX 来源未开——
//!   E-0092 未决②）——块头校验只实现折叠公式 `(crc>>16)^crc`；
//! - AsyncFile ctx 键域双读法张力（E-0092 未决①）、工作者节点字段错位一跳
//!   （未决③）、OsNet 未开面（未决④⑤⑥）；
//! - zlib codec 本体（E-0081：可按 zlib 1.1.4 公开源码转写对拍，后续刀）；
//! - CSaveGame 槽 4/5、17-19、21-24、26-29 逐件语义名、槽 16/20/25 非代码
//!   条目语义、回调对语义（E-0076 未决）。

// ---------------------------------------------------------------------------
// 冻结档地址锚（E-0067/E-0076/E-0080/E-0081/E-0082）
// ---------------------------------------------------------------------------

/// CSaveGame 主虚表基址（构造头 `mov [edi],imm` 直读定案，E-0076 §0；
/// RTTI=`.?AVCSaveGame@@`，E-0092 §4）。
pub const CSAVEGAME_VTABLE_VA: u32 = 0x6f96_5c60;
/// CDataStoreChunked 回收器子件表（`TExtraInstanceRecycler<Chunk>`，E-0067 §2）。
pub const CHUNKED_RECYCLER_VTABLE_VA: u32 = 0x6fa5_d130;
/// CDataStoreChunked 主表基址（与回收器表相邻叠放，E-0067 §2）。
pub const CHUNKED_MAIN_VTABLE_VA: u32 = 0x6fa5_d148;
/// NetGameStore 主虚表基址（RTTI 正名 `.?AVNetGameStore@@`，E-0092 §4；
/// 槽 13 与 CSaveGame 表共享写 thunk）。
pub const NETGAMESTORE_VTABLE_VA: u32 = 0x6f98_6410;
/// `TInstanceRecycler<NetGameStore::ChunkHeader>` 自身虚表基址（5 槽，
/// E-0092 §4——8B 块头类型=ChunkHeader 的 RTTI 直证）。
pub const CHUNKHEADER_RECYCLER_VTABLE_VA: u32 = 0x6f98_63f8;
/// 主表 15 槽后的串界哨兵 u32（"CDAt"，E-0067 §2）。
pub const CHUNKED_MAIN_TERMINATOR: u32 = 0x7461_4443;
/// zlib crc 表（E-0082 §1：FUN_6f887830 = zlib crc32，表在 0x6fa69xxx 静态区）。
pub const ZLIB_CRC_TABLE_VA: u32 = 0x6fa6_9168;
/// "1.1.4" 版本串指针槽（E-0081：版本门 `*p5 != *PTR_s_1_1_4`，目标串 0x6f986768）。
pub const ZLIB_VERSION_PTR_VA: u32 = 0x6fb7_8278;
/// zlib 1.1.4 `z_errmsg[10]` 指针表基址（0x6fb7827c；活档直读 10 槽全命中）。
pub const ZLIB_ERRMSG_TABLE_VA: u32 = 0x6fb7_827c;
/// inflate 状态重置初值表（0xc 间隔 4×u16，E-0081：FUN_6f886530 读四初值）。
pub const INFLATE_INIT_TABLE_VA: u32 = 0x6fa6_9040;
/// 文件上下文链全局（E-0082 §2：AsyncFile 对象链 node+0xc 键走查，
/// E-0092 事实②定案）。
pub const SAVE_CONTEXT_CHAIN_VA: u32 = 0x6fbf_169c;

// ---------------------------------------------------------------------------
// 函数地址（写链五址 + 会话层五件 + 校验源；E-0080/E-0082）
// ---------------------------------------------------------------------------

/// CSaveGame 虚表槽 13 thunk——整条存档写链唯一入口（E-0082 §3）。
pub const FN_WRITE_THUNK: u32 = 0x6f2f_2050;
/// 块写入器（8B 块头 + 载荷按位写；E-0080 §2）。
pub const FN_BLOCK_WRITER: u32 = 0x6f2f_2a80;
/// 位写转发层（E-0081/E-0092：纯 thunk 五参直传 FUN_6f879dd0）。
pub const FN_BIT_WRITE_RELAY: u32 = 0x6f87_8ec0;
/// 写分发层（锁 + 上下文链走查 + 通知门；E-0082 §2/E-0092 事实①）。
pub const FN_BIT_WRITE_SCHED: u32 = 0x6f87_9dd0;
/// **ASYNCFILEOP 入队原语**（E-0092 事实①收口 E-0082 未决①；E-0080 的
/// 「位写基元」定性系误判）：回收器取 ≥0x30 节点填 {+0x8=seq 桶键,
/// +0x10/+0x14=64 位文件偏移, +0x18=操作类型(0=写会话路), +0x1C=EDX 直通,
/// +0x20=长度, +0x24=0, +0x28=旗标, +0x2C=buf}，会话 +0x54 u16 序号计数器
/// 自增（回绕置 +0x58 旗标），按 (seq&7) 插 8 桶表。
pub const FN_ASYNCFILEOP_ENQUEUE: u32 = 0x6f87_8cc0;
/// 块头校验源（双 FUN_6f887830 查询；被哈希域 EDX 未开——E-0092 未决②）。
pub const FN_CHECKSUM_SOURCE: u32 = 0x6f2f_1fc0;
/// zlib crc32 本体（E-0082 §1 终裁）。
pub const FN_CRC32: u32 = 0x6f88_7830;
/// 压缩流步进状态机（流态 0x2a→0x71→0x29a；E-0080 §1）。
pub const FN_STREAM_STEP: u32 = 0x6f88_67e0;
/// 会话①开启薄壳（deflateInit2_ 六参注入点；E-0080 §1）。
pub const FN_SESSION_SHELL_DEFLATE: u32 = 0x6f88_6ec0;
/// 会话②开启薄壳（inflateInit2_；E-0080 §1）。
pub const FN_SESSION_SHELL_INFLATE: u32 = 0x6f88_7640;
/// deflateInit2_ 全签名体（E-0081 §1）。
pub const FN_DEFLATE_INIT2: u32 = 0x6f88_6cb0;
/// inflateInit2_ 体（E-0081 §1）。
pub const FN_INFLATE_INIT2: u32 = 0x6f88_7530;
/// 会话复位收尾对（态回 0x2a/0x71、计数清零；E-0080 §1）。
pub const FN_SESSION_RESET: u32 = 0x6f88_6fb0;
/// 会话缓冲回收取件（raw `FUN_6f2f2a80`：不足 8B 时经 this+0xe8 回收器
/// 虚表槽 3 再分配——调用形状为分配；E-0067 对该槽的「释放族」名是猜测表）。
pub const FN_SESSION_BUFFER_FETCH: u32 = 0x6f78_a4a0;
/// 块写入失败路径收尾对（门复检后调用；raw 伪码，语义未证）。
pub const FN_WRITE_FAIL_A: u32 = 0x6f2f_2c10;
pub const FN_WRITE_FAIL_B: u32 = 0x6f2f_2d80;
/// 块写入器尾件（源缓冲释放；raw 伪码恒调）。
pub const FN_WRITE_TAIL: u32 = 0x6f78_bd50;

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
    /// 块类型（源 +0xC 槽 `src[6]`；压缩泵写入侧取值，静态未枚举——E-0092 §5；
    /// 同线 RTTI 直证该 8B 结构类型名 = `NetGameStore::ChunkHeader`）。
    pub kind: u16,
    /// 块序号（域定案 E-0092 §5：会话 +0x54 u16 单调计数，回绕置 +0x58 旗标）。
    pub seq: u16,
    /// 校验对：两次独立校验源调用的折叠值（可不等；源体未开——E-0081）。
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
/// this+0x100：会话激活门（raw `FUN_6f2f2a80` 体首检，非 0 才走写路径；
/// E-0092：失败路径 FUN_6f2f2c10 拆 AsyncFile ctx 后清此位）。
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
    /// 逐块头（校验对原样回显——被哈希域未证 E-0092 未决②，读侧不校验）。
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
