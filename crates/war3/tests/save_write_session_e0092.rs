//! E-0092 认领刀（线三子窗·刀③）证据检查：存档写侧会话级整合 + E-0119 读侧
//! 回环对拍。
//!
//! 消费面：`save` §写会话级整合（docs/evidence/e0092.md 认领块 + G 窗既有
//! 编排模型层〔SessionSeqCounter/写分发门序/BlockWriteRelay/失败路径〕+
//! E-0080 raw 块写入器两调用点实参 + E-0119 事实②长度恢复口径 + E-0092 §5
//! SLOT11 唯一调用点）；读侧 = E-0119 [`read_save_archive`] 全链（E-0006
//! zlib 形态同形复用）。
//!
//! **边界**：压缩泵（zlib codec 本体，E-0081 公开源码域转写归后续刀）不实现
//! ——回环以「压缩泵输出」（合成 RFC1950 stored 流，与 save_e0112 同法）为
//! 输入，明记为合成展开层对拍、非真档压缩（E-0119 未决④同口径：真档语料
//! 缺）。+0x54 宽度张力按档处置 = 沿留登记不猜。AsyncFile 真线程/IO 时机
//! 后置。

mod common;

#[path = "save_write_session_e0092/checksum.rs"]
mod checksum;

use common::sha256;
use std::path::Path;
use war3::pe::PeImage;
use war3::save::{
    self, block_write_fail_action, seq_bucket_insert_off, write_dispatch_outcome,
    AsyncFileOpSnapshot, BlockWriteFailAction, BlockWriteRelay, ChunkHeader, DispatchOutcome,
    FileOffsetCursor, SessionSeqCounter, WriteSession, WriteSessionError,
    ASYNCFILEOP_OP_KIND_WRITE_SESSION, BLOCK_COUNT_OFF, CURSOR_CARRY_OFF, CURSOR_POS_OFF,
    DEFLATE_OPEN_PARAMS, DISPATCH_GATE_STAGES, LAST_PAYLOAD_LEN_OFF, SAVE_MEM_LEVEL,
    SAVE_WINDOW_BITS, SESSION_CLOSE_FLAG_OFF, SLOT11_INIT_CALL_SITE, SLOT14_ROLLBACK_COPIES,
    WRITE_SESSION_GATE_OFF, ZLIB_VERSION, Z_DEFAULT_COMPRESSION_LEVEL, Z_DEFAULT_STRATEGY,
    Z_DEFLATED, Z_STREAM_SIZE,
};

const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn game_dll() -> Vec<u8> {
    let path = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
    ));
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
    data
}

/// 合成 RFC1950 stored 流（压缩泵输出替身——E-0081 codec 转写归后续刀；
/// 与 tests/save_e0112.rs 同法：2B 头 + BTYPE=00 分片块 + adler32 BE 尾）。
fn stored_zlib(data: &[u8], block_size: usize) -> Vec<u8> {
    assert!(!data.is_empty());
    let mut out = vec![0x78, 0x01];
    let mut pos = 0usize;
    while pos < data.len() {
        let end = (pos + block_size).min(data.len());
        let chunk = &data[pos..end];
        out.push(if end == data.len() { 1 } else { 0 });
        out.extend_from_slice(&(chunk.len() as u16).to_le_bytes());
        out.extend_from_slice(&(!(chunk.len() as u16)).to_le_bytes());
        out.extend_from_slice(chunk);
        pos = end;
    }
    // adler32（RFC1950；模 65521 两和累计）。
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in data {
        a = (a + byte as u32) % 65521;
        b = (b + a) % 65521;
    }
    out.extend_from_slice(&((b << 16) | a).to_be_bytes());
    out
}

// ---------------------------------------------------------------------------
// 活档锚：SLOT11 写会话开启唯一调用点（E-0092 §5）
// ---------------------------------------------------------------------------

#[test]
fn slot11_init_call_site_live() {
    let data = game_dll();
    let pe = PeImage::parse(&data).expect("PE 解析");
    let rva = pe
        .va_to_rva(SLOT11_INIT_CALL_SITE)
        .expect("SLOT11 调用点 rva");
    let win = pe.read(rva, 5).expect("调用点字节");
    assert_eq!(win[0], 0xe8, "call rel32 形");
    let rel = u32::from_le_bytes([win[1], win[2], win[3], win[4]]);
    let target = SLOT11_INIT_CALL_SITE + 5 + rel;
    assert_eq!(
        target, 0x6f88_6ec0,
        "SLOT11 唯一调用点 → FN_SESSION_SHELL_DEFLATE（E-0092 §5 deflate 薄壳）"
    );
    // 交叉：save.rs 既有槽 12 读会话对（E-0092 §5 三调用点中另两点非 SLOT11）。
    assert_eq!(save::SLOT12_INIT_CALL_SITE, 0x6f2f_3405);
}

// ---------------------------------------------------------------------------
// 会话开启契约（槽 11 形态 + 参数族）
// ---------------------------------------------------------------------------

#[test]
fn write_session_open_contract() {
    let s = WriteSession::open();
    assert!(s.gate_active, "+0x100 会话门置位");
    assert!(!s.close_flag, "+0x104 关闭旗标清");
    assert_eq!(s.seq_state(), (0, false), "+0x54 计数/+0x58 旗标构造清零");
    assert_eq!(s.cursor, FileOffsetCursor::new(), "+0x210/+0x214 清零");
    assert_eq!(s.block_count, 0, "+0x20c 清零");
    assert_eq!(s.last_payload_len, 0, "+0x208 清零");
    assert!(s.rollback_copy.is_none(), "槽 14 回拷对未拍");
    assert!(
        s.ctx_bound && s.notify_bound,
        "ctx 绑定 + 通知已绑（分发门前置）"
    );
    assert!(s.ops.is_empty() && s.dispatches.is_empty() && s.archive.is_empty());

    // 开启实参族交叉（E-0081 契约常量 + E-0092 §5 写侧唯一实例 windowBits=15）。
    assert_eq!(DEFLATE_OPEN_PARAMS.version, ZLIB_VERSION);
    assert_eq!(DEFLATE_OPEN_PARAMS.version, "1.1.4");
    assert_eq!(DEFLATE_OPEN_PARAMS.stream_size, Z_STREAM_SIZE);
    assert_eq!(DEFLATE_OPEN_PARAMS.stream_size, 0x38);
    assert_eq!(DEFLATE_OPEN_PARAMS.level, Z_DEFAULT_COMPRESSION_LEVEL);
    assert_eq!(DEFLATE_OPEN_PARAMS.level, 6);
    assert_eq!(DEFLATE_OPEN_PARAMS.method, Z_DEFLATED);
    assert_eq!(DEFLATE_OPEN_PARAMS.method, 8);
    assert_eq!(DEFLATE_OPEN_PARAMS.window_bits, SAVE_WINDOW_BITS);
    assert_eq!(DEFLATE_OPEN_PARAMS.window_bits, 15);
    assert_eq!(DEFLATE_OPEN_PARAMS.mem_level, SAVE_MEM_LEVEL);
    assert_eq!(DEFLATE_OPEN_PARAMS.mem_level, 8);
    assert_eq!(DEFLATE_OPEN_PARAMS.strategy, Z_DEFAULT_STRATEGY);
    assert_eq!(DEFLATE_OPEN_PARAMS.strategy, 0);
    // 会话域字段对合（既有契约常量消费面）。
    assert_eq!(WRITE_SESSION_GATE_OFF, 0x100);
    assert_eq!(SESSION_CLOSE_FLAG_OFF, 0x104);
    assert_eq!(CURSOR_POS_OFF, 0x210);
    assert_eq!(CURSOR_CARRY_OFF, 0x214);
    assert_eq!(BLOCK_COUNT_OFF, 0x20c);
    assert_eq!(LAST_PAYLOAD_LEN_OFF, 0x208);
    // 写分发门序既有口径消费（G 窗段不重做）。
    assert_eq!(DISPATCH_GATE_STAGES.len(), 7);
}

// ---------------------------------------------------------------------------
// 写→读回环对拍（逐块对拍；E-0119 读侧全链）
// ---------------------------------------------------------------------------

#[test]
fn write_read_roundtrip_per_block() {
    // 源 = 确定性图案；压缩泵输出替身 = stored 流（合成展开层，非真档压缩）。
    let source: Vec<u8> = (0..10000u32)
        .map(|i| (i.wrapping_mul(2654435761) >> 16) as u8)
        .collect();
    let compressed = stored_zlib(&source, 4096);

    let mut session = WriteSession::open();
    let mut written_headers: Vec<ChunkHeader> = Vec::new();
    // 三块切分（8192/3/余）；E-0092 增补结论②：两域各自 CRC32 后折叠。
    // 期望由 Python zlib.crc32 按同一显式 stored 流独立计算。
    let expected_crcs = [
        [0x61c3_3550, 0x6e14_e7c5],
        [0xa665_7981, 0x368f_d7d2],
        [0x9d42_f662, 0x62a0_fda0],
    ];
    let mut cuts = vec![8192usize, 3];
    let total = compressed.len();
    cuts.push(total - 8192 - 3);
    let mut off = 0usize;
    for (i, &len) in cuts.iter().enumerate() {
        let payload = &compressed[off..off + len];
        off += len;
        let [v6, v7] = expected_crcs[i];
        let (hdr, hdr_op, pl_op) = session.write_chunk(payload).expect("块写入");
        // 块头契约：kind = 载荷长低 16 位（E-0119 事实②）、序号 = 计数器、
        // 校验对 = 两次独立折叠（可不等，E-0080 布局精度勘误）。
        assert_eq!(hdr.kind, len as u16);
        assert_eq!(hdr.seq, (i + 1) as u16);
        assert_eq!(hdr.checksum[0], ChunkHeader::checksum_fold(v6));
        assert_eq!(hdr.checksum[1], ChunkHeader::checksum_fold(v7));
        assert_ne!(hdr.checksum[0], hdr.checksum[1]);
        written_headers.push(hdr);
        // 中继实参模型（E-0092 事实⑥：头写 (8,0)/载荷写 (len,1)）。
        assert_eq!(hdr_op.len, 8);
        assert_eq!(hdr_op.flags, BlockWriteRelay::Header.relay_flag());
        assert_eq!(pl_op.len, len as u32);
        assert_eq!(pl_op.flags, BlockWriteRelay::Payload.relay_flag());
        assert_eq!(pl_op.op_kind, ASYNCFILEOP_OP_KIND_WRITE_SESSION);
        assert_eq!(pl_op.bucket_insert_off, seq_bucket_insert_off(hdr.seq));
        // 偏移账：头 op 偏移 = 前Code累计；载荷 op 偏移 = 头 op + 8。
        assert_eq!(pl_op.offset, hdr_op.offset + 8);
    }
    assert_eq!(off, total);

    // 会话级账（成功路径 E-0080 raw：+0x20C++、+0x208=len 提前 return）。
    assert_eq!(session.block_count, 3);
    assert_eq!(session.last_payload_len, *cuts.last().unwrap() as u32);
    let (counter, wrap) = session.seq_state();
    assert_eq!((counter, wrap), (3, false));
    // 写分发门序：Submitted 序（seq 1..=3）。
    assert_eq!(
        session.dispatches,
        vec![
            DispatchOutcome::Submitted { seq: 1 },
            DispatchOutcome::Submitted { seq: 2 },
            DispatchOutcome::Submitted { seq: 3 },
        ]
    );
    // 游标终值 = 全账（8B 头×3 + 载荷总长）。
    let expect_total = 8 * 3 + total;
    assert_eq!(
        ((session.cursor.hi as u64) << 32) | session.cursor.lo as u64,
        expect_total as u64
    );

    // 读侧回环对拍（E-0119 read_save_archive 全链）。
    let file = session.archive_bytes().to_vec();
    let read = save::read_save_archive(&file, source.len()).expect("读侧解析+展开");
    assert_eq!(
        read.blocks, written_headers,
        "逐块头全等（kind/seq/双校验）"
    );
    assert_eq!(read.payload_total, total, "载荷拼接总长");
    assert_eq!(read.inflated, source, "展开逐字节对合");
    assert_eq!(read.session.total_in, total as u32);
    assert_eq!(read.session.total_out, source.len() as u32);
    assert!(
        read.session.step_success(0),
        "槽 12 成功判据（step==0 && total_out==出长）"
    );
    // 读侧游标镜像 == 写侧游标终值 == 档长。
    assert_eq!(file.len(), expect_total);
}

// ---------------------------------------------------------------------------
// 序号回绕跨越（+0x54 u16 单调 + +0x58 闩锁；读侧回绕合法）
// ---------------------------------------------------------------------------

#[test]
fn seq_wrap_crossing() {
    // 源 65521B → stored 两块切分 → 压缩流恰 65537B → 65537 个单字节块
    // （序号 1..=65535 → 0〔+0x58 闩锁〕→ 1）。
    let source: Vec<u8> = (0..65521u32).map(|i| (i * 7 % 251) as u8).collect();
    let compressed = stored_zlib(&source, 32768);
    assert_eq!(
        compressed.len(),
        65537,
        "构造：2 + (5+32768) + (5+32753) + 4"
    );

    let mut session = WriteSession::open();
    for byte in &compressed {
        session
            .write_chunk(std::slice::from_ref(byte))
            .expect("单字节块");
    }
    // 回绕闩锁：计数器回 0 时 +0x58 置位并保持（requires_wrap_scan）。
    assert_eq!(session.seq_state(), (1, true));
    assert!(session.seq.requires_wrap_scan());
    assert_eq!(session.block_count, 65537);

    // 读侧：回绕段合法（E-0092 §5 u16 单调回绕），逐字节对合。
    let file = session.archive_bytes().to_vec();
    let read = save::read_save_archive(&file, source.len()).expect("回绕段读侧解析");
    assert_eq!(read.blocks.len(), 65537);
    assert_eq!(read.inflated, source);
    assert_eq!(read.blocks[65535].seq, 0, "第 65536 块序号回绕到 0");
    assert_eq!(read.blocks[65536].seq, 1, "第 65537 块序号续 1");
    // 固定 zlib 向量：len=1，seq=0xffff/0/1，两校验槽清零的头 CRC fold。
    for (index, expected) in [(65534, 0x349f), (65535, 0x767f), (65536, 0x6e86)] {
        assert_eq!(read.blocks[index].checksum[0], expected);
    }
    // 桶表偏移面：seq=0 → 插基 +0x5C；seq=1 → +0x5C+0xC（8 桶 (seq&7)）。
    assert_eq!(seq_bucket_insert_off(0), 0x5C);
    assert_eq!(seq_bucket_insert_off(1), 0x5C + 0xC);
}

// ---------------------------------------------------------------------------
// 门序求值/槽 14 回拷/失败路径（既有编排模型件消费）
// ---------------------------------------------------------------------------

#[test]
fn dispatch_gate_rollback_and_fail_path() {
    // 写分发门序既有件消费（G 窗段）：链查 miss / 通知未绑 / 投递失败三终态。
    assert_eq!(
        write_dispatch_outcome(false, false, true, true, 9),
        DispatchOutcome::ChainMiss
    );
    assert_eq!(
        write_dispatch_outcome(false, true, false, true, 9),
        DispatchOutcome::NotifyUnbound
    );
    assert_eq!(
        write_dispatch_outcome(false, true, true, false, 9),
        DispatchOutcome::SubmitFailedRecycled { seq: 9 }
    );

    let mut session = WriteSession::open();
    session.write_chunk(b"abc").expect("写入");
    // 槽 14 回拷（E-0076 §2 三对 dest←src；恢复方向未证——只存快照）。
    session.snapshot_rollback();
    let (lo, hi, blocks) = session.rollback_copy.expect("回拷已拍");
    assert_eq!(
        (lo, hi, blocks),
        (session.cursor.lo, session.cursor.hi, session.block_count)
    );
    assert_eq!(
        SLOT14_ROLLBACK_COPIES,
        [(0x21c, 0x210), (0x220, 0x214), (0x218, 0x20c)]
    );

    // 失败路径动作（E-0092 事实⑤）：拆 ctx + 清 +0x100 + +0x104 关闭旗标。
    session.fail_block();
    assert!(!session.gate_active);
    assert!(session.close_flag);
    assert!(!session.ctx_bound);
    assert_eq!(
        block_write_fail_action(false),
        BlockWriteFailAction::Noop,
        "门已清 → 无动作（不重复拆除）"
    );
    // 门关后写入拒绝。
    assert_eq!(
        session.write_chunk(b"x"),
        Err(WriteSessionError::SessionClosed)
    );
}

#[test]
fn op_snapshot_shape_e0092() {
    // ASYNCFILEOP 快照字段面（E-0092 事实① 九字段契约的会话级产物；
    // +0x1C EDX 直通块写路未钉按 0 承载——未证沿留）。
    let mut session = WriteSession::open();
    session.write_chunk(&[0x11u8, 0x22]).expect("写入");
    let ops: &[AsyncFileOpSnapshot] = &session.ops;
    assert_eq!(ops.len(), 2, "每块两条中继（头+载荷）");
    assert_eq!(ops[0].seq, 1);
    assert_eq!(ops[0].offset, 0);
    assert_eq!(ops[1].offset, 8);
    assert_eq!(ops[1].len, 2);
    for op in ops {
        assert_eq!(op.op_kind, ASYNCFILEOP_OP_KIND_WRITE_SESSION);
        assert_eq!(op.edx_passthrough, 0, "未证沿留占位");
    }
    // 写侧双域已落（E-0092 增补结论②），读侧仍只回显；载荷非 zlib 流，
    // 走块流镜像直读不展开。固定值由 Python zlib.crc32 独立计算。
    let file = session.archive_bytes().to_vec();
    let mut stream = save::ChunkStream::new(&file);
    let (hdr, payload) = stream.next_chunk().expect("读块失败").expect("块流首块");
    assert_eq!(hdr.checksum, [0xe7ea, 0xb76b]);
    assert_eq!(payload, &[0x11, 0x22]);
    assert!(stream.next_chunk().expect("读块失败").is_none(), "档尾");
    // SessionSeqCounter 既有件消费（G 窗段；宽度张力沿留注记同档口径）。
    let mut c = SessionSeqCounter::new();
    assert_eq!(c.next(), 1, "先自增后取值");
    assert!(!c.requires_wrap_scan());
}

#[test]
fn cursor_rollover_64bit() {
    // 64 位偏移游标进位（+0x210 低双字回绕 → +0x214 进位；E-0092 §3 字节偏移）。
    let mut cur = FileOffsetCursor::new();
    cur.lo = u32::MAX - 4;
    cur.advance(8);
    assert_eq!(cur.lo, 3, "0xFFFFFFFB + 8 = 0x1_00000003");
    assert_eq!(cur.hi, 1);
    let mut cur2 = FileOffsetCursor::new();
    cur2.advance(0xfffffff0);
    cur2.advance(0x20);
    assert_eq!((cur2.lo, cur2.hi), (0x10, 1));
}
