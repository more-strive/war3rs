//! w3g 对拍测试：合成 v1 录像（w3g 域启动段构造器复用）改造出五形——
//! 自差分 / 载荷篡改钉位 / 单侧多命令 / 玩家缺席 / 种子不可比 / 时刻漂移；
//! 真语料在场即自差分（缺席跳过，real_corpus_actions 同款口径）。

use super::*;
use crate::w3g::tests::startup_stream;
use crate::w3g::MAGIC;
use std::io::Write;

/// 一条技能无参动作（0x10 + 14 字节载荷，长度表定长形）
fn ability(fill: u8) -> Vec<u8> {
    let mut v = vec![0x10];
    v.extend(std::iter::repeat_n(fill, 14));
    v
}

/// 暂停动作（0x01，零载荷）
fn pause() -> Vec<u8> {
    vec![0x01]
}

/// 合成 w3g：启动段 + 单 TimeSlot（承载全部命令块）+ 一条 0x22 校验收尾。
/// 命令块按传入序即全局流序；头/压缩块与 w3g 域合成器同构（v1 头）
fn synth(seed: u32, blocks: &[(u8, Vec<Vec<u8>>)], time_inc: u16) -> Vec<u8> {
    let mut stream = startup_stream(&["Blue", "Red"], 2, seed);
    let body: usize = blocks
        .iter()
        .map(|(_, acts)| 3 + acts.iter().map(Vec::len).sum::<usize>())
        .sum();
    stream.push(0x1F);
    stream.extend_from_slice(&(2 + body as u16).to_le_bytes());
    stream.extend_from_slice(&time_inc.to_le_bytes());
    for (p, acts) in blocks {
        let total: usize = acts.iter().map(Vec::len).sum();
        stream.push(*p);
        stream.extend_from_slice(&(total as u16).to_le_bytes());
        for a in acts {
            stream.extend_from_slice(a);
        }
    }
    stream.extend([0x22, 0x04]);
    stream.extend_from_slice(&0u32.to_le_bytes());

    let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    enc.write_all(&stream).unwrap();
    let comp = enc.finish().unwrap();
    let mut f = Vec::new();
    f.extend_from_slice(MAGIC);
    f.extend_from_slice(&0x44u32.to_le_bytes()); // header_size（v1）
    f.extend_from_slice(&0u32.to_le_bytes()); // 压缩总长（不消费）
    f.extend_from_slice(&1u32.to_le_bytes()); // 头版本 1
    f.extend_from_slice(&(stream.len() as u32).to_le_bytes()); // 解压总长
    f.extend_from_slice(&1u32.to_le_bytes()); // 压缩块数
    f.extend_from_slice(b"W3XP"); // 子头（§2.2）
    f.extend_from_slice(&26u32.to_le_bytes());
    f.extend_from_slice(&6052u16.to_le_bytes());
    f.extend_from_slice(&0x8000u16.to_le_bytes());
    f.extend_from_slice(&12345u32.to_le_bytes());
    f.extend_from_slice(&0u32.to_le_bytes());
    f.extend_from_slice(&(comp.len() as u16).to_le_bytes()); // 首压缩块
    f.extend_from_slice(&(stream.len() as u16).to_le_bytes());
    f.extend_from_slice(&0u32.to_le_bytes());
    f.extend_from_slice(&comp);
    f
}

/// 同字节自差分：逐条一致（解析确定性自证——同链双跑的文件面）
#[test]
fn self_diff_is_identical() {
    let f = synth(
        7,
        &[(2, vec![ability(0xAA), pause()]), (3, vec![ability(0xBB)])],
        100,
    );
    let r = diff_w3g(&f, &f).expect("合成录像应解析");
    assert!(r.identical());
    assert_eq!(r.action_counts, (3, 3));
    assert_eq!(r.end_ms, (100, 100));
    assert!(!r.chat_differs);
}

/// 载荷篡改：首差异钉到全局流序（跨玩家计数）+ 两侧载荷快照
#[test]
fn tampered_payload_pins_first_divergence() {
    let a = synth(
        7,
        &[
            (2, vec![ability(0xAA)]),
            (3, vec![ability(0xBB), ability(0xCC)]),
        ],
        100,
    );
    let b = synth(
        7,
        &[
            (2, vec![ability(0xAA)]),
            (3, vec![ability(0xBB), ability(0xDD)]),
        ],
        100,
    );
    let r = diff_w3g(&a, &b).expect("两侧均应解析");
    assert!(!r.identical());
    let d = r.first_action_diff.expect("应有首差异");
    assert_eq!(d.index, 2, "全局序：0=p2 技能、1=p3 技能、2=被篡改位");
    let (ra, rb) = (d.a.expect("两侧都有"), d.b.expect("两侧都有"));
    assert_eq!((ra.player, ra.id, ra.ms), (3, 0x10, 100));
    assert_eq!(ra.payload, vec![0xCC; 14]);
    assert_eq!(rb.payload, vec![0xDD; 14]);
    assert!(r.players_only_a.is_empty() && r.players_only_b.is_empty());
}

/// 单侧多命令（命令流先尽形）：长侧多出的首条带全侧写、短侧 None
#[test]
fn one_side_extra_action_is_truncation_shape() {
    let a = synth(7, &[(2, vec![ability(0xAA)])], 100);
    let b = synth(7, &[(2, vec![ability(0xAA), pause()])], 100);
    let r = diff_w3g(&a, &b).expect("两侧均应解析");
    assert!(!r.identical());
    let d = r.first_action_diff.expect("长度差即差异");
    assert_eq!(d.index, 1);
    assert!(d.a.is_none(), "A 侧命令流先尽");
    let rb = d.b.expect("B 侧多出暂停");
    assert_eq!((rb.player, rb.id), (2, 0x01));
    assert!(rb.payload.is_empty());
}

/// 一侧整玩家缺席（玩家表漂移形）：独有玩家点名 + 该玩家动作即差异点
#[test]
fn player_missing_on_one_side() {
    let a = synth(7, &[(2, vec![pause()]), (9, vec![pause()])], 100);
    let b = synth(7, &[(2, vec![pause()])], 100);
    let r = diff_w3g(&a, &b).expect("两侧均应解析");
    assert_eq!(r.players_only_a, vec![9], "9 号只在 A 出过动作");
    assert!(r.players_only_b.is_empty());
    assert!(!r.identical());
    let d = r.first_action_diff.clone().expect("玩家 9 的首动作即差异");
    assert_eq!(d.index, 1);
    assert_eq!(d.a.expect("A 侧在").player, 9);
    assert!(d.b.is_none());
}

/// 种子不同 → 不可比（同局种子=房主运行毫秒必同值）；其余字段仍尽力填
#[test]
fn different_seed_is_incomparable() {
    let mk = |seed| synth(seed, &[(2, vec![pause()])], 100);
    let r = diff_w3g(&mk(11), &mk(22)).expect("两侧均应解析");
    let why = r.incomparable.clone().expect("种子不同应不可比");
    assert!(why.contains("种子"), "点名种子：{why}");
    assert!(!r.identical());
    assert!(r.first_action_diff.is_none(), "命令流本身逐条一致");
    assert!(r.players_only_a.is_empty() && r.players_only_b.is_empty());
}

/// 时刻漂移（命令字节同、TimeSlot 增量不同）：ms 入逐条对拍——
/// 同局两客户端的发布序与节拍应完全一致
#[test]
fn time_shift_is_a_divergence() {
    let a = synth(7, &[(2, vec![pause()])], 100);
    let b = synth(7, &[(2, vec![pause()])], 200);
    let r = diff_w3g(&a, &b).expect("两侧均应解析");
    assert!(!r.identical());
    let d = r.first_action_diff.expect("ms 不同即差异");
    let (ra, rb) = (d.a.unwrap(), d.b.unwrap());
    assert_eq!(ra.payload, rb.payload, "命令字节相同——只有节拍漂移");
    assert_eq!((ra.ms, rb.ms), (100, 200));
    assert_eq!(r.end_ms, (100, 200));
}

/// 坏文件整对 Err（宁拒不硬解）
#[test]
fn corrupt_rejected() {
    let mut f = synth(1, &[(2, vec![pause()])], 100);
    f[0] = b'X';
    assert_eq!(diff_w3g(&f, &f), Err(W3gError::BadMagic));
}

/// 真语料在场即自差分（缺席跳过——real_corpus_actions 同款口径）：
/// 任意一份真 w3g 与自身对拍必逐条一致（解析链确定性 + 报告自洽性）
#[test]
fn real_corpus_self_diff() {
    let mut paths: Vec<std::path::PathBuf> = Vec::new();
    for dir in [
        concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/replays"),
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../testdata/WarcraftIIIFrozenThrone/replay"
        ),
    ] {
        if let Ok(rd) = std::fs::read_dir(dir) {
            for e in rd.flatten() {
                if e.path()
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("w3g"))
                {
                    paths.push(e.path());
                }
            }
        }
    }
    if paths.is_empty() {
        eprintln!("真语料缺席（testdata/replays 与 1.27 replay 目录均不在）——w3g 自差分跳过");
        return;
    }
    for p in paths {
        let bytes = std::fs::read(&p).unwrap_or_else(|e| panic!("{} 读取失败：{e}", p.display()));
        if bytes.is_empty() {
            continue;
        }
        let name = p.file_name().unwrap().to_string_lossy();
        let r = diff_w3g(&bytes, &bytes).unwrap_or_else(|e| panic!("{name}：对拍前解析失败：{e}"));
        assert!(r.identical(), "{name}：自差分必须逐条一致");
        eprintln!(
            "{name}：{} 动作，end {} ms——自差分一致",
            r.action_counts.0, r.end_ms.0
        );
    }
}
