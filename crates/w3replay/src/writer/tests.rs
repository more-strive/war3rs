//! 写域端到端：落盘往返、「没有 End 不得落盘」的门、finish 幂等。

use crate::model::{Record, ReplayError};
use crate::testkit::scripted_match;
use crate::{Replay, ReplayHeader, ReplayWriter};

#[test]
fn incomplete_replay_refuses_to_save() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("w3replay-incomplete-{}.w3r", std::process::id()));
    let mut r = scripted_match(20, 20);
    r.records.retain(|x| !matches!(x, Record::End { .. }));
    match r.save(&path) {
        Err(ReplayError::MissingEnd) => {}
        other => panic!("没有 End 的录像不得落盘，实际 {other:?}"),
    }
    assert!(!path.exists(), "失败时不该留下半个文件");
}

#[test]
fn save_then_open_roundtrip_on_disk() {
    let dir = std::env::temp_dir();
    let path = dir.join(format!("w3replay-ok-{}.w3r", std::process::id()));
    let r = scripted_match(300, 20);
    r.save(&path).unwrap();
    let back = Replay::open(&path).unwrap();
    assert_eq!(back, r);
    assert!(back.play().is_ok());
    let size = std::fs::metadata(&path).unwrap().len();
    std::fs::remove_file(&path).ok();
    // 300 tick / 30 条命令 / 15 个检查点的文件应远小于 4 KiB
    assert!(size < 4096, "录像体积异常：{size} 字节");
}

/// 流式写入器收尾幂等：finish 两次不重复写 End/页脚（`finished` 门此前无测试）
#[test]
fn finish_is_idempotent() {
    let r = scripted_match(20, 20);
    let header = ReplayHeader {
        tick_rate: r.tick_rate,
        hash_every: r.hash_every,
        setup: r.setup,
        start_hash: r.start_hash,
        slots: r.slots.clone(),
    };
    let mut w = ReplayWriter::new(Vec::new(), &header).unwrap();
    w.finish(20, Some(0), 42).unwrap();
    let len_once = w.out.len();
    w.finish(20, None, 42).unwrap();
    assert_eq!(w.out.len(), len_once, "二次 finish 不得再写字节");
}
