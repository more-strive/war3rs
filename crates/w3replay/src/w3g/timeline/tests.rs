//! 时间线走读测试：合成 ReplayData 锁 + 真语料冒烟（testdata/replays
//! 入库局 + 本机 Logs/09Game 目录在场则扩面）。命令块是包络级断言——
//! 动作负载长度推断表属后续刀，未知 id/布局漂移在真语料上立刻炸出。
//! 真语料缺失时相关测试跳过（testdata 不入库——仓内惯例）。

use std::{fs, io::Write as _, path::PathBuf};

use super::super::tests::startup_stream;
use super::{parse_timeline, CommandBlock};
use crate::w3g::walk_actions;
use crate::w3g::{W3gError, MAGIC};

/// v1 头 + n 个独立 zlib 压缩块（解压后按序拼接为连续流）
fn wrap_w3g(chunks: &[&[u8]]) -> Vec<u8> {
    let mut f = Vec::new();
    f.extend_from_slice(MAGIC);
    f.extend_from_slice(&0x44u32.to_le_bytes()); // header_size
    f.extend_from_slice(&0u32.to_le_bytes()); // 压缩总长（不消费）
    f.extend_from_slice(&1u32.to_le_bytes()); // 头版本
    f.extend_from_slice(&0u32.to_le_bytes()); // 解压总长（不消费）
    f.extend_from_slice(&(chunks.len() as u32).to_le_bytes()); // 压缩块数
    f.extend_from_slice(b"W3XP");
    f.extend_from_slice(&26u32.to_le_bytes());
    f.extend_from_slice(&6052u16.to_le_bytes());
    f.extend_from_slice(&0x8000u16.to_le_bytes());
    f.extend_from_slice(&12345u32.to_le_bytes());
    f.extend_from_slice(&0u32.to_le_bytes());
    debug_assert_eq!(f.len(), 0x44);
    for ch in chunks {
        let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(ch).expect("zlib 编码");
        let comp = enc.finish().expect("zlib 收尾");
        f.extend_from_slice(&(comp.len() as u16).to_le_bytes());
        f.extend_from_slice(&(ch.len() as u16).to_le_bytes());
        f.extend_from_slice(&0u32.to_le_bytes()); // 块校验（不消费）
        f.extend_from_slice(&comp);
    }
    f
}

/// TimeSlot（0x1F）：u16 时间增量 + 命令块 (玩家, 动作字节) 串
fn timeslot(inc: u16, blocks: &[(u8, &[u8])]) -> Vec<u8> {
    let mut body = inc.to_le_bytes().to_vec();
    for &(p, actions) in blocks {
        body.push(p);
        body.extend_from_slice(&(actions.len() as u16).to_le_bytes());
        body.extend_from_slice(actions);
    }
    let mut r = vec![0x1F];
    r.extend_from_slice(&(body.len() as u16).to_le_bytes());
    r.extend_from_slice(&body);
    r
}

/// Chat（0x20）：{u8 玩家, u16 长} + 载荷 {5B 前缀 20 01 00 00 00, cstr 文本}
fn chat(player: u8, text: &str) -> Vec<u8> {
    let mut body = vec![0x20, 0x01, 0x00, 0x00, 0x00];
    body.extend_from_slice(text.as_bytes());
    body.push(0);
    let mut r = vec![0x20, player];
    r.extend_from_slice(&(body.len() as u16).to_le_bytes());
    r.extend_from_slice(&body);
    r
}

/// LeaveGame（0x17）：定长 14 字节（真语料实证帧，字段语义不解析）
fn leave() -> Vec<u8> {
    let mut r = vec![0x17];
    r.extend_from_slice(&[1, 0, 0, 0, 5, 7, 0, 0, 0, 1, 0, 0, 0]);
    r
}

/// Checksum（0x22）：u8 恒 4 + u32 校验——长度字段是 u8（真语料实证）
fn checksum() -> Vec<u8> {
    let mut r = vec![0x22, 0x04];
    r.extend_from_slice(&0xABCD_EF01u32.to_le_bytes());
    r
}

/// 0x1A/0x1B/0x1C 尾记录：id + u32，定长无长度前缀（真语料实证）
fn tail(id: u8) -> Vec<u8> {
    let mut r = vec![id];
    r.extend_from_slice(&1u32.to_le_bytes());
    r
}

#[test]
fn minimal_timeline_roundtrip() {
    let mut stream = startup_stream(&["Blue"], 1, 0xCAFE_F00D);
    stream.extend(tail(0x1A));
    stream.extend(tail(0x1B));
    stream.extend(tail(0x1C));
    stream.extend(timeslot(100, &[(1, b"\x10\x01"), (2, b""), (1, b"\x03")]));
    stream.extend(chat(1, "gl hf"));
    stream.extend(leave());
    stream.extend(checksum());
    stream.extend(timeslot(50, &[(1, b"\x00")]));
    stream.extend(vec![0u8; 32]); // 零垫尾（真语料实证形态）
    let t = parse_timeline(&wrap_w3g(&[&stream])).expect("合成时间线应解析");
    assert_eq!(t.seed.seed, 0xCAFE_F00D);
    assert_eq!(t.end_ms, 150);
    assert_eq!(
        t.commands,
        vec![
            CommandBlock {
                ms: 100,
                player: 1,
                action_len: 2
            },
            CommandBlock {
                ms: 100,
                player: 2,
                action_len: 0
            },
            CommandBlock {
                ms: 100,
                player: 1,
                action_len: 1
            },
            CommandBlock {
                ms: 150,
                player: 1,
                action_len: 1
            },
        ]
    );
    assert_eq!(t.chat.len(), 1);
    assert_eq!((t.chat[0].player, t.chat[0].text.as_str()), (1, "gl hf"));
    assert_eq!((t.leave_count, t.checksum_count, t.tail_count), (1, 1, 3));
}

/// 命令流与压缩块边界无关：任意切点两块拼接 ≡ 单块
#[test]
fn block_boundary_irrelevant() {
    let mut stream = startup_stream(&["Blue"], 1, 7);
    stream.extend(timeslot(10, &[(1, b"\x10\x01\x02"), (2, b"\x11")]));
    stream.extend(chat(2, "gg"));
    let whole = parse_timeline(&wrap_w3g(&[&stream])).expect("整流应解析");
    let at = stream.len() - 5; // 切在命令流尾部深处
    let split = parse_timeline(&wrap_w3g(&[&stream[..at], &stream[at..]])).expect("切块应解析");
    assert_eq!(whole, split);
}

#[test]
fn unknown_record_rejected() {
    let mut stream = startup_stream(&[], 0, 1);
    stream.extend([0x99, 0x00, 0x00]); // 未知 id，自述长 0
    assert_eq!(
        parse_timeline(&wrap_w3g(&[&stream])),
        Err(W3gError::UnknownRecord(0x99))
    );
}

#[test]
fn truncated_replay_data_rejected() {
    let mut stream = startup_stream(&[], 0, 1);
    stream.extend([0x1F, 0x10, 0x00]); // 自述 16 字节负载，一个都没有
    assert!(matches!(
        parse_timeline(&wrap_w3g(&[&stream])),
        Err(W3gError::Truncated(_))
    ));
}

#[test]
fn empty_timeslot_rejected() {
    let mut stream = startup_stream(&[], 0, 1);
    stream.extend([0x1F, 0x01, 0x00]); // n=1：装不下时间增量
    assert_eq!(
        parse_timeline(&wrap_w3g(&[&stream])),
        Err(W3gError::Malformed("TimeSlot 长度小于 2"))
    );
}

/// 命令块长越出所在 TimeSlot → Malformed（不自限即布局漂移）
#[test]
fn command_len_overflow_rejected() {
    let mut stream = startup_stream(&[], 0, 1);
    // TimeSlot n=6（增量 2 + 命令块头 3 + 1 字节），块却自述 9 字节
    stream.extend([0x1F, 0x06, 0x00, 0x01, 0x00, 0x01, 0x09, 0x00, 0x10]);
    assert_eq!(
        parse_timeline(&wrap_w3g(&[&stream])),
        Err(W3gError::Malformed("命令块长越出 TimeSlot"))
    );
}

/// 真语料冒烟：入库 testdata/replays（Logs 局 + 09Game 匹配局两源）+
/// 本机 Logs/09Game/replay 根（在场则扩面）。包络形状断言——玩家槽/
/// 时刻/块长的任何布局漂移在此按局点名
#[test]
fn real_corpus_smoke() {
    let mut paths: Vec<PathBuf> = Vec::new();
    let push_dir = |dir: &str, paths: &mut Vec<PathBuf>| {
        if let Ok(rd) = fs::read_dir(dir) {
            for e in rd.flatten() {
                if e.path()
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("w3g"))
                {
                    paths.push(e.path());
                }
            }
        }
    };
    push_dir(
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/replays"),
        &mut paths,
    );
    // 本机原版语料（他机缺席则跳过——入库局保底）
    push_dir("D:/Game/Warcraft III-1.26/Logs", &mut paths);
    push_dir("D:/Game/Warcraft III-1.26/replay/09Game", &mut paths);
    push_dir("D:/Game/Warcraft III-1.26/replay", &mut paths);
    if paths.is_empty() {
        eprintln!("真语料缺席（testdata/replays 与本机目录均不在）——整组跳过");
        return;
    }

    let mut parsed = 0usize;
    for p in &paths {
        let bytes = fs::read(p).unwrap_or_else(|e| panic!("{} 读取失败：{e}", p.display()));
        if bytes.is_empty() {
            eprintln!(
                "{}：空文件（平台残片），跳过",
                p.file_name().unwrap().to_string_lossy()
            );
            continue;
        }
        // 平台存根（块 0 全零、无启动记录）：启动段走读在房主
        // PlayerRecord 处拒收——按存根跳过，其余错误照旧炸出
        let t = match parse_timeline(&bytes) {
            Ok(t) => t,
            Err(W3gError::Malformed("PlayerRecord 附加数据长度非 1/8")) => {
                eprintln!(
                    "{}：平台存根（全零块 0），跳过",
                    p.file_name().unwrap().to_string_lossy()
                );
                continue;
            }
            Err(e) => panic!("{} 解析失败：{e:?}", p.display()),
        };
        let name = p.file_name().unwrap().to_string_lossy();
        assert!(t.end_ms > 0, "{name}：时长为零");
        assert!(!t.commands.is_empty(), "{name}：无命令块");
        // 注：平台局可无 LeaveGame（零垫尾直接收尾）——031223 实证
        for c in &t.commands {
            assert!(
                c.player <= 0x1F,
                "{name}：玩家槽 {} 越界（布局漂移）",
                c.player
            );
            assert!(
                c.action_len <= 1024,
                "{name}：命令块长 {} 异常",
                c.action_len
            );
        }
        for w in t.commands.windows(2) {
            assert!(
                w[0].ms <= w[1].ms,
                "{name}：时刻回退（{}→{}）",
                w[0].ms,
                w[1].ms
            );
        }
        parsed += 1;
        eprintln!(
            "{name}：{}ms，{} 命令块，{} 聊天，{} 离场，{} 校验，{} 尾记录，种子 {:#x}",
            t.end_ms,
            t.commands.len(),
            t.chat.len(),
            t.leave_count,
            t.checksum_count,
            t.tail_count,
            t.seed.seed
        );
    }
    assert!(parsed >= 2, "至少两局真语料应参与冒烟，实际 {parsed}");
}

/// 平台存根（块 0 全零、无启动记录）——真图拒收路径：宁可报错不硬解
#[test]
fn platform_stub_rejected() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/replays-stub");
    let mut seen = 0;
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            if e.path()
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("w3g"))
            {
                let bytes = fs::read(e.path()).expect("存根读取");
                assert!(
                    parse_timeline(&bytes).is_err(),
                    "{}：全零块 0 的平台存根应拒收",
                    e.path().display()
                );
                seen += 1;
            }
        }
    }
    if seen == 0 {
        eprintln!("存根语料缺席（testdata/replays-stub）——跳过");
    }
}

/// TimeSlot 自述段长越出解压流（第一百零五刀，fuzz 真语料深跑实抓：
/// seed=0x5733475e5a148908 iter=1066）：末块动作长恰好排满越界段时，
/// 循环在流外正常退出、`walk_stream` 曾 Ok 带回越界 span——`walk_actions`
/// 切片即 panic。修复 = 段端钳在流内（与 Chat 分支同款校验），双入口皆 Err
#[test]
fn timeslot_span_beyond_stream_rejected() {
    let mut stream = startup_stream(&["Blue"], 1, 7);
    // 0x1F + n=48（段载荷 = inc 2B + 命令块区 46B，端点在流外 43B）；
    // 末块 (玩家 1, 动作长 43) 恰好排满段——流在动作长字段后截断、零动作字节
    stream.push(0x1F);
    stream.extend(48u16.to_le_bytes()); // n
    stream.extend(0u16.to_le_bytes()); // 时间增量
    stream.push(1); // 玩家
    stream.extend(43u16.to_le_bytes()); // 动作长 = n-5，排满越界段
    let f = wrap_w3g(&[&stream]);
    assert_eq!(
        parse_timeline(&f),
        Err(W3gError::Malformed("TimeSlot 段越出解压流"))
    );
    // 动作面同锁：修复前这里 panic（span 越出解压流切片）
    assert!(matches!(
        walk_actions(&f),
        Err(W3gError::Malformed("TimeSlot 段越出解压流"))
    ));
}
