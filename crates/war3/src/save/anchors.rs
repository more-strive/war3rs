//! 冻结档地址锚（vtable/zlib 表/上下文链 VA+写链/会话层/校验源函数地址带）。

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
/// 文件上下文链全局（E-0082 §2：AsyncFile 对象链 node+0xC 键 id 走查
/// `cmp [x+0xC]==ECX`——ECX=键 id 非会话指针；= 管理器 0x6fbf1668 的 +0x34
/// 链头字段〔E-0092 事实②定案 + 增补结论①勘正〕）。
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
/// 块头校验源（30B 单域 crc32 包装：crc32(0,0,0) 初始化 + crc32(crc,ECX=buf,
/// EDX=len) 一次·返 raw crc32·折叠不在其中——FUN_6f887830 全引擎 E8 恰
/// 2 站均在本体；被哈希域已定案 E-0092 增补结论②〔crc1=块头 8B〔+4 槽
/// 清零参与〕/crc2=载荷〕，勘正「双查询折叠双 u16 单函数内」旧读法）。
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
