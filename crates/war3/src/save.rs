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

// ---------------------------------------------------------------------------
// 写侧落盘链契约常量（E-0092 事实①②③④ 摘要定案面：ASYNCFILEOP 节点九字段/
// 8 桶序号表插查双基/AsyncFile ctx 对象族/OsTcp 传输链/工作者节点三字段/
// WriteFile IAT 槽——静态契约；运行期落盘行为不含、不越证据）
// ---------------------------------------------------------------------------

/// 源缓冲 +0xC 槽（E-0092 §5：块头 u16 类型 = 源 +0xC 低半字，取值在压缩泵
/// 写入侧——zlib 域归公开源码域 E-0081，静态未枚举；E-0080 raw 同槽 u32 =
/// 载荷写长，故类型 = 载荷长度低 16 位口径，见 E-0119 事实②）。
pub const CHUNK_SOURCE_LEN_OFF: u32 = 0xC;
/// ASYNCFILEOP +0x28 旗标实参域（E-0080 raw 块写入器两调用 × E-0092 事实①
/// 字段映射 param_6→+0x28）：0 = 8B 块头写、1 = 载荷写。
pub const WRITE_FLAG_HEADER: u32 = 0;
pub const WRITE_FLAG_PAYLOAD: u32 = 1;

// ---------------------------------------------------------------------------
// ASYNCFILEOP 节点与 8 桶序号表（E-0092 事实① raw FUN_6f878cc0 写入序）
// ---------------------------------------------------------------------------

/// ASYNCFILEOP 节点最小尺寸（回收器下限；不足时经 +0x24 回收器虚表槽 3
/// ——FUN_6f78a330(8,8) 家族——再分配到 0x30）。
pub const ASYNCFILEOP_MIN_SIZE: u32 = 0x30;
/// +0x00/+0x04：桶表侵入式链接对（分配时清零）。
pub const ASYNCFILEOP_OFF_LINK: [u32; 2] = [0x00, 0x04];
/// +0x08：序号（桶键；分配后由会话计数器回填，回收残留值即撞号查桶下标域）。
pub const ASYNCFILEOP_OFF_SEQ: u32 = 0x08;
/// +0x10/+0x14：64 位文件偏移（直入工作者 SetFilePointer 低/高双字）。
pub const ASYNCFILEOP_OFF_OFFSET: [u32; 2] = [0x10, 0x14];
/// +0x18：操作类型（写分发层首参）。
pub const ASYNCFILEOP_OFF_OP_KIND: u32 = 0x18;
/// 操作类型 0 = 写会话路（FUN_6f879dd0 五参转发）。
pub const ASYNCFILEOP_OP_KIND_WRITE_SESSION: u32 = 0;
/// 操作类型 1 = 通知绑定 post 路（FUN_6f879b00）。
pub const ASYNCFILEOP_OP_KIND_NOTIFY_POST: u32 = 1;
/// +0x1C：EDX 直通（写分发层 param_4 原样入节点——语义未证）。
pub const ASYNCFILEOP_OFF_EDX_PASSTHROUGH: u32 = 0x1c;
/// +0x20：长度。
pub const ASYNCFILEOP_OFF_LEN: u32 = 0x20;
/// +0x24：恒 0（raw 写入序在案）。
pub const ASYNCFILEOP_OFF_ZERO: u32 = 0x24;
/// +0x28：旗标（块写入器实参——0 块头/1 载荷，见 [`WRITE_FLAG_HEADER`]）。
pub const ASYNCFILEOP_OFF_FLAGS: u32 = 0x28;
/// +0x2C：buf。
pub const ASYNCFILEOP_OFF_BUF: u32 = 0x2c;
/// 序号 8 桶表桶数（(seq & 7) 分桶）。
pub const SEQ_BUCKET_COUNT: u32 = 8;
/// 每桶三字槽（0xC）步进。
pub const SEQ_BUCKET_STRIDE: u32 = 0xC;
/// 插入桶基：+0x5C + (seq & 7)×0xC（raw 表达式在案）。
pub const SEQ_BUCKET_INSERT_BASE_OFF: u32 = 0x5C;
/// 撞号查桶基：+0x64 +（回收节点残留序号 & 7)×0xC（raw 表达式在案）。
pub const SEQ_BUCKET_LOOKUP_BASE_OFF: u32 = 0x64;

// ---------------------------------------------------------------------------
// AsyncFile ctx 对象族 + 落盘链契约常量（E-0092 事实②③④ 摘要定案面）
// ---------------------------------------------------------------------------

/// AsyncFile ctx 链节点字段（链头 = [`SAVE_CONTEXT_CHAIN_VA`]）：
/// +0x8 next。
pub const CTX_NODE_OFF_NEXT: u32 = 0x8;
/// +0xC 键（分配/匹配两读法张力 = E-0092 未决①，沿留）。
pub const CTX_NODE_OFF_KEY: u32 = 0xc;
/// +0x10 通知（FUN_6f1645d0 绑 / FUN_6f1645f0 清，Interlocked 增减 +0x14）。
pub const CTX_NODE_OFF_NOTIFY: u32 = 0x10;
/// +0x14 引用计数/等待事件（拆除路径 WaitForSingleObject(-1) 等排空对象）。
pub const CTX_NODE_OFF_WAIT: u32 = 0x14;
/// +0x18/+0x1C 唤醒旗标对。
pub const CTX_NODE_OFF_WAKE: [u32; 2] = [0x18, 0x1c];
/// +0xC0 完成链表哨兵（自指链表；FUN_6f8790d0 完成节点插此）。
pub const CTX_COMPLETE_LIST_OFF: u32 = 0xc0;
/// AsyncFile ctx 对象尺寸（Ordinal_401 分配实参）。
pub const ASYNCFILE_CTX_SIZE: u32 = 200;
/// AsyncFile ctx 分配点源文件名（Ordinal_401 第二参）。
pub const ASYNCFILE_CTX_ALLOC_TAG: &str = "AsyncFile.cpp";
/// AsyncFile ctx 分配点行号（Ordinal_401 第三参）。
pub const ASYNCFILE_CTX_ALLOC_LINE: u32 = 0x116;
/// 会话 this+0x104 旗标（失败收尾 FUN_6f2f2d80 首检域；E-0092 事实③）。
pub const SESSION_CLOSE_FLAG_OFF: u32 = 0x104;

/// ctx 构造侧（构造 200B 对象 → 构造体 → 注册 → 传输接线 → 链查 → vcall）。
pub const FN_ASYNCFILE_CTX_CTOR: u32 = 0x6f87_91d0;
/// ctx 构造体（装 `AsyncFile::vftable` + 内嵌 `TInstanceRecycler<ASYNCFILEOP>`
/// + 0xC×8 回调队列 + +0xC0 哨兵链表）。
pub const FN_ASYNCFILE_CTX_INIT: u32 = 0x6f87_8760;
/// ctx 注册（管理器 +0x18 u16 序号分配〔回绕 +0x1C 旗标→全链撞号走查〕→
/// node+0xC=序号 → 插管理器 +0xC0 链）。
pub const FN_ASYNCFILE_CTX_REGISTER: u32 = 0x6f87_9720;
/// ctx 拆除（链查 → 栈锚 → WaitForSingleObject(0xffffffff) 等工作者排空 →
/// 复查 → vcall slot0(1)=析构）。
pub const FN_ASYNCFILE_CTX_TEARDOWN: u32 = 0x6f87_8ef0;
/// ctx 关闭（+0x14 域，拆除同构前半）。
pub const FN_ASYNCFILE_CTX_CLOSE: u32 = 0x6f87_9d10;
/// 六路控制分发器（case0 绑通知/case2 清通知/case3 唤醒/case4-5 post+释放）。
pub const FN_ASYNCFILE_CTL_DISPATCH: u32 = 0x6f87_94a0;
/// 完成投递（按序号查桶 → node+0x24=结果 → 插 ctx +0xC0 完成链表）。
pub const FN_ASYNCFILE_COMPLETE_POST: u32 = 0x6f87_90d0;
/// 通知绑定路径 post（op 类型 1：链查 → +0x10≠0 → 入队 → 传输提交）。
pub const FN_ASYNCFILE_NOTIFY_POST: u32 = 0x6f87_9b00;
/// 引用计数自增 thunk（→FUN_6f152c10 = LOCK 原子自增）。
pub const FN_ASYNCFILE_REFCOUNT_INC: u32 = 0x6f87_9700;
/// 引用计数自减（FUN_6f152ac0；减到 0 且 ctx+0x20 置位 → FUN_6f1587b0=
/// SetEvent 唤醒工作者）。
pub const FN_ASYNCFILE_REFCOUNT_DEC: u32 = 0x6f87_92e0;
/// 按序号摘链回收（FUN_6f78a5c0(node,0x30,`__AUASYNCFILEOP__`,-2)——
/// 节点类型名直证）。
pub const FN_ASYNCFILE_RECYCLE_SEQ: u32 = 0x6f87_8e00;
/// 传输投递守卫（ECX 空 → Ordinal_465(0x57)=E-0092 未决⑥）。
pub const FN_TRANSPORT_SUBMIT: u32 = 0x6f16_4310;
/// 传输投递体（EnterCS(+0x44) → 句柄[0x6C]==-1 门 → 0x34 节点入 +0x74 队列
/// → vcall vtable+0x28）。
pub const FN_TRANSPORT_SUBMIT_INNER: u32 = 0x6f16_81a0;
/// OsTcp 提交节点分配体（`Ordinal_401(0x34,"W32\OsTcp.cpp",0x146c)`）。
pub const FN_TRANSPORT_NODE_34: u32 = 0x6f16_2c40;
/// 传输提交守卫（失败回收对的提交侧）。
pub const FN_TRANSPORT_KICK: u32 = 0x6f16_42e0;
/// 传输提交体（`Ordinal_401(0x2c,"W32\OsTcp.cpp",0x1499)` 0x2C 节点 → 入
/// +0x80 队列 → vtable+0x14 kick → vtable+0x2c 分发）。
pub const FN_TRANSPORT_KICK_INNER: u32 = 0x6f16_4d90;
/// **AsyncFile 工作者线程主循环**：WaitForSingleObject(+0x8C) → 写队列(+0x78)
/// SetFilePointer(64 位偏移)+WriteFile → vcall vtable+0x1c → 读队列(+0x84)
/// ReadFile 同构 → vtable+0x20 → 句柄==-1 退出。
pub const FN_ASYNCFILE_WORKER_LOOP: u32 = 0x6f16_6c80;
/// IOCP 变体（OVERLAPPED=node+8；错误≠ERROR_IO_PENDING → 完成端口投递）。
pub const FN_WORKER_IOCP_VARIANT: u32 = 0x6f16_6300;
/// socket 变体（send 指针非空走 send+WSAGetLastError，否则 WriteFile）。
pub const FN_WORKER_SOCKET_VARIANT: u32 = 0x6f16_6370;
/// 文件接入（CreateFileA → `OsNet::FILECONNECT::vftable` 0x24B 对象 →
/// FUN_6f160860〔体未开，E-0092 未决④〕）。
pub const FN_FILE_CONNECT: u32 = 0x6f16_07a0;

/// OsTcp 提交节点尺寸（提交路）。
pub const OSTCP_NODE_SIZE_SUBMIT: u32 = 0x34;
/// OsTcp 提交队列偏移。
pub const OSTCP_QUEUE_SUBMIT_OFF: u32 = 0x74;
/// OsTcp kick 节点尺寸（提交收尾路）。
pub const OSTCP_NODE_SIZE_KICK: u32 = 0x2c;
/// OsTcp kick 队列偏移。
pub const OSTCP_QUEUE_KICK_OFF: u32 = 0x80;

/// 工作者队列节点（与 ASYNCFILEOP 字段错位一跳——转换发生在 OsTcp 队列 →
/// 工作者队列之间，E-0092 未决③）：+0x10/+0x14 64 位文件偏移。
pub const WORKER_NODE_OFF_OFFSET: [u32; 2] = [0x10, 0x14];
/// 工作者节点 +0x28 长度。
pub const WORKER_NODE_OFF_LEN: u32 = 0x28;
/// 工作者节点 +0x30 buf。
pub const WORKER_NODE_OFF_BUF: u32 = 0x30;
/// 写完成回调 vtable 偏移。
pub const WORKER_WRITE_DONE_VT_OFF: u32 = 0x1c;
/// 读完成回调 vtable 偏移。
pub const WORKER_READ_DONE_VT_OFF: u32 = 0x20;
/// IOCP 变体错误门（错误≠此值 → PostQueuedCompletionStatus）。
pub const ERROR_IO_PENDING: u32 = 0x3e5;

/// WriteFile IAT 槽 VA（E-0092 事实③：xrefs 恰 11 址、7 容器全解）。
pub const WRITEFILE_IAT_VA: u32 = 0x6f94_e174;
/// WriteFile IAT 槽内 4B 冻结转写（文件序字节；LE u32 = 0x00b56f00）。
pub const WRITEFILE_IAT_SLOT_BYTES: [u8; 4] = [0x00, 0x6f, 0xb5, 0x00];
/// Game.dll 加载基址（E-0092 事实⑥：IAT 槽值 0x00b56f00 为本映像 RVA，
/// +0x6F000000 → 0x6fb56f00 落 Game.dll 自身 `.rdata` 导入名表（hint+名
/// "WriteFile"）——基址证实口径）。
pub const GAME_IMAGE_BASE: u32 = 0x6f00_0000;

// ---------------------------------------------------------------------------
// 写侧编排模型层（E-0092 事实①-⑥ 编排面；并行窗G——会话序号推进/回绕 ×
// 工作者完成回调契约 × 写分发门序 × 失败路径动作 × 块头·载荷中继实参 ×
// 控制分发器六路分支。消费上方契约常量段〔SW 让面保留段收编〕+ 在库
// raw；运行期时序不含，未决①-⑥沿留不实现）
// ---------------------------------------------------------------------------

/// 锁 A（管理器链锁）进/出对（`DAT_6fbf169c` 链操作包裹；E-0092 事实②③）。
pub const FN_LOCK_A_ENTER: u32 = 0x6f15_7840;
pub const FN_LOCK_A_LEAVE: u32 = 0x6f15_8460;
/// ctx 内嵌临界区进/出对（桶表操作包裹，E-0055 同族；事实①③）。
pub const FN_CTX_ENTER_CS: u32 = 0x6f15_77e0;
pub const FN_CTX_LEAVE_CS: u32 = 0x6f15_8440;
/// SetEvent 原语（唤醒旗标置位侧统一出口）。
pub const FN_SET_EVENT: u32 = 0x6f15_87b0;
/// WaitForSingleObject 原语（拆除/关闭传 0xffffffff 等工作者排空；事实②）。
pub const FN_WAIT_SINGLE_OBJECT: u32 = 0x6f15_8940;
/// LOCK 原子自增/自减原语对（`FUN_6f152c10`/`FUN_6f152ac0`；事实③）。
pub const FN_LOCK_ATOMIC_INC: u32 = 0x6f15_2c10;
pub const FN_LOCK_ATOMIC_DEC: u32 = 0x6f15_2ac0;
/// 通知绑定原语对（case0 绑 `FUN_6f1645d0` → ctx+0x10 / case2 清
/// `FUN_6f1645f0`；事实②）。
pub const FN_NOTIFY_BIND: u32 = 0x6f16_45d0;
pub const FN_NOTIFY_CLEAR: u32 = 0x6f16_45f0;
/// 回收器释放原语（`CDataRecycler.cpp:0x60`；耗尽走 vtable+0x10）。
pub const FN_RECYCLER_FREE: u32 = 0x6f78_a5c0;
/// `TInstanceRecycler` 子件构造原语（实参对见 [`ASYNCFILE_RECYCLER_INIT_ARGS`]）。
pub const FN_RECYCLER_SUBCTOR: u32 = 0x6f78_a330;
/// ctx 回调队列/桶表初始化原语（`FUN_6f771ab4(+0x5C, 0xC, 8, cbA, cbB)`）。
pub const FN_CALLBACK_QUEUE_INIT: u32 = 0x6f77_1ab4;
/// 内嵌 `TInstanceRecycler<ASYNCFILEOP>` 初始化实参对（`FUN_6f78a330(8,8)`）。
pub const ASYNCFILE_RECYCLER_INIT_ARGS: [u32; 2] = [8, 8];
/// ctx 构造体回调队列初始化回调对（事实②「0xC×8 回调队列」——与事实① 8 桶
/// 表为同一 0x60 字节区的两读法，按登记并存）。
pub const ASYNCFILE_CALLBACK_A_VA: u32 = 0x6f2f_18c0;
pub const ASYNCFILE_CALLBACK_B_VA: u32 = 0x6f2f_1b20;
/// 完成链表哨兵三元组（事实②：+0xBC=0、+0xC0=自指、+0xC4=~自指；
/// +0xC0 即 [`CTX_COMPLETE_LIST_OFF`]）。
pub const CTX_COMPLETED_SENTINEL_ZERO_OFF: u32 = 0xBC;
pub const CTX_COMPLETED_SENTINEL_SELF_OFF: u32 = 0xC0;
pub const CTX_COMPLETED_SENTINEL_NOT_SELF_OFF: u32 = 0xC4;
/// ctx 内嵌临界区偏移（活档指令 `lea ecx,[edi+0x3C]` 直锚；本窗零桥
/// 活档直读登记，仅作字段面注记）。
pub const ASYNCFILE_CTX_OFF_CRITICAL_SECTION: u32 = 0x3C;
/// ASYNCFILEOP 回收标签串 VA（`FUN_6f78a5c0` 第 3 参；Ghidra 符号
/// `s___AUASYNCFILEOP___6fb8a8bc`——活档实串为 RTTI 形名
/// `.?AUASYNCFILEOP@@`，节点类型=ASYNCFILEOP 三线互证的第三线）。
pub const ASYNCFILEOP_TAG_VA: u32 = 0x6fb8_a8bc;
/// 块写失败路径前检（事实⑤：`FUN_6f2f2f10` 先于会话门检查）。
pub const FN_WRITE_FAIL_PRE: u32 = 0x6f2f_2f10;
/// 块写失败路径调用的 ctx 拆除 thunk（字节级 `e9 rel32` →
/// [`FN_ASYNCFILE_CTX_TEARDOWN`]；本窗零桥活档直读登记）。
pub const FN_WRITE_FAIL_CTX_THUNK: u32 = 0x6f87_8c60;

// —— 工作者宿主对象字段（事实③；与工作者节点字段
// [`WORKER_NODE_OFF_OFFSET`] 分离）——

/// 工作者宿主：内嵌临界区 +0x44。
pub const WORKER_HOST_OFF_CRITICAL_SECTION: u32 = 0x44;
/// 工作者宿主：文件句柄 +0x6C（==-1 退出哨兵）。
pub const WORKER_HOST_OFF_FILE_HANDLE: u32 = 0x6C;
/// 工作者宿主：等待事件 +0x8C（主循环 WaitForSingleObject 对象）。
pub const WORKER_HOST_OFF_EVENT: u32 = 0x8C;
/// 工作者宿主：写队列 +0x78。
pub const WORKER_HOST_OFF_WRITE_QUEUE: u32 = 0x78;
/// 工作者宿主：读队列 +0x84。
pub const WORKER_HOST_OFF_READ_QUEUE: u32 = 0x84;
/// 工作者节点 buf 指针偏移（读路）。
pub const WORKER_READ_NODE_OFF_BUF: u32 = 0x28;
/// 工作者节点长度偏移（读路）。
pub const WORKER_READ_NODE_OFF_LEN: u32 = 0x24;
/// vcall 步进槽（vtable+0x18，每节点处理毕调用）。
pub const WORKER_VT_OFF_STEP: u32 = 0x18;
/// 句柄哨兵 -1（主循环退出门）。
pub const WORKER_EXIT_HANDLE: u32 = 0xFFFF_FFFF;
/// 无限等待实参（0xffffffff）。
pub const WAIT_INFINITE: u32 = 0xFFFF_FFFF;
/// `SetFilePointer` 起点（FILE_BEGIN=0，第四参）。
pub const SETFILEPOINTER_BEGIN: u32 = 0;

/// 会话序号计数器模型（ctx +0x54 计数器 × +0x58 回绕旗标；事实①）。
///
/// 推进语义：计数先自增后取值；u16 域回绕到 0 时置 +0x58 旗标——旗标一旦
/// 置位即闩锁（伪码 `(+0x58)==0 → 跳过走查` 原式），后续每次入队都先对
/// 撞号桶走查。**宽度张力注记（仲裁注记在档口径）**：契约登记 u16 域
/// （块头序号域，事实④/§5），活档/伪码实为 dword 宽度自增（`inc dword
/// [ctx+0x54]`）——单调/回绕旗标/8 桶语义不受宽度口径影响，沿留不裁决。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionSeqCounter {
    counter: u16,
    wrap_flag: bool,
}

impl SessionSeqCounter {
    pub const fn new() -> Self {
        Self {
            counter: 0,
            wrap_flag: false,
        }
    }

    /// 当前计数值（ctx +0x54）。
    pub const fn counter(&self) -> u16 {
        self.counter
    }

    /// 回绕闩锁旗标（ctx +0x58；构造体清零，与事实②构造链交叉）。
    pub const fn wrap_flag(&self) -> bool {
        self.wrap_flag
    }

    /// 本入队是否需撞号桶走查（旗标闩锁即需）。
    pub const fn requires_wrap_scan(&self) -> bool {
        self.wrap_flag
    }

    /// 推进一拍（先自增后取值），返回新序号——分配给节点 +0x8 桶键并随
    /// 写分发层返回（块头 u16 序号域即此计数）。
    pub fn next(&mut self) -> u16 {
        self.counter = self.counter.wrapping_add(1);
        if self.counter == 0 {
            self.wrap_flag = true;
        }
        self.counter
    }
}

impl Default for SessionSeqCounter {
    fn default() -> Self {
        Self::new()
    }
}

/// 序号 → 桶下标（`(seq & 7)`，事实①）。
pub fn seq_bucket_index(seq: u16) -> u32 {
    (seq as u32) & (SEQ_BUCKET_COUNT - 1)
}

/// 序号 → 插入桶偏移（插基 `+0x5C + (seq&7)×0xC` 表达式）。
pub fn seq_bucket_insert_off(seq: u16) -> u32 {
    SEQ_BUCKET_INSERT_BASE_OFF + seq_bucket_index(seq) * SEQ_BUCKET_STRIDE
}

/// 键 → 撞号查桶偏移（查基 `+0x64 + (键&7)×0xC` 表达式；键=节点 +0x8
/// 回收残留序号的读法在 raw 伪码在案——两基相差 8，均按登记面保留）。
pub fn seq_bucket_lookup_off(key: u32) -> u32 {
    SEQ_BUCKET_LOOKUP_BASE_OFF + (key & (SEQ_BUCKET_COUNT - 1)) * SEQ_BUCKET_STRIDE
}

/// 工作者队列种类（事实③：写队列 +0x78 / 读队列 +0x84，主循环先写后读）。
///
/// **未决③字段错位一跳**：工作者节点取 buf/len 的偏移（写 {len@+0x28,
/// buf@+0x30}、读 {len@+0x24, buf@+0x28}）与会话侧 ASYNCFILEOP
/// {len@+0x20, buf@+0x2C} 不同——转换发生在 OsTcp 队列→工作者队列之间，
/// 两组偏移均按登记面保留，本模型不做对齐消解。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerQueue {
    /// 写队列（+0x78）：SetFilePointer + WriteFile，完成回调 vtable+0x1C。
    Write,
    /// 读队列（+0x84）：SetFilePointer + ReadFile，完成回调 vtable+0x20。
    Read,
}

impl WorkerQueue {
    /// 工作者宿主对象上的队列偏移。
    pub const fn host_off(self) -> u32 {
        match self {
            Self::Write => WORKER_HOST_OFF_WRITE_QUEUE,
            Self::Read => WORKER_HOST_OFF_READ_QUEUE,
        }
    }

    /// 工作节点 buf 指针偏移（WriteFile/ReadFile 第二参源）。
    pub const fn node_buf_off(self) -> u32 {
        match self {
            Self::Write => WORKER_NODE_OFF_BUF, // +0x30
            Self::Read => WORKER_READ_NODE_OFF_BUF,
        }
    }

    /// 工作节点长度偏移（WriteFile/ReadFile 第三参源）。
    pub const fn node_len_off(self) -> u32 {
        match self {
            Self::Write => WORKER_NODE_OFF_LEN, // +0x28
            Self::Read => WORKER_READ_NODE_OFF_LEN,
        }
    }

    /// 完成 vcall 槽偏移（vtable 相对；实参 = 节点+8）。
    pub const fn completion_vt_off(self) -> u32 {
        match self {
            Self::Write => WORKER_WRITE_DONE_VT_OFF,
            Self::Read => WORKER_READ_DONE_VT_OFF,
        }
    }
}

/// 控制分发器分支（`FUN_6f8794a0` switch(param_3) 六路；事实②）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsyncFileControlBranch {
    /// case 0：绑通知（`FUN_6f1645d0` → ctx+0x10；+0x18 置位 → SetEvent）。
    BindNotify,
    /// case 1：空支（落默认返 0）。
    Empty,
    /// case 2：清通知（`FUN_6f1645f0` → ctx+0x10=0；+0x1C 置位 → SetEvent）。
    ClearNotify,
    /// case 3：唤醒（链查 → +0x18 置位 → SetEvent）。
    Wake,
    /// case 4/5：post（`FUN_6f8790d0` 按序号取完成节点 → 插 +0xC0 链）+
    /// `FUN_6f8792e0` 释放。
    PostRelease,
    /// 其余：返 0。
    Default,
}

/// case 值 → 控制分发器分支（case 4 与 case 5 同支）。
pub fn asyncfile_control_branch(case: i32) -> AsyncFileControlBranch {
    match case {
        0 => AsyncFileControlBranch::BindNotify,
        1 => AsyncFileControlBranch::Empty,
        2 => AsyncFileControlBranch::ClearNotify,
        3 => AsyncFileControlBranch::Wake,
        4 | 5 => AsyncFileControlBranch::PostRelease,
        _ => AsyncFileControlBranch::Default,
    }
}

// —— 写分发门序模型（事实①/④：FUN_6f879dd0）——

/// [`FN_BIT_WRITE_SCHED`] 门序（登记序；末段失败支 = 投递失败回收对）。
pub const DISPATCH_GATE_STAGES: [&str; 7] = [
    "ECX空→返0",
    "锁A进",
    "DAT_6fbf169c 链查 node+0xC==this",
    "通知已绑门 +0x10≠0",
    "FUN_6f878cc0 入队（首参=操作类型0）",
    "FUN_6f879700 引用++",
    "FUN_6f164310 传输投递（失败→FUN_6f878e00 按序号回收+FUN_6f8792e0 引用--→seq=0）",
];

/// 写分发层结果模型（门序各关口终态；成功返 seq、其余返 0）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchOutcome {
    /// 会话指针空（ECX==0）→ 返 0。
    SessionNull,
    /// 链查未命中（无本会话 ctx）→ 返 0。
    ChainMiss,
    /// 命中但通知未绑（node+0x10==0）→ 不入队，返 0。
    NotifyUnbound,
    /// 入队 + 引用++ + 投递成功 → 返 seq。
    Submitted { seq: u16 },
    /// 投递失败 → 按序号回收节点 + 引用-- → 返 0。
    SubmitFailedRecycled { seq: u16 },
}

/// 写分发门序求值。`seq` 为入队原语分配的序号（仅后两态有效）。
pub fn write_dispatch_outcome(
    ecx_null: bool,
    chain_hit: bool,
    notify_bound: bool,
    submit_ok: bool,
    seq: u16,
) -> DispatchOutcome {
    if ecx_null {
        DispatchOutcome::SessionNull
    } else if !chain_hit {
        DispatchOutcome::ChainMiss
    } else if !notify_bound {
        DispatchOutcome::NotifyUnbound
    } else if submit_ok {
        DispatchOutcome::Submitted { seq }
    } else {
        DispatchOutcome::SubmitFailedRecycled { seq }
    }
}

// —— 失败路径动作模型（事实⑤：FUN_6f2f2c10）——

/// 块写失败路径动作（先 [`FN_WRITE_FAIL_PRE`]，后会话门
/// [`WRITE_SESSION_GATE_OFF`] 非 0 才拆 ctx 并清门）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockWriteFailAction {
    /// 会话门已 0（ctx 已不在）→ 无动作。
    Noop,
    /// 会话门非 0 → 经拆除 thunk 拆 AsyncFile ctx → 清 +0x100。
    TeardownCtxThenClearGate,
}

/// 失败路径求值（`FUN_6f2f2c10` 体内唯一分支）。
pub fn block_write_fail_action(session_active: bool) -> BlockWriteFailAction {
    if session_active {
        BlockWriteFailAction::TeardownCtxThenClearGate
    } else {
        BlockWriteFailAction::Noop
    }
}

// —— 块头/载荷中继实参模型（事实④/⑥：FUN_6f2f2a80 两调用点实参钉死）——

/// 块写入器的两型 [`FN_BIT_WRITE_RELAY`] 调用（实参钉死：头写
/// `(+0x210,+0x214, 8, 0, hdr)` / 载荷写 `(+0x210,+0x214, 源+0xC长度, 1, src)`；
/// 8B 块头类型 = `NetGameStore::ChunkHeader`〔RTTI 正名，事实⑥〕）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockWriteRelay {
    /// 8B 块头写。
    Header,
    /// 载荷写。
    Payload,
}

impl BlockWriteRelay {
    /// 中继长度实参（载荷写取源缓冲 [`CHUNK_SOURCE_LEN_OFF`] 槽的长度值）。
    pub const fn relay_len(self, payload_len: u32) -> u32 {
        match self {
            Self::Header => CHUNK_HEADER_LEN as u32,
            Self::Payload => payload_len,
        }
    }

    /// 中继旗标实参（→ 节点 [`ASYNCFILEOP_OFF_FLAGS`] 槽）。
    pub const fn relay_flag(self) -> u32 {
        match self {
            Self::Header => WRITE_FLAG_HEADER,
            Self::Payload => WRITE_FLAG_PAYLOAD,
        }
    }
}

// ---------------------------------------------------------------------------
// 写会话级整合（E-0092 认领刀·刀③）：编排模型层既有件（SessionSeqCounter/
// WorkerQueue 门序/BlockWriteRelay/失败路径/控制分发器）串成完整写会话，与
// E-0119 读侧回环对拍。
//
// **+0x54 宽度张力按档处置 = 沿留登记不猜**（e0092.md 仲裁注记口径：契约
// u16 域 vs 活档 dword 自增 `ff 46 54`——模型按契约 u16 承载，单调/回绕
// 旗标/8 桶语义不受宽度口径影响）。
//
// **边界（认领块硬边界）**：AsyncFile 真线程/IO 时机运行期行为后置——会话
// 缓冲为本模型镜像（真落盘 = AsyncFile 工作者域）；zlib 压缩泵本体不实现
// （E-0081 公开源码域转写归后续刀）——载荷以「压缩泵输出」为输入；
// G 窗既有口径段（上方两段）不重做只消费；E-0092 未决①-⑥原样沿留。
// ---------------------------------------------------------------------------

/// 槽 11 写会话开启体的 deflateInit2_ 薄壳调用点（E-0092 §5：deflate 初始化
/// 薄壳 [`FN_SESSION_SHELL_DEFLATE`] 全引擎**唯一**调用点——写侧 windowBits=15
/// 唯一实例的开启现场；`e8 rel32` 直锚见 tests/save_write_session_e0092.rs）。
pub const SLOT11_INIT_CALL_SITE: u32 = 0x6f2f_1df5;

/// 槽 11 会话开启 shell 实参族（E-0076 §2 会话对形态 + E-0081 参数契约；
/// 顺序 = FUN_6f886ec0 调用面登记序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeflateOpenParams {
    /// 版本门串（[`ZLIB_VERSION`] "1.1.4"）。
    pub version: &'static str,
    /// z_stream 尺寸（[`Z_STREAM_SIZE`] 0x38）。
    pub stream_size: u32,
    /// 压缩等级（[`Z_DEFAULT_COMPRESSION_LEVEL`] 6）。
    pub level: u32,
    /// method（[`Z_DEFLATED`] 8）。
    pub method: u32,
    /// windowBits（[`SAVE_WINDOW_BITS`] 15——E-0092 §5 写侧唯一实例）。
    pub window_bits: u32,
    /// memLevel（[`SAVE_MEM_LEVEL`] 8）。
    pub mem_level: u32,
    /// strategy（[`Z_DEFAULT_STRATEGY`] 0）。
    pub strategy: u32,
}

/// 槽 11 开启契约实参（冻结值）。
pub const DEFLATE_OPEN_PARAMS: DeflateOpenParams = DeflateOpenParams {
    version: ZLIB_VERSION,
    stream_size: Z_STREAM_SIZE,
    level: Z_DEFAULT_COMPRESSION_LEVEL,
    method: Z_DEFLATED,
    window_bits: SAVE_WINDOW_BITS,
    mem_level: SAVE_MEM_LEVEL,
    strategy: Z_DEFAULT_STRATEGY,
};

/// ASYNCFILEOP 入队镜像快照（会话侧字段面；E-0092 事实① 九字段契约的
/// 会话级产物；`+0x1C EDX 直通` 的现场值块写路未钉——按 0 承载，未证沿留）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AsyncFileOpSnapshot {
    /// `+0x8` 序号（桶键 = [`SessionSeqCounter`] 分配值）。
    pub seq: u16,
    /// `+0x10/+0x14` 64 位文件偏移（中继时游标值）。
    pub offset: u64,
    /// `+0x18` 操作类型（块写路 = [`ASYNCFILEOP_OP_KIND_WRITE_SESSION`]）。
    pub op_kind: u32,
    /// `+0x1C` EDX 直通（块写路现场未钉，按 0 承载——未证沿留）。
    pub edx_passthrough: u32,
    /// `+0x20` 长度（中继长度实参）。
    pub len: u32,
    /// `+0x28` 旗标（[`WRITE_FLAG_HEADER`]/[`WRITE_FLAG_PAYLOAD`]）。
    pub flags: u32,
    /// 8 桶表插入偏移（`+0x5C + (seq&7)×0xC` 表达式产物，
    /// [`seq_bucket_insert_off`]）。
    pub bucket_insert_off: u32,
}

/// 写会话错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteSessionError {
    /// 会话门关（+0x100 已清/关闭旗标置位）——E-0092 事实⑤ 失败路径后的
    /// 不再写形态。
    SessionClosed,
}

/// 写会话级整合模型（E-0092 事实①④⑤⑥ 编排 + E-0080 raw 块写入器两调用点
/// 实参钉死 + E-0119 读侧对合端）。
///
/// 字段逐项对应会话对象登记域（E-0076 §2/E-0092 事实①⑤）；`archive` 为
/// 已落盘块流的模型镜像（真落盘 = [`FN_ASYNCFILE_WORKER_LOOP`] 域，运行期
/// 不建模）。压缩泵不实现（E-0081 转写归后续刀）——[`WriteSession::
/// write_chunk`] 以压缩泵输出载荷为输入。
#[derive(Debug, Clone, Default)]
pub struct WriteSession {
    /// `+0x100` 会话激活门（[`WRITE_SESSION_GATE_OFF`]）。
    pub gate_active: bool,
    /// `+0x104` 关闭旗标（[`SESSION_CLOSE_FLAG_OFF`]；失败收尾
    /// [`block_write_fail_action`] 域）。
    pub close_flag: bool,
    /// `+0x54/+0x58` 序号计数器（宽度张力沿留注记见 [`SessionSeqCounter`]）。
    pub seq: SessionSeqCounter,
    /// `+0x210/+0x214` 64 位文件偏移游标。
    pub cursor: FileOffsetCursor,
    /// `+0x20c` 块计数（[`BLOCK_COUNT_OFF`]）。
    pub block_count: u32,
    /// `+0x208` 末块载荷长（[`LAST_PAYLOAD_LEN_OFF`]）。
    pub last_payload_len: u32,
    /// 槽 14 回拷对镜像 {+0x21c, +0x220, +0x218}（[`SLOT14_ROLLBACK_COPIES`]
    /// dest←src 语义；恢复方向「回退嫌疑」未证——E-0076 未决⑤，只存快照）。
    pub rollback_copy: Option<(u32, u32, u32)>,
    /// AsyncFile ctx 已绑定（E-0092 事实②注册链 + 事实④ `node+0xC==this`
    /// 链查命中域）。
    pub ctx_bound: bool,
    /// 通知已绑（E-0092 事实④ `node+0x10≠0` 门——未绑 = 分发不入队）。
    pub notify_bound: bool,
    /// 已投递 ASYNCFILEOP 镜像序（头/载荷两条/块）。
    pub ops: Vec<AsyncFileOpSnapshot>,
    /// 写分发门序结果账（[`DispatchOutcome`] 序）。
    pub dispatches: Vec<DispatchOutcome>,
    /// 已落盘块流镜像（8B 头 + 载荷连续；= [`read_save_archive`] 的输入形）。
    pub archive: Vec<u8>,
}

impl WriteSession {
    /// 槽 11 写会话开启（E-0076 §2 懒旗/回调对/shell 形态 + E-0092 事实②④
    /// ctx 注册与通知绑定）：gate 置位、计数器/游标/块计数清零、ctx 绑定 +
    /// 通知绑定（模型面——真线程/IO 后置）；shell 实参族 =
    /// [`DEFLATE_OPEN_PARAMS`]（唯一调用点 [`SLOT11_INIT_CALL_SITE`]）。
    pub fn open() -> Self {
        Self {
            gate_active: true,
            close_flag: false,
            seq: SessionSeqCounter::new(),
            cursor: FileOffsetCursor::new(),
            block_count: 0,
            last_payload_len: 0,
            rollback_copy: None,
            ctx_bound: true,
            notify_bound: true,
            ops: Vec::new(),
            dispatches: Vec::new(),
            archive: Vec::new(),
        }
    }

    /// 写分发门序求值（E-0092 事实④ [`DISPATCH_GATE_STAGES`]——会话级整合
    /// 中 ECX 空/链查 miss 两态不发生〔ctx 已绑定〕，投递成功即 Submitted）。
    fn dispatch(&mut self, seq: u16) -> DispatchOutcome {
        let outcome = write_dispatch_outcome(false, self.ctx_bound, self.notify_bound, true, seq);
        self.dispatches.push(outcome);
        outcome
    }

    /// 中继一拍（[`BlockWriteRelay`] 实参模型 → ASYNCFILEOP 快照 + 游标推进 +
    /// 块流镜像追加；E-0092 事实① 字段写入序 + E-0080 raw 两调用点实参）。
    fn relay(&mut self, which: BlockWriteRelay, bytes: &[u8], seq: u16) -> AsyncFileOpSnapshot {
        let snapshot = AsyncFileOpSnapshot {
            seq,
            offset: ((self.cursor.hi as u64) << 32) | self.cursor.lo as u64,
            op_kind: ASYNCFILEOP_OP_KIND_WRITE_SESSION,
            edx_passthrough: 0,
            len: which.relay_len(bytes.len() as u32),
            flags: which.relay_flag(),
            bucket_insert_off: seq_bucket_insert_off(seq),
        };
        self.ops.push(snapshot);
        self.cursor.advance(bytes.len() as u32);
        self.archive.extend_from_slice(bytes);
        snapshot
    }

    /// 块写入器会话级整合（E-0080 raw `FUN_6f2f2a80` 形态转录 + E-0119 事实②
    /// 长度恢复口径）：门序（gate 关 = [`WriteSessionError::SessionClosed`]）→
    /// 序号推进（[`SessionSeqCounter::next`]，回绕闩锁在计数器内）→ 8B 块头
    /// （kind = 载荷长低 16 位〔`src+0xC` 双口径，载荷 >0xFFFF 读侧不可恢复
    /// = E-0119 未决③域〕、seq、双校验折叠〔校验源 = 压缩泵域输入，
    /// 被哈希域未证 E-0092 未决②，原样承载〕）→ 头中继（8, 0）→ 载荷中继
    /// （len, 1）→ 块计数/末块长 + 提前 return 语义（[`FN_WRITE_TAIL`] 仅
    /// 门关/写败路走，E-0119 事实②）→ 写分发 Submitted{seq}。
    ///
    /// 返回 (块头, 头中继快照, 载荷中继快照)。
    pub fn write_chunk(
        &mut self,
        payload: &[u8],
        checksums: [u32; 2],
    ) -> Result<(ChunkHeader, AsyncFileOpSnapshot, AsyncFileOpSnapshot), WriteSessionError> {
        if !self.gate_active || self.close_flag {
            return Err(WriteSessionError::SessionClosed);
        }
        let seq = self.seq.next();
        let header = ChunkHeader::with_folds(payload.len() as u16, seq, checksums[0], checksums[1]);
        let hdr_snapshot = self.relay(BlockWriteRelay::Header, &header.encode(), seq);
        let payload_snapshot = self.relay(BlockWriteRelay::Payload, payload, seq);
        // 成功路径（E-0080 raw）：+0x20C++、+0x208=len 后提前 return。
        self.block_count += 1;
        self.last_payload_len = payload.len() as u32;
        let dispatch = self.dispatch(seq);
        debug_assert!(matches!(dispatch, DispatchOutcome::Submitted { .. }));
        Ok((header, hdr_snapshot, payload_snapshot))
    }

    /// 槽 14 回拷（E-0076 §2：+0x21c←+0x210、+0x220←+0x214、+0x218←+0x20c——
    /// 三对回拷快照；「写会话回退嫌疑」的恢复方向未证，本模型只存不恢复）。
    pub fn snapshot_rollback(&mut self) {
        self.rollback_copy = Some((self.cursor.lo, self.cursor.hi, self.block_count));
    }

    /// 块写失败路径动作（E-0092 事实⑤ [`block_write_fail_action`]：会话门
    /// 非 0 → 拆 AsyncFile ctx + 清 +0x100 + 关闭旗标 [+0x104]）。
    pub fn fail_block(&mut self) {
        if block_write_fail_action(self.gate_active)
            == BlockWriteFailAction::TeardownCtxThenClearGate
        {
            self.ctx_bound = false;
            self.gate_active = false;
            self.close_flag = true;
        }
    }

    /// 会话序号域现状（+0x54 计数/回绕闩锁旗标 +0x58）。
    pub fn seq_state(&self) -> (u16, bool) {
        (self.seq.counter(), self.seq.wrap_flag())
    }

    /// 会话缓冲（已落盘块流镜像；= 读侧 [`read_save_archive`] 可解析形）。
    pub fn archive_bytes(&self) -> &[u8] {
        &self.archive
    }
}
