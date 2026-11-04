//! w3replay w3g 读取面 fuzz：录像文件同样是用户塞进来的不可信字节
//! （头校验 + zlib 逐块解压 + 启动记录行走 + 时间线走读 + 动作长度表
//! 切分——全链 no-panic）。种子两源：合成 v1 录像（构造器自 w3g/tests.rs
//! 复制精简，跨 crate 无法引用 #[cfg(test)] 代码，仓库既有惯例）+
//! testdata/replays 真局（在场即用——语料机换靶，第三十七刀）。

mod common;

use common::{assert_no_panic, iters};
use std::io::Write;
use w3fuzz::mutate::Mutator;
use w3replay::w3g::{parse_seed, parse_timeline, walk_actions};

const SEED: u64 = 0x5733_475F_667A_7A7A; // "W3G_fzzz"

/// TimeSlot：u16 时间增量 + 命令块 (玩家, 动作字节) 串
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

/// 合成 v1 头 + 单 zlib 压缩块（块内 = 最小启动记录流 + 真形命令流——
/// 含定长/变长动作两类，变异可达时间线与动作长度表面）
fn synth_w3g() -> Vec<u8> {
    let mut stream = Vec::new();
    stream.extend_from_slice(&0x110u32.to_le_bytes());
    stream.push(0x00);
    stream.push(0x01);
    stream.extend_from_slice(b"Host\0");
    stream.push(1);
    stream.push(0x00);
    stream.extend_from_slice(b"DotA Allstars\0");
    stream.push(0x00);
    stream.extend_from_slice(b"\x01\x01\0");
    stream.extend_from_slice(&2u32.to_le_bytes());
    stream.extend_from_slice(&0x09u32.to_le_bytes());
    stream.extend_from_slice(&0u32.to_le_bytes());
    stream.push(0x16);
    stream.push(2);
    stream.extend_from_slice(b"Bob\0");
    stream.push(1);
    stream.push(0x00);
    stream.extend_from_slice(&0u32.to_le_bytes());
    // GameStartRecord（0x19）：n = 9s + 7
    stream.push(0x19);
    stream.extend_from_slice(&((2 * 9 + 7) as u16).to_le_bytes());
    stream.push(2);
    for i in 0..2 * 9 {
        stream.push((i % 0x64) as u8);
    }
    stream.extend_from_slice(&12345u32.to_le_bytes());
    stream.push(0x00);
    stream.push(12);
    // 命令流：暂停 + 技能对点（22B 载荷）+ 改选（n=1）——长度表两侧都咬到
    let mut abil = vec![0x11];
    abil.extend(0x0042u16.to_le_bytes());
    abil.extend(0x0D00_0003u32.to_le_bytes());
    abil.extend([0xFF; 8]);
    abil.extend(1234.5f32.to_le_bytes());
    abil.extend(567.8f32.to_le_bytes());
    stream.extend(timeslot(
        100,
        &[
            (1, &[0x01]),
            (1, &abil),
            (2, &[0x16, 0x01, 0x01, 0x00, 9, 0, 0, 0, 0, 0, 0, 0]),
        ],
    ));
    stream.extend(timeslot(50, &[(2, &[0x61])]));
    stream.extend([0u8; 16]);

    let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    enc.write_all(&stream).expect("zlib 编码");
    let comp = enc.finish().expect("zlib 收尾");

    let mut f = Vec::new();
    f.extend_from_slice(b"Warcraft III recorded game\x1a\0");
    f.extend_from_slice(&0x44u32.to_le_bytes()); // header_size（v1）
    f.extend_from_slice(&0u32.to_le_bytes()); // 压缩总长（不消费）
    f.extend_from_slice(&1u32.to_le_bytes()); // 头版本
    f.extend_from_slice(&(stream.len() as u32).to_le_bytes()); // 解压总长
    f.extend_from_slice(&1u32.to_le_bytes()); // 压缩块数
    f.extend_from_slice(b"W3XP");
    f.extend_from_slice(&26u32.to_le_bytes());
    f.extend_from_slice(&6052u16.to_le_bytes());
    f.extend_from_slice(&0x8000u16.to_le_bytes());
    f.extend_from_slice(&12345u32.to_le_bytes());
    f.extend_from_slice(&0u32.to_le_bytes());
    debug_assert_eq!(f.len(), 0x44);
    f.extend_from_slice(&(comp.len() as u16).to_le_bytes());
    f.extend_from_slice(&(stream.len() as u16).to_le_bytes());
    f.extend_from_slice(&0u32.to_le_bytes());
    f.extend_from_slice(&comp);
    f
}

/// testdata/replays 真局种子（在场即用；他机缺席返空）
fn real_corpus() -> Vec<Vec<u8>> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/replays");
    let mut out = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            if e.path()
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("w3g"))
            {
                if let Ok(b) = std::fs::read(e.path()) {
                    if !b.is_empty() {
                        out.push(b);
                    }
                }
            }
        }
    }
    out
}

/// 全链 no-panic 契约执行点：种子→解析成功自证 + 变异体四靶齐打
fn run_targets(label: &str, seed_bytes: &[u8], seed: u64, iters: usize) {
    // 种子先自证可解析（构造器/语料漂移时立刻暴露，而不是静默变 Err 空转）
    assert!(
        parse_seed(seed_bytes).is_ok(),
        "{label}：种子应过 parse_seed"
    );
    assert!(
        parse_timeline(seed_bytes).is_ok(),
        "{label}：种子应过 parse_timeline"
    );
    assert!(
        walk_actions(seed_bytes).is_ok(),
        "{label}：种子应过 walk_actions"
    );
    for i in 0..iters {
        let mut m = Mutator::new(seed.wrapping_add(i as u64));
        let data = m.variant(seed_bytes, 6, 4096);
        assert_no_panic(label, seed, i, || {
            let _ = parse_seed(&data);
        });
        assert_no_panic(label, seed, i, || {
            if let Ok(t) = parse_timeline(&data) {
                assert!(t.end_ms < u32::MAX, "时刻累加不得溢出绕回");
            }
        });
        assert_no_panic(label, seed, i, || {
            if let Ok(tl) = walk_actions(&data) {
                // 语义层（orders）：解码/APM 状态机对任意解析成功动作不 panic
                let mut apm = w3replay::w3g::ApmCounter::default();
                for i in 0..tl.len() {
                    if let Some(t) = tl.get(i) {
                        let _ = w3replay::w3g::order_of(&t.action);
                        let _ = apm.feed(&t.action);
                    }
                }
            }
        });
    }
}

#[test]
fn w3g_full_chain_never_panic() {
    // 合成种子（含命令流与动作面）
    run_targets("w3g", &synth_w3g(), SEED, iters(250));
    // 真局种子（语料机在场时换靶；缺席则只剩合成面）
    for (k, bytes) in real_corpus().into_iter().take(3).enumerate() {
        run_targets(
            "w3g-real",
            &bytes,
            SEED ^ (k as u64 + 1).wrapping_mul(0x9E37_79B9),
            iters(100),
        );
    }
    // 纯随机小缓冲（畸形/截断头形状）
    for i in 0..iters(300) {
        let mut m = Mutator::new(SEED.wrapping_mul(31).wrapping_add(i as u64));
        let data = m.small_buffer(96);
        assert_no_panic("w3g-rand", SEED, i, || {
            let _ = parse_seed(&data);
            let _ = parse_timeline(&data);
            let _ = walk_actions(&data);
        });
    }
}
