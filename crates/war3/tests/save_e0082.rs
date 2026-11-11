//! E-0080/E-0081/E-0082 证据检查：crc32 × zlib 身份锚 × 8B 块头 × 位游标。
//!
//! - crc32（E-0082 §1：FUN_6f887830 = 标准 zlib crc32）：冻结档表 0x6fa69168
//!   逐值互证 + 标准测试向量 + 增量一致性；
//! - zlib 1.1.4 身份（E-0081）：版本串指针槽解引用、"1.1.4"、`z_errmsg[10]`
//!   活档全表互证、错误码→消息索引式；
//! - 8B 块头（E-0080 §2，布局以 raw 伪码为准 = 4×u16，`u32 0` 为瞬态清零）：
//!   折叠公式、编解码往返、双校验独立取值；
//! - 写链（E-0082 §3）：槽 13 thunk 字节级 `e9 rel32` → 块写入器；
//! - 位游标（E-0080 §2）：进位原式边界（0xffff_fff7 比较 = 回绕进位）。
//! 语料缺失/失配=红（诚实失败）。

mod common;

use common::sha256;
use std::path::Path;
use war3::pe::PeImage;
use war3::save::{
    crc32, crc32_update, z_errmsg_for, ChunkHeader, FileOffsetCursor, CRC_TABLE,
    CSAVEGAME_VTABLE_VA, FN_BLOCK_WRITER, FN_WRITE_THUNK, INFLATE_INIT_QUAD, INFLATE_INIT_TABLE_VA,
    SAVEGAME_VTABLE, SLOT_WRITE_EXEC, STREAM_STATES, ZLIB_CRC_TABLE_VA, ZLIB_ERRMSG_TABLE_VA,
    ZLIB_VERSION, ZLIB_VERSION_PTR_VA, Z_BUF_ERROR, Z_ERRMSG, Z_STREAM_ERROR, Z_STREAM_SIZE,
    Z_VERSION_ERROR,
};

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

/// 读档 + 基线断言 + 解析 + 回调（摘要不符=红：地址/取值前提失效）。
fn with_pe(f: impl FnOnce(&PeImage<'_>)) {
    let path = Path::new(GAME_DLL);
    let data = std::fs::read(path).unwrap_or_else(|e| panic!("读不到 {}: {e}", path.display()));
    assert_eq!(
        sha256(&data),
        hex(GAME_DLL_SHA256),
        "Game.dll 摘要不符——证据基线已变，本测试的地址/取值前提失效"
    );
    let pe = PeImage::parse(&data).expect("PE 解析");
    f(&pe);
}

fn hex(s: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap();
    }
    out
}

// ---------------------------------------------------------------------------
// crc32（E-0082 §1）
// ---------------------------------------------------------------------------

#[test]
fn crc_table_live_256() {
    with_pe(|pe| {
        let rva = |va: u32| pe.va_to_rva(va).expect("VA 不在映像内");
        for i in 0..256u32 {
            let live = pe
                .read_u32(rva(ZLIB_CRC_TABLE_VA + i * 4))
                .expect("读 crc 表项");
            assert_eq!(live, CRC_TABLE[i as usize], "crc 表项 {i} 与生成表不符");
        }
    });
}

#[test]
fn crc32_standard_vectors() {
    // CRC-32/ISO-HDLC（zlib crc32）标准校验值。
    assert_eq!(crc32(b""), 0x0000_0000);
    assert_eq!(crc32(b"a"), 0xE8B7_BE43);
    assert_eq!(crc32(b"abc"), 0x3524_41C2);
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    assert_eq!(crc32(b"message digest"), 0x2015_9D7F);
    assert_eq!(crc32(b"abcdefghijklmnopqrstuvwxyz"), 0x4C27_50BD);
}

#[test]
fn crc32_incremental_consistency() {
    let data = b"Warcraft III Frozen Throne save stream";
    let whole = crc32(data);
    let split = crc32_update(crc32_update(crc32(&data[..7]), &data[7..21]), &data[21..]);
    assert_eq!(whole, split, "zlib crc32(crc, buf) 增量语义");
}

// ---------------------------------------------------------------------------
// zlib 1.1.4 身份锚（E-0081）
// ---------------------------------------------------------------------------

#[test]
fn zlib_version_and_errmsg_live() {
    with_pe(|pe| {
        let rva = |va: u32| pe.va_to_rva(va).expect("VA 不在映像内");
        let str_va = pe.read_u32(rva(ZLIB_VERSION_PTR_VA)).expect("读版本串指针");
        let ver = pe.cstr(rva(str_va), 16).expect("读版本串");
        assert_eq!(ver, ZLIB_VERSION, "PTR_s_1_1_4 解引用应为 \"1.1.4\"");
        // z_errmsg[10]：0x6fb7827c 起 10 指针，逐槽解引用对表（含两个空串槽）。
        for (i, expect) in Z_ERRMSG.iter().enumerate() {
            let p = pe
                .read_u32(rva(ZLIB_ERRMSG_TABLE_VA + 4 * i as u32))
                .expect("读 z_errmsg 槽");
            let got = pe.cstr(rva(p), 32).unwrap_or("");
            assert_eq!(got, *expect, "z_errmsg[{i}] 活档串不符");
        }
        // 错误码族（E-0081）→ 消息索引式（ERR_MSG：z_errmsg[Z_NEED_DICT - err]）。
        assert_eq!(z_errmsg_for(Z_VERSION_ERROR), Some("incompatible version"));
        assert_eq!(z_errmsg_for(Z_STREAM_ERROR), Some("stream error"));
        assert_eq!(z_errmsg_for(Z_BUF_ERROR), Some("buffer error"));
        assert_eq!(z_errmsg_for(2), Some("need dictionary"));
        assert_eq!(z_errmsg_for(1), Some("stream end"));
        assert_eq!(z_errmsg_for(0), Some(""));
        assert_eq!(z_errmsg_for(99), None, "越界错误码无消息");
    });
}

#[test]
fn session_contract_anchors() {
    // 契约常量自洽（E-0080/E-0081）：流态三迁、z_stream 尺寸。
    assert_eq!(STREAM_STATES, [0x2a, 0x71, 0x29a]);
    assert_eq!(Z_STREAM_SIZE, 0x38);
    with_pe(|pe| {
        let rva = |va: u32| pe.va_to_rva(va).expect("VA 不在映像内");
        for (i, &expect) in INFLATE_INIT_QUAD.iter().enumerate() {
            let got = pe
                .read_u16(rva(INFLATE_INIT_TABLE_VA + 0xc * i as u32))
                .expect("读 init 表项");
            assert_eq!(got, expect, "inflate init 四初值 {i}");
        }
    });
}

// ---------------------------------------------------------------------------
// 8B 块头（E-0080 §2；布局按 raw 伪码 = 4×u16）
// ---------------------------------------------------------------------------

#[test]
fn chunk_header_fold_and_roundtrip() {
    // 折叠公式 (v>>16)^v（E-0082 §1）。
    assert_eq!(ChunkHeader::checksum_fold(0xCBF4_3926), 0xF2D2);
    assert_eq!(ChunkHeader::checksum_fold(0), 0);
    assert_eq!(ChunkHeader::checksum_fold(0x0001_0000), 1);
    // 两次独立校验源调用 → 双槽可不等（raw 伪码 v6/v7 分立）。
    let h = ChunkHeader::with_folds(0x0040, 7, 0xCBF4_3926, 0x1234_5678);
    assert_ne!(h.checksum[0], h.checksum[1]);
    let enc = h.encode();
    assert_eq!(enc.len(), 8);
    let dec = ChunkHeader::decode(&enc);
    assert_eq!(dec, h, "4×u16 编解码往返");
    // 布局字节序（LE）：类型@0..2 序号@2..4 校验1@4..6 校验2@6..8。
    assert_eq!(&enc[0..2], &0x0040u16.to_le_bytes());
    assert_eq!(&enc[2..4], &7u16.to_le_bytes());
    assert_eq!(
        &enc[4..6],
        &ChunkHeader::checksum_fold(0xCBF4_3926).to_le_bytes()
    );
    assert_eq!(
        &enc[6..8],
        &ChunkHeader::checksum_fold(0x1234_5678).to_le_bytes()
    );
}

// ---------------------------------------------------------------------------
// 写链（E-0082 §3）
// ---------------------------------------------------------------------------

#[test]
fn write_chain_thunk_live() {
    with_pe(|pe| {
        let rva = |va: u32| pe.va_to_rva(va).expect("VA 不在映像内");
        // 槽 13 值 = thunk 地址（虚表转录已互证，此处直取）。
        let thunk = SAVEGAME_VTABLE[SLOT_WRITE_EXEC];
        assert_eq!(thunk, FN_WRITE_THUNK);
        assert_eq!(
            pe.read_u32(rva(CSAVEGAME_VTABLE_VA + 4 * SLOT_WRITE_EXEC as u32))
                .unwrap(),
            thunk
        );
        // 字节级：55 8b ec 5d | e9 rel32 → 块写入器 FUN_6f2f2a80。
        let head = pe.read(rva(thunk), 9).expect("读 thunk 头 9 字节");
        assert_eq!(
            &head[0..4],
            &[0x55, 0x8b, 0xec, 0x5d],
            "push ebp; mov ebp,esp; pop ebp"
        );
        assert_eq!(head[4], 0xe9, "第 5 字节应为 jmp rel32");
        let rel = i32::from_le_bytes([head[5], head[6], head[7], head[8]]);
        let target = (thunk as i64 + 9 + rel as i64) as u32;
        assert_eq!(target, FN_BLOCK_WRITER, "thunk 应跳块写入器 FUN_6f2f2a80");
    });
}

// ---------------------------------------------------------------------------
// 64 位文件偏移游标（E-0080 §2 原式 + E-0092 §3 语义勘误：字节偏移）
// ---------------------------------------------------------------------------

#[test]
fn file_offset_cursor_carry_boundaries() {
    let mut c = FileOffsetCursor::new();
    assert_eq!((c.lo, c.hi), (0, 0));
    c.advance(8);
    assert_eq!((c.lo, c.hi), (8, 0), "常态推进");
    // 边界：旧值 0xffff_fff7 → 不进位（0xffff_fff7 不大于阈值 !8）。
    let mut c = FileOffsetCursor {
        lo: 0xffff_fff7,
        hi: 0,
    };
    c.advance(8);
    assert_eq!((c.lo, c.hi), (0xffff_ffff, 0), "旧值=阈值不进位");
    // 旧值 0xffff_fff8 → 回绕进高位。
    let mut c = FileOffsetCursor {
        lo: 0xffff_fff8,
        hi: 5,
    };
    c.advance(8);
    assert_eq!((c.lo, c.hi), (0, 6), "回绕进位 +1");
    // 载荷推进同式（raw 伪码 CARRY4(lo,len) = 低双字回绕进位）。
    let mut c = FileOffsetCursor {
        lo: 0xffff_fff0,
        hi: 2,
    };
    c.advance(0x20);
    assert_eq!((c.lo, c.hi), (0x10, 3), "载荷长度回绕进位");
}
