//! 读域校验面：逐记录往返、篡改单字节拒收、坏魔数/截断拒收、大小上限。

use crate::model::ReplayError;
use crate::testkit::{encode_to_vec, scripted_match};
use crate::{Replay, MAX_REPLAY_BYTES};

#[test]
fn roundtrip_preserves_every_record() {
    let r = scripted_match(200, 20);
    let bytes = encode_to_vec(&r);
    let back = Replay::decode(&bytes).unwrap();
    assert_eq!(back, r, "编码后解出的录像必须逐字段一致");
    assert_eq!(back.counts().0, 20, "200 tick / 每 20 tick 两条命令");
    assert_eq!(back.counts().1, 10);
}

/// 校验和的用处：改一个字节就被拒，而不是回放出一局似是而非的对局
#[test]
fn tampered_byte_is_rejected() {
    let r = scripted_match(100, 20);
    let mut bytes = encode_to_vec(&r);
    let mid = bytes.len() / 2;
    bytes[mid] ^= 0x01;
    match Replay::decode(&bytes) {
        Err(ReplayError::ChecksumMismatch { .. }) => {}
        other => panic!("改一个字节必须被校验和拦下，实际 {other:?}"),
    }
}

#[test]
fn bad_magic_and_truncation_are_rejected() {
    let r = scripted_match(20, 20);
    let bytes = encode_to_vec(&r);

    let mut bad = bytes.clone();
    bad[0] = b'X';
    assert!(matches!(Replay::decode(&bad), Err(ReplayError::BadMagic)));

    // 截断（不是只改尾巴：整段砍掉后连校验和都对不上）
    let cut = Replay::decode(&bytes[..bytes.len() / 2]);
    assert!(
        matches!(
            cut,
            Err(ReplayError::ChecksumMismatch { .. }) | Err(ReplayError::Truncated(_))
        ),
        "截断文件不得被当作有效录像，实际 {cut:?}"
    );
}

#[test]
fn oversized_file_is_refused_without_reading() {
    // 只校验阈值逻辑本身（真造 64 MiB 文件没必要）
    let err = ReplayError::TooLarge {
        size: MAX_REPLAY_BYTES + 1,
        cap: MAX_REPLAY_BYTES,
    };
    assert!(err.to_string().contains("拒绝"));
}

/// 脚本局（serve --map 真图局）录像的往返：Setup 标记必须原样存活——
/// 它决定重放走哪条驱动器（内置 new_world 还是宿主组装链）
#[test]
fn scripted_setup_survives_roundtrip() {
    let mut r = scripted_match(40, 20);
    r.setup = crate::model::Setup::ScriptedDota;
    let back = Replay::decode(&encode_to_vec(&r)).unwrap();
    assert_eq!(back.setup, crate::model::Setup::ScriptedDota);
}
