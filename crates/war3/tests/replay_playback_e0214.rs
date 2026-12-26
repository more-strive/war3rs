//! P2 录像回放刀面测试（E-0214/E-0219/E-0210 消费；2026-11-16，纯消费零新取证）。
//!
//! 覆盖面：
//! ①装载组文法（bac0：0x1f 续链/0x1e 断链含尾/其余子码域外止步/截断止流）；
//! ②跨块明文连续（块=zlib 分段非记录边界——合成容器帧跨界切半走查）；
//! ③真档三档（e0230-rt）结构化止步（块 0 首记录 0x10/尾部周期 0x22——
//! schema 未证不猜跳过量）+登记校验向量锚；
//! ④录像帧→ChainRecord 映射（b940 装载锚：slot=子码归一/+0x15=0）；
//! ⑤固定帧回放全周期（装载→链步进→fire/抑制→暂停投影→流尽结算）；
//! ⑥退出/泵流错误终态（Exited 显式；ArrayPrep 结构化上抛）；
//! ⑦双跑确定性（journal/summary 逐字节等值——全输入显式无墙钟）。

mod common;

use std::path::Path;

use common::sha256;
use war3::frame_driver::{PlaybackState, ReplayPlayback};
use war3::netcmd::{
    ChainRecord, CommandPump, GateEnv, PumpError, PumpMode, StreamError, SuppressReason,
};
use war3::replay::{
    next_load_group, parse, time_event_checksum, PlaybackStop, RecordHead, W3gBuilder,
    HEADER_PREFIX, KIND_TFT, MAGIC_PX3W, VERSION,
};
use war3::save::crc32;

const CORPUS_DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/experiments/e0230-rt"
);

/// 真档三档身份（e0230-rt 语料，git 在仓；与 replay_corpus_e0230 登记同源）。
const CORPUS: &[(&str, &str, usize, usize)] = &[
    // (file, sha256, len, 尾部周期链首偏移)
    (
        "runA-vis2-TempReplay.w3g",
        "310e9c0e1a6682811941f5025609abe88d054a183c6b4fcb3408962123e846a2",
        4419,
        8124,
    ),
    (
        "runA2-TempReplay.w3g",
        "88f823003147bb99e780788a786367143aea69d862f0c34c884396e0d98965a3",
        8711,
        16150,
    ),
    (
        "runA3-TempReplay.w3g",
        "b10b64eb48c111234099290fda0d33847cdf4898940f3d5d64f43fc79453ebac",
        8801,
        16283,
    ),
];

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 读档+身份门（语料在仓 git 管理，缺席即硬失败——长期语料非运行期遗留物）。
fn corpus(file: &str, sha: &str, len: usize) -> Vec<u8> {
    let data = std::fs::read(Path::new(CORPUS_DIR).join(file))
        .unwrap_or_else(|e| panic!("缺语料 {file}（evidence/experiments/e0230-rt）：{e}"));
    assert_eq!(data.len(), len, "{file} 文件长漂移");
    assert_eq!(
        hex(&sha256(&data)),
        sha,
        "{file} 身份漂移（新身份须先登记）"
    );
    data
}

/// 中间态→终态容器重建（replay_corpus_e0230 同式：头区写入头落盘序终值，
/// 块段原样；magic/build=LastReplay 位形重建参数非真值断言）。
fn rebuild_final_container(data: &[u8]) -> Vec<u8> {
    let mut out = data.to_vec();
    let mut usum = 0u32;
    let mut n = 0u32;
    let mut off = 0x44usize;
    while off + 8 <= data.len() {
        let c = u16::from_le_bytes([data[off], data[off + 1]]);
        let u = u16::from_le_bytes([data[off + 2], data[off + 3]]);
        usum += u as u32;
        n += 1;
        off += 8 + c as usize;
    }
    let mut h = [0u8; 0x44];
    h[..0x1c].copy_from_slice(&HEADER_PREFIX);
    fn put(h: &mut [u8; 0x44], o: usize, v: u32) {
        h[o..o + 4].copy_from_slice(&v.to_le_bytes());
    }
    put(&mut h, 0x1c, KIND_TFT);
    put(&mut h, 0x20, data.len() as u32);
    put(&mut h, 0x24, 1);
    put(&mut h, 0x28, usum);
    put(&mut h, 0x2c, n);
    put(&mut h, 0x30, MAGIC_PX3W);
    put(&mut h, 0x34, VERSION);
    put(&mut h, 0x38, 0x8000_17ab);
    put(&mut h, 0x3c, 0);
    let crc = crc32(&h); // +0x40 清零窗
    put(&mut h, 0x40, crc);
    out[..0x44].copy_from_slice(&h);
    out
}

/// 真档全流明文（重建终态→严格读侧→跨块拼接）。
fn corpus_plain(file: &str, sha: &str, len: usize) -> Vec<u8> {
    let data = corpus(file, sha, len);
    let rebuilt = rebuild_final_container(&data);
    let r = parse(&rebuilt).unwrap_or_else(|e| panic!("{file} 解析：{e}"));
    r.plaintext()
        .unwrap_or_else(|e| panic!("{file} 跨块明文：{e}"))
}

// ===== ① 装载组文法 =====

/// 外层帧字节（E-0219 定谳① 写序三原语：子码→N u16 LE→载荷）。
fn frame_bytes(subcode: u8, payload: &[u8]) -> Vec<u8> {
    let mut v = vec![subcode];
    v.extend_from_slice(&(payload.len() as u16).to_le_bytes());
    v.extend_from_slice(payload);
    v
}

/// 泵批次字节（定谳②：发送者键→命令流长 u16 LE→命令流）。
fn batch_bytes(key: u8, commands: &[u8]) -> Vec<u8> {
    let mut v = vec![key];
    v.extend_from_slice(&(commands.len() as u16).to_le_bytes());
    v.extend_from_slice(commands);
    v
}

#[test]
fn load_group_grammar_synthetic() {
    // 空流：空组、无止步（流尽形）。
    let g = next_load_group(&[], 0);
    assert_eq!((g.frames.len(), g.end, g.stop), (0, 0, None));

    // 序（E-0219 增补极性勘误：装完一条 0x1f 含尾退出、非 0x1f 记录续读）：
    // g1=[F1(0x1f)] → g2=[F2(0x1f)] → g3=[F3(0x1e),F4(0x1f)]（0x1e 续读）→
    // g4=[0x22 记录]（typed 定界）→流尽自然收尾。
    let mut s = Vec::new();
    s.extend_from_slice(&frame_bytes(0x1f, &[0x6d, 0x00])); // F1: 5B
    s.extend_from_slice(&frame_bytes(0x1f, &[0x00, 0x01])); // F2: 5B
    s.extend_from_slice(&frame_bytes(0x1e, &[0xaa])); // F3: 4B
    let after_f3 = s.len(); // 14
    s.extend_from_slice(&frame_bytes(0x1f, &[0x6e, 0x00])); // F4: 5B
    let after_f4 = s.len(); // 19
    s.extend_from_slice(&[0x22, 0x04, 1, 2, 3, 4]); // 0x22 记录（真档周期形）

    let g1 = next_load_group(&s, 0);
    assert_eq!(g1.frames.len(), 1, "装完一条 0x1f 含尾退出");
    assert_eq!(g1.stop, None);
    assert_eq!(g1.end, 5);
    assert_eq!(g1.frames[0].head.subcode, 0x1f);
    assert_eq!(g1.frames[0].payload, &[0x6d, 0x00]);
    // 校验值=登记向量 B（0x1f, `6d 00`）=0x002b6dc3（e0219 刀16 探针登记）。
    assert_eq!(g1.frames[0].checksum, 0x002b_6dc3);

    let g2 = next_load_group(&s, g1.end);
    assert_eq!((g2.frames.len(), g2.end, g2.stop), (1, 10, None));

    let g3 = next_load_group(&s, g2.end);
    assert_eq!(g3.frames.len(), 2, "0x1e 续读，组随 0x1f 含尾收");
    assert_eq!(
        g3.frames.iter().map(|f| f.head.subcode).collect::<Vec<_>>(),
        vec![0x1e, 0x1f]
    );
    assert_eq!(g3.frames[0].payload, &[0xaa]);
    assert_eq!((g3.end, g3.stop), (after_f4, None));

    // 0x22 typed 记录：定界装载（[len u8≤0x60][len 字节]，E-0219 增补），
    // 不再止步；组以流尽自然收尾。
    let g4 = next_load_group(&s, g3.end);
    assert_eq!((g4.frames.len(), g4.end, g4.stop), (0, s.len(), None));
    assert_eq!(g4.others.len(), 1);
    assert_eq!(
        (g4.others[0].subcode, g4.others[0].offset, g4.others[0].len),
        (0x22, after_f4, 6)
    );

    // 0x1a typed 记录（[dword]）：单条装载后续读至流尽。
    let s2 = vec![0x1a, 1, 0, 0, 0, 0x1c, 9, 0, 0, 0];
    let g5 = next_load_group(&s2, 0);
    assert_eq!((g5.frames.len(), g5.others.len(), g5.stop), (0, 2, None));
    assert_eq!(
        (g5.others[0].subcode, g5.others[0].len),
        (0x1a, 5),
        "0x1a=[dword] 定界"
    );
    assert_eq!((g5.others[1].subcode, g5.others[1].len), (0x1c, 5));
    assert_eq!(g5.end, s2.len());

    // 0x10 游戏创建记录（typed 全文法）合成：块 0 首记录形态。
    let mut g10 = vec![0x10u8];
    g10.extend_from_slice(&1u32.to_le_bytes()); // dword
    g10.push(1); // byte
    g10.extend_from_slice(b"WorldEdit\0"); // cstr16
    g10.extend_from_slice(&[1, 0x00]); // blob8：len=1+1B
    g10.extend_from_slice("地图名\0".as_bytes()); // cstr32
    g10.push(0); // cstr16：空串
    g10.extend_from_slice(&[0x11, 0x11, 0x11, 0x11, 0]); // cstr128：4B+NUL
    g10.extend_from_slice(&12u32.to_le_bytes());
    g10.extend_from_slice(&9u32.to_le_bytes());
    g10.extend_from_slice(&0x0135_f758u32.to_le_bytes());
    let g6 = next_load_group(&g10, 0);
    assert_eq!(
        (g6.others.len(), g6.others[0].len, g6.stop),
        (1, g10.len(), None),
        "0x10 typed 全文法定界装载（含尾 dword×3）"
    );

    // 0x30/0x31 计数数组族（E-0219 增补二 u8 收口——typed 全表完备）：
    // 0x30=[dword][dword][n≤0x10][n×{blob60+[m≤0x10][m bytes]}]。
    let mut s30 = vec![0x30u8];
    s30.extend_from_slice(&1u32.to_le_bytes());
    s30.extend_from_slice(&2u32.to_le_bytes());
    s30.push(2); // n=2 元素
    s30.extend_from_slice(&[3, 0xaa, 0xbb, 0xcc, 2, 0x11, 0x22]); // e1: blob60 len=3+3B；m=2+2B
    s30.extend_from_slice(&[0, 1, 0x09]); // e2: 空 blob；m=1+1B
    let g7 = next_load_group(&s30, 0);
    assert_eq!(
        (g7.others.len(), g7.others[0].len, g7.stop),
        (1, s30.len(), None),
        "0x30 计数数组 typed 定界（UnprovenRecord 退役）"
    );
    // 0x31=[dword][n≤0x10][n×9B]。
    let mut s31 = vec![0x31u8];
    s31.extend_from_slice(&7u32.to_le_bytes());
    s31.push(1);
    s31.extend_from_slice(&[0x05, 1, 0, 0, 0, 2, 0, 0, 0]);
    let g7b = next_load_group(&s31, 0);
    assert_eq!(
        (g7b.others.len(), g7b.others[0].len, g7b.stop),
        (1, s31.len(), None),
        "0x31 定长元素数组 typed 定界"
    );

    // 截断止流（bac0 end+1 形）：帧头切半/载荷缺尾。
    let t1: Vec<u8> = vec![0x1f, 0x02]; // N 域不齐
    assert_eq!(
        next_load_group(&t1, 0).stop,
        Some(PlaybackStop::Truncated { offset: 0 })
    );
    let t2: Vec<u8> = vec![0x1e, 0x05, 0x00, 0x01]; // N=5 载荷仅 1B
    assert_eq!(
        next_load_group(&t2, 0).stop,
        Some(PlaybackStop::Truncated { offset: 0 })
    );
    // 已装载记录保留：[0x22 完整][1f 帧头切半] → 组=1 记录+Truncated
    // （0x1f 含尾退出在前——截断记录须先于退出帧出现才被本组命中）。
    let mut t3 = vec![0x22u8, 0x02, 0xaa, 0xbb];
    let one_frame_end = t3.len();
    t3.extend_from_slice(&[0x1f, 0x02]);
    let g8 = next_load_group(&t3, 0);
    assert_eq!(g8.others.len(), 1);
    assert_eq!(g8.end, one_frame_end);
    assert_eq!(
        g8.stop,
        Some(PlaybackStop::Truncated {
            offset: one_frame_end
        })
    );

    // blob cap 越限止流（0x22 len>0x60——6f83d4b0 EOF 哨兵）。
    let mut t4 = vec![0x22u8, 0x61];
    t4.extend_from_slice(&[0u8; 0x61]);
    let g9 = next_load_group(&t4, 0);
    assert_eq!(
        (g9.stop, g9.end),
        (Some(PlaybackStop::Truncated { offset: 0 }), 0),
        "cap 越限=EOF 哨兵止流"
    );
    let _ = after_f3;
}

// ===== ② 跨块明文连续 =====

#[test]
fn cross_block_plaintext_continuity() {
    // 合成容器：明文流=[0x1f 帧(7B)][0x1e 帧(7B)]，在第二帧载荷中间切半成
    // 两存储块（E-0230 增补4：块=zlib 压缩分段非记录边界，帧跨界切开延续
    // ——真档 runA2 帧头/runA3 记录体切半实证的合成对合）。
    let mut plain = frame_bytes(0x1f, &[0x6d, 0x00, 0x6e, 0x00]);
    plain.extend_from_slice(&frame_bytes(0x1e, &[0x10, 0x20, 0x30, 0x40]));
    let split = 7 + 3 + 2; // 第一帧 7B+第二帧帧头 3B 后（载荷 +2 处切开）
    let mut b = W3gBuilder::new();
    b.push_stored(&plain[..split]);
    b.push_stored(&plain[split..]);
    let container = b.build(MAGIC_PX3W);
    let r = parse(&container).expect("严格读侧接受合成容器");
    assert_eq!(r.blocks.len(), 2);
    let joined = r.plaintext().expect("跨块拼接");
    assert_eq!(joined, plain, "拼接流=原明文逐字节");
    // 走查域=拼接流（E-0219 增补极性：装完一条 0x1f 含尾退出）：
    // g1=[0x1f 帧] → g2=[0x1e 帧]（续读至流尽自然收尾）。
    let g = next_load_group(&joined, 0);
    assert_eq!(g.frames.len(), 1);
    assert_eq!(g.stop, None);
    assert_eq!(g.end, 7);
    let g2 = next_load_group(&joined, g.end);
    assert_eq!(g2.frames.len(), 1);
    assert_eq!(g2.frames[0].head.subcode, 0x1e);
    assert_eq!(g2.frames[0].payload, &[0x10, 0x20, 0x30, 0x40]);
    assert_eq!((g2.end, g2.stop), (plain.len(), None));
    // 逐块走查（反例锚）：块 0 内首组=[0x1f] 含尾退出；续组在跨界 0x1e
    // 载荷切半处截断——跨块拼接是走查前提。
    let plain0 = r.blocks[0].plain().unwrap();
    let g0 = next_load_group(&plain0, 0);
    assert_eq!((g0.frames.len(), g0.stop, g0.end), (1, None, 7));
    let g0b = next_load_group(&plain0, g0.end);
    assert_eq!(
        g0b.stop,
        Some(PlaybackStop::Truncated { offset: 7 }),
        "块界切半=块内截断止流"
    );
}

// ===== ③ 真档三档全流走查（E-0219 增补 typed 分派解锁；探针对拍） =====

/// 全流装载组走查（next_load_group 连续调用至终局）。返回
/// （组数、帧数、typed 直方图、终局止步）。
fn full_walk(
    plain: &[u8],
) -> (
    usize,
    usize,
    std::collections::BTreeMap<u8, u32>,
    Option<PlaybackStop>,
) {
    let mut groups = 0usize;
    let mut frames = 0usize;
    let mut hist = std::collections::BTreeMap::new();
    let mut pos = 0usize;
    let mut stop = None;
    loop {
        let g = next_load_group(plain, pos);
        groups += 1;
        frames += g.frames.len();
        for o in &g.others {
            *hist.entry(o.subcode).or_insert(0) += 1;
        }
        let ended = g.end;
        stop = g.stop;
        pos = ended;
        if stop.is_some() || ended >= plain.len() {
            break;
        }
    }
    (groups, frames, hist, stop)
}

#[test]
fn real_corpus_full_flow_unlocked() {
    // 探针 e0219h-typed-walk.py 双跑同哈希对拍（E-0219 增补真档全流）：
    // runA 组 723/0x1f×723（末条尾 {2}B 截断）/0x22×722；A2 组 1420；
    // A3 组 1387。首组=[0x10][0x19][0x1a][0x1b][0x1c][0x1f₁]。
    struct Row {
        groups: usize,
        frames: usize,
        c22: u32,
        tail_cut: usize,
    }
    let expect = [
        Row {
            groups: 723,
            frames: 722,
            c22: 722,
            tail_cut: 2,
        },
        Row {
            groups: 1420,
            frames: 1419,
            c22: 1419,
            tail_cut: 3,
        },
        Row {
            groups: 1387,
            frames: 1386,
            c22: 1386,
            tail_cut: 2,
        },
    ];
    for (i, &(file, sha, len, tail_first)) in CORPUS.iter().enumerate() {
        let plain = corpus_plain(file, sha, len);
        let e = &expect[i];

        // 首组：块 0 游戏信息前缀 typed 装载+首条 0x1f 含尾退出。
        let g0 = next_load_group(&plain, 0);
        assert_eq!(
            g0.others.iter().map(|o| o.subcode).collect::<Vec<_>>(),
            vec![0x10, 0x19, 0x1a, 0x1b, 0x1c],
            "{file} 首组=游戏信息前缀+首帧"
        );
        assert_eq!(g0.frames.len(), 1);
        assert_eq!(g0.frames[0].head.subcode, 0x1f);
        assert_eq!(g0.stop, None, "{file} 0x10/0x19 typed 定界不再止步");

        // 全流。
        let (groups, frames, hist, stop) = full_walk(&plain);
        assert_eq!(groups, e.groups, "{file} 装载组数（=0x1f 计数，探针对拍）");
        assert_eq!(frames, e.frames, "{file} 装载帧数（末条截断不计）");
        assert_eq!(hist.get(&0x22), Some(&e.c22), "{file} 0x22 缓存回声计数");
        assert_eq!(hist.get(&0x10), Some(&1));
        assert_eq!(hist.get(&0x19), Some(&1));
        assert_eq!(hist.get(&0x1a), Some(&1));
        assert_eq!(hist.get(&0x1b), Some(&1));
        assert_eq!(hist.get(&0x1c), Some(&1));
        assert_eq!(hist.len(), 6, "{file} 记录族恰六种");
        assert_eq!(
            stop,
            Some(PlaybackStop::Truncated {
                offset: plain.len() - e.tail_cut
            }),
            "{file} 终局=尾 {{2,3}}B 0x1f 帧头截断（E-0230 增补4 形态）"
        );

        // 周期链首锚（向量 B/6e 复算——沿 2026-11-16 刀面保留）。
        let gt = next_load_group(&plain, tail_first);
        assert_eq!(gt.frames.len(), 1);
        assert_eq!(gt.frames[0].head.payload_len, Some(2));
        assert_eq!(gt.end, tail_first + 5);
        // 其后一组=[0x22][0x1f]（typed 解锁后不再止步）。
        let gn = next_load_group(&plain, gt.end);
        assert_eq!(
            gn.others.iter().map(|o| o.subcode).collect::<Vec<_>>(),
            vec![0x22]
        );
        assert_eq!(gn.frames.len(), 1);
        assert_eq!(gn.end, tail_first + 5 + 6 + 5);
    }
    // 登记校验向量锚：runA3 链首周期载荷=`6d 00` → checksum=向量 B 0x002b6dc3；
    // runA/runA2 链首=`6e 00` → 同函数值核对。
    let runa3 = corpus_plain(CORPUS[2].0, CORPUS[2].1, CORPUS[2].2);
    let g = next_load_group(&runa3, CORPUS[2].3);
    assert_eq!(g.frames[0].payload, &[0x6d, 0x00]);
    assert_eq!(g.frames[0].checksum, 0x002b_6dc3, "向量 B（e0219 刀16）");
    for i in [0usize, 1] {
        let p = corpus_plain(CORPUS[i].0, CORPUS[i].1, CORPUS[i].2);
        let g = next_load_group(&p, CORPUS[i].3);
        assert_eq!(g.frames[0].payload, &[0x6e, 0x00]);
        assert_eq!(
            g.frames[0].checksum,
            time_event_checksum(0x1f, &[0x6e, 0x00]),
            "6e 帧校验值=单一源函数复算"
        );
    }
}

// ===== ④ 录像帧→ChainRecord 映射（b940 装载锚） =====

#[test]
fn chain_record_from_replay_frame_mapping() {
    let head = RecordHead::read_at(&[0x1f, 0x02, 0x00], 0).expect("帧头");
    let rec = ChainRecord::from_replay_frame(head.subcode, &[0x6d, 0x00]);
    // b940：slot=slot_norm(子码)（0x1f≤0x3f 归一不变）；+0x15=0（第 5 参）。
    assert_eq!(rec.frame, 0x1f);
    assert_eq!(rec.slot, 0x1f, "装链首参=子码归一值");
    assert!(!rec.pump_flag, "装载态 +0x15==0 ⇒ 泵槽 0（门控带）");
    assert_eq!(rec.data, vec![0x6d, 0x00]);
    assert_eq!(rec.mode(), Some(1), "0x1f→mode 1（泵驱动对）");
    // 0x1e 帧：mode 0。
    let rec1e = ChainRecord::from_replay_frame(0x1e, &[]);
    assert_eq!(rec1e.mode(), Some(0));
}

// ===== ⑤ 固定帧回放全周期 =====

/// 命令流构造（Gated 门控带 + idle 惰门开：0x01/0x02 放行、0x62/0x68 恒放、
/// 单位族/ArrowKey=RealtimeGate 抑制、0x6f 缺席=DefaultExit）。
fn synth_stream() -> Vec<u8> {
    // 帧 1（0x1f）：批=[Pause+AllyPing]；帧 2（0x1e 断链）：批=[Unpause+
    // ArrowKey+缺席 0x6f]；帧 3（0x1f）：批=[UnitOrderBasic]（抑制面）。
    let mut cmds1 = vec![0x01u8, 0x68]; // Pause（零载荷）+ AllyPing（3 floats）
    cmds1.extend_from_slice(&0f32.to_le_bytes());
    cmds1.extend_from_slice(&0.5f32.to_le_bytes());
    cmds1.extend_from_slice(&1f32.to_le_bytes());
    let f1 = batch_bytes(0x00, &cmds1);

    let cmds2 = vec![0x02u8, 0x75, 0x03, 0x6f]; // Unpause + ArrowKey(载荷 1B) + 缺席 0x6f
    let f2 = batch_bytes(0x00, &cmds2);

    let mut cmds3 = vec![0x10u8]; // UnitOrderBasic：Word+Dword×3=14B
    cmds3.extend_from_slice(&[0x00, 0x01]);
    cmds3.extend_from_slice(&1u32.to_le_bytes());
    cmds3.extend_from_slice(&2u32.to_le_bytes());
    cmds3.extend_from_slice(&3u32.to_le_bytes());
    let f3 = batch_bytes(0x00, &cmds3);

    let mut s = Vec::new();
    s.extend_from_slice(&frame_bytes(0x1f, &f1));
    s.extend_from_slice(&frame_bytes(0x1e, &f2)); // 断链
    s.extend_from_slice(&frame_bytes(0x1f, &f3));
    s
}

/// 全周期回放（Gated+idle；发送者解析=恒等测试映射——机制未证 e0219 u3，
/// 测试供给非引擎断言）。运行至终态后再推 `extra_frames` 帧（终态 no-op
/// 行照常落档面）。
fn run_full_cycle(
    stream: &[u8],
    extra_frames: usize,
) -> (
    Vec<war3::frame_driver::PlaybackFrameReport>,
    war3::frame_driver::PlaybackSummary,
) {
    let mut p = ReplayPlayback::new(
        stream.to_vec(),
        CommandPump::new(PumpMode::Gated).with_gate_env(GateEnv {
            idle: true,
            ..Default::default()
        }),
        0,
    );
    let mut i = 0i32;
    while p.state() == &PlaybackState::Running {
        p.push_frame(1000 + 25 * i, &|k: u8| k);
        i += 1;
    }
    for k in 0..extra_frames {
        p.push_frame(10_000 + 25 * k as i32, &|k: u8| k);
    }
    (p.journal().to_vec(), p.summary())
}

#[test]
fn playback_full_cycle_synthetic() {
    let stream = synth_stream();
    // 组序（E-0219 增补极性）：组 1=[f1(1f)]（0x1f 含尾退出）→组 2=
    // [f2(1e),f3(1f)]（0x1e 续读，随 f3 收组）→流尽 Settled。
    let (journal, summary) = run_full_cycle(&stream, 1);
    assert_eq!(journal.len(), 3, "两帧装载+一帧结算后 no-op");
    let (r1, r2) = (&journal[0], &journal[1]);
    // 帧 1：组=[0x1f] 单帧，fire Pause+AllyPing。
    assert_eq!(r1.group_frames, 1);
    assert_eq!(r1.paused, true, "帧 1 内 0x01 fire →投影 true");
    assert_eq!(r1.steps.len(), 1);
    let fired1: Vec<&str> = r1.steps[0]
        .events
        .iter()
        .filter_map(|e| match e {
            war3::netcmd::DispatchEvent::Fired(d) => Some(d.name),
            _ => None,
        })
        .collect();
    assert_eq!(fired1, vec!["Pause", "AllyPing"]);

    // 帧 2：组=[0x1e,0x1f] 两帧——Unpause fire+ArrowKey 抑制+0x6f
    // DefaultExit；UnitOrderBasic 抑制；流尽 Settled。
    assert_eq!(r2.group_frames, 2);
    assert_eq!(r2.steps.len(), 2);
    assert_eq!(r2.paused, false, "帧 2 内 0x02 fire →投影 false");
    let fired2: Vec<&str> = r2.steps[0]
        .events
        .iter()
        .filter_map(|e| match e {
            war3::netcmd::DispatchEvent::Fired(d) => Some(d.name),
            _ => None,
        })
        .collect();
    assert_eq!(fired2, vec!["Unpause"]);
    assert_eq!(
        r2.steps[0].stop,
        Some(war3::netcmd::StreamStop::DefaultExit(0x6f))
    );
    assert_eq!(r2.state_after, PlaybackState::Settled);
    // 帧 3：no-op（终态照常落档）。
    assert_eq!(journal[2].group_frames, 0);
    assert_eq!(journal[2].state_after, PlaybackState::Settled);

    // 结算摘要：fire/抑制计数+计量域投影（组切分不影响逐记录计量）。
    assert_eq!(
        summary.fired,
        [("AllyPing", 1), ("Pause", 1), ("Unpause", 1)]
            .into_iter()
            .collect::<std::collections::BTreeMap<_, _>>(),
        "fire 计数（按命令名，COMMANDS 短名单一源）"
    );
    assert_eq!(
        summary.suppressed,
        [(SuppressReason::RealtimeGate, 2)]
            .into_iter()
            .collect::<std::collections::BTreeMap<_, _>>(),
        "UnitOrderBasic+ArrowKey=RealtimeGate 抑制×2"
    );
    // 计量：consumed 记录 1=0x01(1)+0x68(13)=14、记录 2=0x02(1)+0x75(2)
    // +DefaultExit(1)=4；记录 3=0x10(15)。round_count=3（泵槽 0 逐记录）；
    // fold_hash 逐步（两份有效 0x1f 输入 14、15，中间 0x1e 非计量记录跳过）：
    // 记录1 (0*7+14)>>3=1；记录2 跳过仍 1；记录3 (1*7+15)>>3=22>>3=2；
    // 汇总期望（独立于逐步手算）=2（旧式 7+(15>>3)=8）；credit_slot0=14+4+15=33。
    assert_eq!(summary.round_count, 3);
    assert_eq!(summary.fold_hash, 2);
    assert_eq!(summary.credit_slot0, 33);
    assert_eq!(summary.stream_frames, 3);
    assert_eq!(summary.groups, 2);
    assert!(summary.typed_records.is_empty(), "合成流无非帧 typed 记录");
}

#[test]
fn playback_double_run_determinism() {
    // 双跑：journal+summary 逐字节等值（全输入显式、BTreeMap 序确定）。
    let stream = synth_stream();
    let (j1, s1) = run_full_cycle(&stream, 2);
    let (j2, s2) = run_full_cycle(&stream, 2);
    assert_eq!(j1, j2, "journal 双跑等值");
    assert_eq!(s1, s2, "summary 双跑等值");

    // 真档全流回放（B7 验收面）：三档从 0 起全流驱动至终局——组数=0x1f
    // 计数、typed 直方图、终局尾截断（E-0219 增补探针对拍 723/1420/1387）；
    // 双跑 journal+summary 逐字节等值。
    struct Row {
        groups: usize,
        frames: usize,
        c22: u32,
        tail_cut: usize,
    }
    let expect = [
        Row {
            groups: 723,
            frames: 722,
            c22: 722,
            tail_cut: 2,
        },
        Row {
            groups: 1420,
            frames: 1419,
            c22: 1419,
            tail_cut: 3,
        },
        Row {
            groups: 1387,
            frames: 1386,
            c22: 1386,
            tail_cut: 2,
        },
    ];
    for (i, &(file, sha, len, _tail_first)) in CORPUS.iter().enumerate() {
        let e = &expect[i];
        let run = || {
            let plain = corpus_plain(file, sha, len);
            let plain_len = plain.len();
            let mut p = ReplayPlayback::new(
                plain,
                CommandPump::new(PumpMode::Gated).with_gate_env(GateEnv {
                    idle: true,
                    ..Default::default()
                }),
                0,
            );
            let mut i = 0i32;
            while p.state() == &PlaybackState::Running {
                p.push_frame(1000 + 25 * i, &|k: u8| k);
                i += 1;
            }
            (p.journal().to_vec(), p.summary(), p.cursor(), plain_len)
        };
        let (a1, b1, c1, plen1) = run();
        let (a2, b2, c2, plen2) = run();
        assert_eq!(a1, a2, "{file} 真档全流 journal 双跑等值");
        assert_eq!(b1, b2, "{file} 真档全流 summary 双跑等值");
        assert_eq!(c1, c2);
        assert_eq!(plen1, plen2);
        assert_eq!(b1.groups, e.groups, "{file} 全流装载组数");
        assert_eq!(b1.stream_frames, e.frames, "{file} 全流装载帧数");
        assert_eq!(b1.typed_records.get(&0x22), Some(&e.c22));
        assert_eq!(b1.typed_records.get(&0x10), Some(&1));
        assert_eq!(
            a1.last().map(|r| r.state_after.clone()),
            Some(PlaybackState::Stopped(PlaybackStop::Truncated {
                offset: plen1 - e.tail_cut
            })),
            "{file} 终局=尾 {{2,3}}B 截断（E-0230 增补4 形态）"
        );
        assert_eq!(a1.len(), e.groups, "{file} journal 行数=装载组数");
    }
}

// ===== ⑥ 退出/泵流错误终态 =====

#[test]
fn playback_exit_and_failed_faces() {
    let stream = synth_stream();
    let mut p = ReplayPlayback::new(
        stream,
        CommandPump::new(PumpMode::Gated).with_gate_env(GateEnv {
            idle: true,
            ..Default::default()
        }),
        0,
    );
    let r1 = p.push_frame(1000, &|k| k);
    assert_eq!(r1.state_after, PlaybackState::Running);
    assert!(p.request_exit(), "Running→Exited 生效");
    let r2 = p.push_frame(1025, &|k| k);
    assert_eq!(r2.state_after, PlaybackState::Exited);
    assert_eq!(r2.group_frames, 0, "终态 no-op");
    assert!(!p.request_exit(), "终态不可逆");

    // 泵流错误：0x16 SelectionModify=ArrayPrep 变长族（流推进依赖读域语义
    // 未证=StreamError::ArrayPrepUnsupported）→结构化 Failed 终态。
    let bad = frame_bytes(0x1f, &batch_bytes(0x00, &[0x16]));
    let mut q = ReplayPlayback::new(bad, CommandPump::new(PumpMode::PassThrough), 0);
    let rf = q.push_frame(0, &|k| k);
    assert_eq!(
        rf.state_after,
        PlaybackState::Failed {
            error: PumpError::Stream(StreamError::ArrayPrepUnsupported(0x16)),
            frame: 1,
        },
        "ArrayPrep 结构化上抛（不静默）"
    );
    let after = q.push_frame(25, &|k| k);
    assert_eq!(after.group_frames, 0, "Failed 后 no-op");
}

// ===== ⑦ game_input 映射 =====

#[test]
fn game_input_replay_toggle_mapping() {
    use war3::game_input::{replay_command_toggle, ToggleDirection};
    assert_eq!(replay_command_toggle(0x01), Some(ToggleDirection::Pause));
    assert_eq!(replay_command_toggle(0x02), Some(ToggleDirection::Unpause));
    // 其余子码无输入面起源（E-0101⑥ 反证——本地 UI/鼠标域）→ None 不造。
    assert_eq!(replay_command_toggle(0x68), None);
    assert_eq!(replay_command_toggle(0x75), None);
    assert_eq!(replay_command_toggle(0x10), None);
}
