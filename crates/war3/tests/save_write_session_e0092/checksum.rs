//! E-0092 增补结论②：写入端必须分别校验清零双槽的块头与完整载荷。

use super::{game_dll, hex, sha256, PeImage};
use war3::save::{
    self, ChunkHeader, ChunkStream, SavegameContent, WriteSession, WriteSessionError,
};

#[test]
fn evidence_inputs_and_hash_domain_live() {
    for (input, expected) in [
        (
            include_str!("../../../../evidence/summaries/e0092-open-ev.txt"),
            "d461898f23ff1246fab36c9921c2955c1624da28573b3b6e45b7d2fb7f686744",
        ),
        (
            include_str!("../../../../evidence/raw/out-20261110141015-e80a-session-aklk.json"),
            "a651b3f00eee74f98812c7a761cb1f5d0b071a61e2d71040215f460a683a37ec",
        ),
    ] {
        assert_eq!(
            hex(&sha256(input.replace("\r\n", "\n").as_bytes())),
            expected
        );
    }

    let data = game_dll();
    let pe = PeImage::parse(&data).unwrap();
    // probe_e0092_open_ev.py S2 已登记的两域调用、载荷实参与折叠回写站。
    for (va, bytes) in [
        (0x6f2f_2b00, &b"\xe8\xbb\xf4\xff\xff"[..]),
        (0x6f2f_2b05, &b"\x8b\x53\x0c"[..]),
        (0x6f2f_2b08, &b"\x8d\x4b\x10"[..]),
        (0x6f2f_2b0d, &b"\xe8\xae\xf4\xff\xff"[..]),
        (0x6f2f_2b1d, &b"\x66\x89\x4a\x04"[..]),
        (0x6f2f_2b2a, &b"\x66\x89\x4a\x06"[..]),
    ] {
        assert_eq!(
            pe.read(pe.va_to_rva(va).unwrap(), bytes.len()).unwrap(),
            bytes
        );
    }
}

#[test]
fn checksum_vectors_match_independent_zlib_results() {
    // 由 Python 标准库 zlib.crc32(pack('<HHI', len & 0xffff, seq, 0))
    // 与 zlib.crc32(payload) 独立计算，再 (crc ^ (crc >> 16)) & 0xffff。
    let cases = [
        (1, vec![], [0xa2b2, 0x0000]),
        (2, b"a".to_vec(), [0x9abc, 0x56f4]),
        (0xabcd, b"abc".to_vec(), [0x3a4b, 0x74e6]),
        (0xffff, b"123456789".to_vec(), [0xfccf, 0xf2d2]),
        (0, (0..=255).collect(), [0x1788, 0xa576]),
        (1, vec![0xa5; 65535], [0x5a19, 0xf97e]),
        (2, vec![0xa5; 65536], [0x5688, 0x899e]),
    ];
    for (seq, payload, checksum) in cases {
        let header = ChunkHeader::for_payload(&payload, seq);
        assert_eq!(header.kind, payload.len() as u16);
        assert_eq!(header.seq, seq);
        assert_eq!(
            header.checksum,
            checksum,
            "seq={seq}, len={}",
            payload.len()
        );
        let encoded = header.encode();
        assert_eq!(&encoded[4..6], &checksum[0].to_le_bytes());
        assert_eq!(&encoded[6..8], &checksum[1].to_le_bytes());
    }
}

#[test]
fn header_domain_depends_on_length_and_sequence_only() {
    let a = ChunkHeader::for_payload(b"abc", 7);
    let b = ChunkHeader::for_payload(b"xyz", 7);
    let c = ChunkHeader::for_payload(b"abc", 8);
    assert_eq!(a.checksum[0], b.checksum[0], "双槽均须清零参与首域");
    assert_ne!(a.checksum[1], b.checksum[1]);
    assert_ne!(a.checksum[0], c.checksum[0]);
    assert_eq!(a.checksum[1], c.checksum[1]);
}

#[test]
fn session_checksums_and_relays_full_oversized_payload() {
    let mut session = WriteSession::open();
    for (seq, len, checksum) in [(1, 65535, [0x5a19, 0xf97e]), (2, 65536, [0x5688, 0x899e])] {
        let payload = vec![0xa5; len];
        let offset = session.archive_bytes().len();
        let (header, header_op, payload_op) = session.write_chunk(&payload).unwrap();
        assert_eq!(header.seq, seq);
        assert_eq!(header.kind, len as u16);
        assert_eq!(header.checksum, checksum);
        assert_eq!((header_op.offset, header_op.len), (offset as u64, 8));
        assert_eq!(
            (payload_op.offset, payload_op.len),
            ((offset + 8) as u64, len as u32)
        );
        assert_eq!(
            &session.archive_bytes()[offset..offset + 8],
            &header.encode()
        );
        assert_eq!(&session.archive_bytes()[offset + 8..], &payload);
    }
    assert_eq!(session.block_count, 2);
    assert_eq!(session.last_payload_len, 65536);
    assert_eq!(session.cursor.lo as usize, 16 + 65535 + 65536);
}

#[test]
fn closed_session_rejects_without_mutating_write_state() {
    let mut session = WriteSession::open();
    session.write_chunk(b"abc").unwrap();
    session.snapshot_rollback();
    session.fail_block();
    let before = (
        session.seq_state(),
        session.cursor,
        session.block_count,
        session.last_payload_len,
        session.rollback_copy,
        session.ops.clone(),
        session.dispatches.clone(),
        session.archive.clone(),
    );
    for payload in [&b""[..], &b"rejected"[..]] {
        assert_eq!(
            session.write_chunk(payload),
            Err(WriteSessionError::SessionClosed)
        );
    }
    assert_eq!(
        before,
        (
            session.seq_state(),
            session.cursor,
            session.block_count,
            session.last_payload_len,
            session.rollback_copy,
            session.ops.clone(),
            session.dispatches.clone(),
            session.archive.clone(),
        )
    );
    assert!(!session.gate_active && session.close_flag && !session.ctx_bound);
}

// 测试参考使用逐位算法，独立于产品 CRC_TABLE 表驱动实现。
fn folded_reference_crc(bytes: &[u8]) -> u16 {
    let mut crc = u32::MAX;
    for &byte in bytes {
        crc ^= byte as u32;
        for _ in 0..8 {
            crc = (crc >> 1) ^ if crc & 1 != 0 { 0xedb8_8320 } else { 0 };
        }
    }
    crc = !crc;
    (crc ^ (crc >> 16)) as u16
}

#[test]
fn savegame_entry_writes_both_domains_across_chunk_boundary() {
    let mut content = SavegameContent::default();
    content.map.map_name = vec![b'x'; 70000];
    let wire = save::encode_savegame(&content);
    let session = save::write_savegame(&content);
    assert_eq!(session.block_count, 2);
    let mut stream = ChunkStream::new(session.archive_bytes());
    let mut count = 0;
    while let Some((header, payload)) = stream.next_chunk().unwrap() {
        count += 1;
        assert_eq!(header.seq, count);
        assert_eq!(header.kind as usize, payload.len());
        assert!(payload.len() <= save::CHUNK_MAX_PAYLOAD);
        let mut zeroed_header = [0u8; 8];
        zeroed_header[..2].copy_from_slice(&(payload.len() as u16).to_le_bytes());
        zeroed_header[2..4].copy_from_slice(&count.to_le_bytes());
        assert_eq!(
            header.checksum,
            [
                folded_reference_crc(&zeroed_header),
                folded_reference_crc(payload),
            ]
        );
    }
    assert_eq!(count as u32, session.block_count);
    let (_, decoded) = save::read_savegame(session.archive_bytes(), wire.len()).unwrap();
    assert_eq!(decoded, content, "模型容器回环；非原版真档兼容验收");
}
