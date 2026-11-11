//! E-0112 证据检查：CSaveGame 读侧会话落码 × 写读回环闭环。
//!
//! - 槽 12 读会话体活档字节锚（E-0076 raw + E-0092 §5，本刀零桥直读登记）：
//!   回调对立即数 `mov [edi+0xd0/0xd4]`、版本串 `mov edx,0x6f986768`（E-0081
//!   版本门目标串）、init 薄壳 call rel32 → FUN_6f887640（E-0092 §5 在档调用点
//!   0x6f2f3405）、步进/后件 call → FUN_6f887140/6f887660；
//! - 读会话对象组装（槽 12 填充式 + 成功判据 total_out==avail_out，E-0076 raw）；
//! - 块流读取（E-0080 raw 镜像：kind=载荷长口径、8B 头、游标推进）与序号单调
//!   校验（E-0092 §5，u16 回绕合法）；
//! - 写读回环：既有写侧产品面（ChunkHeader::with_folds/encode +
//!   FileOffsetCursor）合成档 → 读侧逐字节对合。**真档语料缺**（testdata 无
//!   *.w3z/*.w3v）——全部验收为合成回环，见 docs/evidence 详情档未决族；
//! - zlib 展开路径：合成 RFC1950 stored 流（明记为展开层单测、非真档冒充；
//!   压缩形态与存档 deflate 会话 windowBits=+15 的 zlib 形态同形，E-0081/
//!   E-0092 §5），展开本体 = mpq::inflate::zlib_decompress 既有产品线（E-0006）。
//!
//! 语料缺失/失配=红（诚实失败）。

mod common;

use common::sha256;
use std::path::Path;
use war3::pe::PeImage;
use war3::save::{
    crc32, crc32_update, read_save_archive, seq_step_ok, ChunkHeader, ChunkStream,
    FileOffsetCursor, ReadSession, SaveArchiveRead, SaveReadError, CHUNK_HEADER_LEN,
    CSAVEGAME_VTABLE_VA, FN_READ_SESSION_STEP, FN_READ_SESSION_STEP_POST, FN_SESSION_SHELL_INFLATE,
    SAVEGAME_VTABLE, SESSION1_CALLBACKS, SESSION1_HEADER_OFF, SESSION2_CALLBACKS,
    SESSION2_HEADER_OFF, SLOT12_BODY_END, SLOT12_INIT_CALL_SITE, SLOT_SESSION_OPEN_INFLATE,
    ZSTREAM_AVAIL_IN_OFF, ZSTREAM_AVAIL_OUT_OFF, ZSTREAM_NEXT_IN_OFF, ZSTREAM_NEXT_OUT_OFF,
    ZSTREAM_TOTAL_IN_OFF, ZSTREAM_TOTAL_OUT_OFF, ZSTREAM_ZALLOC_OFF, ZSTREAM_ZFREE_OFF,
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

/// 子串搜索（活档字节锚用）。
fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// 扫窗内 e8 rel32 调用目标集合。
fn call_targets(window: &[u8], window_va: u32) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    for i in 0..window.len().saturating_sub(4) {
        if window[i] == 0xe8 {
            let rel =
                i32::from_le_bytes([window[i + 1], window[i + 2], window[i + 3], window[i + 4]]);
            let site = window_va + i as u32;
            out.push((site, (site as i64 + 5 + rel as i64) as u32));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 槽 12 读会话体活档字节锚（E-0076 raw 槽 12 体 + E-0092 §5 + E-0081 版本串）
// ---------------------------------------------------------------------------

#[test]
fn read_session_slot12_live_anchors() {
    with_pe(|pe| {
        let rva = |va: u32| pe.va_to_rva(va).expect("VA 不在映像内");
        // 槽 12 体 = 虚表槽 12 值（转录已活档互证，tests/save_e0067.rs；此处取值起窗）。
        let body = SAVEGAME_VTABLE[SLOT_SESSION_OPEN_INFLATE];
        assert_eq!(body, 0x6f2f_33c0, "槽 12 体登记值");
        assert_eq!(
            pe.read_u32(rva(
                CSAVEGAME_VTABLE_VA + 4 * SLOT_SESSION_OPEN_INFLATE as u32
            ))
            .unwrap(),
            body,
            "活档槽 12 = 读会话开启体"
        );
        // 序言 55 8b ec（本刀零桥直读登记）。
        let win = pe
            .read(rva(body), (SLOT12_BODY_END - body) as usize)
            .expect("读槽 12 体窗口");
        assert_eq!(
            &win[0..3],
            &[0x55, 0x8b, 0xec],
            "槽 12 体序言 push ebp;mov ebp,esp"
        );
        // 回调对立即数（E-0076 raw：+0xd0=FUN_6f2f3590 zalloc、+0xd4=LAB_6f2f35b0）。
        let d0 = {
            let mut p = vec![0xc7, 0x87, 0xd0, 0x00, 0x00, 0x00];
            p.extend_from_slice(&0x6f2f_3590u32.to_le_bytes());
            p
        };
        let d4 = {
            let mut p = vec![0xc7, 0x87, 0xd4, 0x00, 0x00, 0x00];
            p.extend_from_slice(&0x6f2f_35b0u32.to_le_bytes());
            p
        };
        assert!(
            contains(win, &d0),
            "槽 12 体应含 mov [edi+0xd0],FUN_6f2f3590"
        );
        assert!(
            contains(win, &d4),
            "槽 12 体应含 mov [edi+0xd4],LAB_6f2f35b0"
        );
        // 版本串注入（E-0081 版本门目标串 0x6f986768 = "1.1.4"）。
        let ver = {
            let mut p = vec![0xba];
            p.extend_from_slice(&0x6f98_6768u32.to_le_bytes());
            p
        };
        assert!(
            contains(win, &ver),
            "槽 12 体应含 mov edx,0x6f986768（zlib 版本串）"
        );
        // init 薄壳调用点（E-0092 §5 在档 0x6f2f3405）：call rel32 → FUN_6f887640。
        let call = pe
            .read(rva(SLOT12_INIT_CALL_SITE), 5)
            .expect("读 init 调用点");
        assert_eq!(call[0], 0xe8, "init 调用点应为 call rel32");
        let rel = i32::from_le_bytes([call[1], call[2], call[3], call[4]]);
        assert_eq!(
            (SLOT12_INIT_CALL_SITE as i64 + 5 + rel as i64) as u32,
            FN_SESSION_SHELL_INFLATE,
            "init 薄壳调用应指向 FUN_6f887640"
        );
        // 步进/后件调用（E-0076 raw 伪码两件；本刀登记地址活档直锚）。
        let targets = call_targets(win, body);
        assert!(
            targets.iter().any(|&(_, t)| t == FN_READ_SESSION_STEP),
            "槽 12 体应含 call FUN_6f887140（读会话步进）"
        );
        assert!(
            targets.iter().any(|&(_, t)| t == FN_READ_SESSION_STEP_POST),
            "槽 12 体应含 call FUN_6f887660（步进后件）"
        );
        // 步进体起点（序言 55 8b ec = 函数起点实证）；后件 8b d1 薄壳形。
        assert_eq!(
            pe.read(rva(FN_READ_SESSION_STEP), 3).expect("读步进体序言"),
            &[0x55, 0x8b, 0xec],
            "FUN_6f887140 应为函数起点"
        );
        assert_eq!(
            pe.read(rva(FN_READ_SESSION_STEP_POST), 2)
                .expect("读后件首字节"),
            &[0x8b, 0xd1],
            "FUN_6f887660 应为 mov edx,ecx 薄壳形"
        );
    });
}

// ---------------------------------------------------------------------------
// 读会话对象组装（槽 12 填充式 + 成功判据，E-0076 raw）
// ---------------------------------------------------------------------------

#[test]
fn session_fill_shape_and_step_criterion() {
    // 双会话回调对同形：会话头基相对 +0x20/+0x24（E-0076 raw 两体落位互证）。
    assert_eq!(
        SESSION1_CALLBACKS[0] - SESSION1_HEADER_OFF,
        ZSTREAM_ZALLOC_OFF as u32,
        "会话①回调对 = 头+zalloc 槽"
    );
    assert_eq!(
        SESSION1_CALLBACKS[1] - SESSION1_HEADER_OFF,
        ZSTREAM_ZFREE_OFF as u32,
        "会话①回调对 = 头+zfree 槽"
    );
    assert_eq!(
        SESSION2_CALLBACKS[0] - SESSION2_HEADER_OFF,
        ZSTREAM_ZALLOC_OFF as u32,
        "会话②回调对 = 头+zalloc 槽"
    );
    assert_eq!(
        SESSION2_CALLBACKS[1] - SESSION2_HEADER_OFF,
        ZSTREAM_ZFREE_OFF as u32,
        "会话②回调对 = 头+zfree 槽"
    );
    // 填充式相对布局自洽（E-0076 raw：{+0=入,+4=入长,+8=0,+0xc=出,+0x10=出长,+0x14=0}）。
    assert_eq!(ZSTREAM_NEXT_IN_OFF, 0x00);
    assert_eq!(ZSTREAM_AVAIL_IN_OFF, 0x04);
    assert_eq!(ZSTREAM_TOTAL_IN_OFF, 0x08);
    assert_eq!(ZSTREAM_NEXT_OUT_OFF, 0x0c);
    assert_eq!(ZSTREAM_AVAIL_OUT_OFF, 0x10);
    assert_eq!(ZSTREAM_TOTAL_OUT_OFF, 0x14);

    // open(出长, 入长)：懒旗置位 + avail 填充（地址对由切片承担）。
    let s = ReadSession::open(0x1234, 0x5678);
    assert!(s.opened, "懒旗 +0x74 置位");
    assert_eq!(s.avail_in, 0x5678, "头+0x04 ← param_4");
    assert_eq!(s.total_in, 0, "头+0x08 每次槽调用清零");
    assert_eq!(s.avail_out, 0x1234, "头+0x10 ← param_2");
    assert_eq!(s.total_out, 0, "头+0x14 每次槽调用清零");

    // 成功判据（槽 12 raw 原式）：step 返 0 且 total_out == avail_out。
    let mut s = ReadSession::open(100, 50);
    s.total_out = 100;
    assert!(s.step_success(0), "返 0 且满额解压=成功");
    s.total_out = 99;
    assert!(
        !s.step_success(0),
        "total_out != avail_out=失败（槽 12 返 0 口径）"
    );
    s.total_out = 100;
    assert!(!s.step_success(-5), "step 返非 0=失败");
    assert!(
        !ReadSession::open(10, 4).step_success(0),
        "total_out 未回填=失败"
    );
}

// ---------------------------------------------------------------------------
// 写读回环（合成档）：写侧产品面构造 → 读侧块流镜像
// ---------------------------------------------------------------------------

/// 既有写侧产品面合成块流（kind=载荷长口径 ≤0xFFFF——>0xFFFF 读侧无法恢复，未决③）。
fn build_archive(payloads: &[&[u8]], seq0: u16) -> (Vec<u8>, Vec<ChunkHeader>, FileOffsetCursor) {
    let mut buf = Vec::new();
    let mut cur = FileOffsetCursor::new();
    let mut headers = Vec::new();
    let mut seq = seq0;
    for p in payloads {
        assert!(p.len() <= 0xFFFF, "合成载荷须 ≤0xFFFF（详情档未决③）");
        // 双校验两次独立调用形态（可不等，E-0080 raw v6/v7 分立；被哈希域未证=合成值）。
        let h =
            ChunkHeader::with_folds(p.len() as u16, seq, crc32(p), crc32_update(0xdead_beef, p));
        buf.extend_from_slice(&h.encode());
        cur.advance(CHUNK_HEADER_LEN as u32);
        buf.extend_from_slice(p);
        cur.advance(p.len() as u32);
        headers.push(h);
        seq = seq.wrapping_add(1);
    }
    (buf, headers, cur)
}

fn det_bytes(n: usize, seed: u8) -> Vec<u8> {
    (0..n).map(|i| (i as u8).wrapping_add(seed)).collect()
}

#[test]
fn chunk_stream_write_read_roundtrip() {
    // 尺寸谱：空/1B/7B/255B/4096B/65535B；序号含 0xFFFE→0xFFFF→0x0000 回绕段
    // （E-0092 §5：+0x54 单调计数、回绕合法）。
    let payloads = [
        Vec::new(),
        det_bytes(1, 0),
        det_bytes(7, 7),
        det_bytes(255, 42),
        det_bytes(4096, 1),
        det_bytes(65535, 0xff),
    ];
    let refs: Vec<&[u8]> = payloads.iter().map(|v| v.as_slice()).collect();
    let (buf, headers, cur) = build_archive(&refs, 0xFFFE);
    assert_eq!(headers.len(), 6);
    // 写侧序号含回绕段。
    assert_eq!(headers[0].seq, 0xFFFE);
    assert_eq!(headers[1].seq, 0xFFFF);
    assert_eq!(headers[2].seq, 0x0000, "u16 回绕合法步进");

    // 读侧块流镜像：逐块头全等、载荷逐字节对合。
    let mut stream = ChunkStream::new(&buf);
    let mut got_headers = Vec::new();
    let mut joined = Vec::new();
    while let Some((hdr, payload)) = stream.next_chunk().expect("块流解析") {
        got_headers.push(hdr);
        joined.extend_from_slice(payload);
    }
    assert_eq!(got_headers, headers, "块头逐字段全等（校验对回显）");
    let whole: Vec<u8> = payloads.concat();
    assert_eq!(joined, whole, "载荷拼接逐字节对合");
    // 读侧末偏移 == 写侧游标终值（+0x210/+0x214 64 位镜像，E-0092 §3）。
    assert_eq!(stream.offset(), (cur.lo as u64) | ((cur.hi as u64) << 32));
    assert_eq!(stream.offset(), buf.len() as u64, "8*n + Σlen 全账闭合");
    // 档尾再取 → None。
    assert!(stream.at_end());
    assert!(stream.next_chunk().expect("档尾").is_none());
}

#[test]
fn chunk_stream_error_paths() {
    // 截断头：7B（<8B 块头）。
    let mut stream = ChunkStream::new(&[0u8; 7]);
    assert_eq!(
        stream.next_chunk(),
        Err(SaveReadError::TruncatedHeader { at: 0 }),
        "块头 8B 不完整定界"
    );
    // 截断载荷：头声明 kind=16，档内只剩 3B。
    let h = ChunkHeader::with_folds(16, 1, 0, 0);
    let mut truncated = h.encode().to_vec();
    truncated.extend_from_slice(&[1, 2, 3]);
    let mut stream = ChunkStream::new(&truncated);
    assert_eq!(
        stream.next_chunk(),
        Err(SaveReadError::TruncatedPayload { at: 0, kind: 16 }),
        "kind 声明载荷越档尾"
    );
    // 空档：合法空流（无块）。
    let mut stream = ChunkStream::new(&[]);
    assert!(stream.next_chunk().expect("空档").is_none());
}

#[test]
fn seq_continuity_monotonic_wrap_and_gap() {
    // 单调 +1 与 u16 回绕（E-0092 §5）。
    assert!(seq_step_ok(0, 1));
    assert!(seq_step_ok(0xFFFE, 0xFFFF));
    assert!(
        seq_step_ok(0xFFFF, 0x0000),
        "回绕=合法步进（+0x58 旗标口径）"
    );
    assert!(!seq_step_ok(5, 7), "跳变=断链");
    assert!(!seq_step_ok(7, 7), "停滞=断链");

    // 回绕段整档经块流读取通过（块级；装配级 SeqGap 断言见 inflate_error_paths）。
    let payloads = [det_bytes(16, 0), det_bytes(16, 1), det_bytes(16, 2)];
    let refs: Vec<&[u8]> = payloads.iter().map(|v| v.as_slice()).collect();
    let (buf, headers, _) = build_archive(&refs, 0xFFFE);
    let mut stream = ChunkStream::new(&buf);
    let mut walked = Vec::new();
    while let Some((hdr, _)) = stream.next_chunk().expect("回绕段块流") {
        walked.push(hdr.seq);
    }
    assert_eq!(walked, [0xFFFE, 0xFFFF, 0x0000]);
    assert_eq!(walked.len(), headers.len());
}

// ---------------------------------------------------------------------------
// zlib 展开路径（合成 RFC1950 stored 流——展开层单测，非真档）
// ---------------------------------------------------------------------------

/// RFC1950 adler32（流尾 4B 大端校验；测试侧按 RFC 构造，与 mpq::inflate 私有实现互证）。
fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in data {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

/// 合成 zlib 流：2B 头（CM=8/CINFO=7，FCHECK 合法）+ RFC1951 stored 块 + adler32 尾。
fn stored_zlib_stream(data: &[u8]) -> Vec<u8> {
    let mut z = vec![0x78, 0x9c];
    if data.is_empty() {
        // BFINAL=1,BTYPE=00 + LEN=0/NLEN=0xFFFF。
        z.extend_from_slice(&[0x01, 0x00, 0x00, 0xff, 0xff]);
    } else {
        // ≤65535 分片 stored 块，末片 BFINAL=1。
        let mut emitted = 0usize;
        while emitted < data.len() {
            let take = (data.len() - emitted).min(65535);
            let final_block = emitted + take == data.len();
            z.push(if final_block { 0x01 } else { 0x00 });
            z.extend_from_slice(&(take as u16).to_le_bytes());
            z.extend_from_slice(&(!(take as u16)).to_le_bytes());
            z.extend_from_slice(&data[emitted..emitted + take]);
            emitted += take;
        }
    }
    z.extend_from_slice(&adler32(data).to_be_bytes());
    z
}

#[test]
fn inflate_path_stored_stream_roundtrip() {
    // 原文 5000B → zlib stored 流（5 块内）→ 跨 3 个存档块头分片 → 读侧拼回展开。
    let original = det_bytes(5000, 0x5a);
    let zlib = stored_zlib_stream(&original);
    assert!(zlib.len() > original.len(), "stored 流含头部/块头/尾账");
    // 跨块分片（每片 ≤0xFFFF；kind=载荷长口径）。
    let mut pieces: Vec<Vec<u8>> = Vec::new();
    let mut off = 0usize;
    while off < zlib.len() {
        // clamp 上下界恒有 min(1) ≤ max(0xFFFF)，不 panic。
        let take = ((zlib.len() - off) / 2).clamp(1, 0xFFFF);
        pieces.push(zlib[off..off + take].to_vec());
        off += take;
    }
    let refs: Vec<&[u8]> = pieces.iter().map(|v| v.as_slice()).collect();
    let (buf, headers, _cur) = build_archive(&refs, 100);
    assert!(headers.len() >= 2, "应跨多个存档块");

    let read: SaveArchiveRead = read_save_archive(&buf, original.len()).expect("读侧装配");
    assert_eq!(read.inflated, original, "zlib 展开逐字节还原");
    assert_eq!(read.blocks, headers, "块头回显");
    assert_eq!(read.payload_total, zlib.len(), "载荷总长=压缩流长");
    // 会话对象组装终态（槽 12 填充式 + 步进成功回填）。
    assert!(read.session.opened);
    assert_eq!(
        read.session.avail_in,
        zlib.len() as u32,
        "avail_in ← param_4 语义"
    );
    assert_eq!(
        read.session.avail_out,
        original.len() as u32,
        "avail_out ← param_2 语义"
    );
    assert_eq!(read.session.total_in, zlib.len() as u32);
    assert_eq!(
        read.session.total_out,
        original.len() as u32,
        "total_out 满额回填"
    );
    assert!(
        read.session.step_success(0),
        "槽 12 成功判据（返 0 且满额）"
    );
}

#[test]
fn inflate_error_paths() {
    let original = det_bytes(200, 0x11);
    let zlib = stored_zlib_stream(&original);
    // 空档：无块 → 空 zlib 流 → 产品线最小长度门。
    assert_eq!(
        read_save_archive(&[], original.len()),
        Err(SaveReadError::Inflate("zlib 流不足最小长度".into())),
        "空档=Inflate（zlib_decompress 产品线回传）"
    );
    // adler32 污染一位 → 校验失败。
    let mut bad = zlib.clone();
    let last = bad.len() - 1;
    bad[last] ^= 0x01;
    let refs_bad: Vec<&[u8]> = vec![&bad];
    let (buf, _, _) = build_archive(&refs_bad, 1);
    assert!(
        matches!(
            read_save_archive(&buf, original.len()),
            Err(SaveReadError::Inflate(msg)) if msg.contains("adler32"),
        ),
        "adler32 校验失败应回传"
    );
    // 期望长错值 → Z_FINISH 长度等式失败。
    let refs_ok: Vec<&[u8]> = vec![&zlib];
    let (buf2, _, _) = build_archive(&refs_ok, 1);
    assert!(
        matches!(
            read_save_archive(&buf2, original.len() + 1),
            Err(SaveReadError::Inflate(msg)) if msg.contains("≠"),
        ),
        "长度等式失败应回传"
    );
    // 序号跳变 → SeqGap（E-0092 §5 单调校验）。两块分片，改第二块序号低字节。
    let pieces2: Vec<&[u8]> = vec![&zlib[..100], &zlib[100..]];
    let (buf3, _, _) = build_archive(&pieces2, 5);
    let mut gapped = buf3.clone();
    let second_hdr = CHUNK_HEADER_LEN + 100;
    assert_eq!(
        gapped[second_hdr + 2],
        6,
        "第二块序号应为 5+1=6（LE 低字节）"
    );
    gapped[second_hdr + 2] = 9;
    assert_eq!(
        read_save_archive(&gapped, original.len()),
        Err(SaveReadError::SeqGap {
            expected: 6,
            got: 9,
        }),
        "序号跳变应报 SeqGap"
    );
}
