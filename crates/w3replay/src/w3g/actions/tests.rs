//! 动作走读测试：文档字段和锁（定长表）+ 变长三类 + 拒收路径 + 整文件
//! 时间线 + 真语料整局「恰好耗尽」验证（语料缺席即跳过，在场即逐局定案
//! 长度表——任何 UnknownAction/Malformed 按局点名，数据说话）。

use std::{fs, io::Write as _, path::PathBuf};

use super::super::tests::startup_stream;
use super::{action_name, parse_actions, walk_actions};
use crate::w3g::W3gError;

// ————————————————————— 定长表锁（文档 §2.0 字段清单求和口径） —————————————————————

/// 技能五形 + 各中长定长条目：id + n 字节 + 尾随一条零载荷动作，
/// 切分后首条载荷长必须恰为 n（表错一位立刻在此炸出）
#[test]
fn doc_fixed_lengths_locked() {
    let table: &[(u8, usize)] = &[
        (0x03, 1),  // 设速度
        (0x07, 4),  // 存档完成
        (0x10, 14), // 技能无参：2 旗标 + 4 ItemID + 4 unkA + 4 unkB
        (0x11, 22), // +X/Y（文档头标 22 是字段和，总长 23——见模块注释）
        (0x12, 30), // +对象对
        (0x13, 38), // +目标对象对 +物品对象对
        (0x14, 43), // +ItemID_B + 9 未知 + B_X/B_Y
        (0x18, 2),  // 选组：组号 + 恒 3
        (0x19, 12), // 选子组：ItemID + 对象对
        (0x1B, 9),
        (0x1C, 9),
        (0x1D, 8),
        (0x1E, 5),
        (0x21, 8),
        (0x27, 5),
        (0x28, 5),
        (0x2D, 5),
        (0x2E, 4),
        (0x50, 5),
        (0x51, 9),
        (0x62, 12),
        (0x68, 12),
        (0x69, 16),
        (0x6A, 16),
        (0x75, 1),
    ];
    for &(id, n) in table {
        let mut block = vec![id];
        block.extend(std::iter::repeat_n(0xAA, n));
        block.push(0x01); // 尾随暂停——切分点错即两败俱伤
        let acts = parse_actions(&block).unwrap_or_else(|e| panic!("id {id:#x}：{e}"));
        assert_eq!(acts.len(), 2, "id {id:#x}：应切出两条");
        assert_eq!(acts[0].id, id);
        assert_eq!(acts[0].payload.len(), n, "id {id:#x}：载荷长应 {n}");
        assert_eq!(acts[1].id, 0x01);
        assert!(action_name(id).is_some(), "id {id:#x}：名册缺项");
    }
}

/// 零载荷族：串接后逐条切出、载荷全空
#[test]
fn zero_payload_ids_walk() {
    let ids = [
        0x01, 0x02, 0x04, 0x05, 0x1A, 0x61, 0x66, 0x67, // 基本流控
        0x20, 0x22, 0x23, 0x24, 0x25, 0x26, // 作弊零载荷
        0x29, 0x2A, 0x2B, 0x2C, 0x2F, 0x30, 0x31, 0x32,
    ];
    let acts = parse_actions(&ids).expect("零载荷族应逐条切出");
    assert_eq!(acts.iter().map(|a| a.id).collect::<Vec<_>>(), ids);
    assert!(acts.iter().all(|a| a.payload.is_empty()));
}

// ————————————————————— 变长三类 —————————————————————

/// 改选/编组：1 模式或组号 + 2 计数 + n×8 对象对
#[test]
fn variable_selection_and_hotkey() {
    let mut sel = vec![0x16, 0x01, 0x02, 0x00]; // add 模式，2 单位
    sel.extend([0x11u8, 0, 0, 0, 0, 0, 0, 0]); // 对象对 ×2
    sel.extend([0x22, 0, 0, 0, 0, 0, 0, 0]);
    let acts = parse_actions(&sel).expect("改选应解析");
    assert_eq!(acts[0].payload.len(), 3 + 2 * 8);
    assert_eq!(acts[0].payload[0], 0x01, "模式字节");
    assert_eq!(&acts[0].payload[1..3], &[0x02, 0x00], "计数 2 小端");

    // 空选（n=0）：载荷恰 3 字节
    let empty = parse_actions(&[0x16, 0x02, 0x00, 0x00]).expect("空选应解析");
    assert_eq!(empty[0].payload.len(), 3);

    // 编组：组号 0（键'1'）+ 1 条
    let mut grp = vec![0x17, 0x00, 0x01, 0x00];
    grp.extend([0u8; 8]);
    let acts = parse_actions(&grp).expect("编组应解析");
    assert_eq!(acts[0].payload.len(), 3 + 8);
}

/// cstr 族：存档（0x06）与场景触发聊天（0x60 = 8 + cstr）
#[test]
fn variable_cstr_actions() {
    let mut save = vec![0x06];
    save.extend(b"autosave\0");
    let acts = parse_actions(&save).expect("存档应解析");
    assert_eq!(acts[0].payload, b"autosave\0");

    let mut trig = vec![0x60];
    trig.extend([0x77u8; 8]); // unknownA/B
    trig.extend(b"-ap\0");
    let acts = parse_actions(&trig).expect("触发聊天应解析");
    assert_eq!(acts[0].payload.len(), 8 + 4);
    assert_eq!(&acts[0].payload[8..], b"-ap\0");
}

/// 混合块：切分后按 id+载荷重组必须还原原字节（恰好耗尽不变式的正面）
#[test]
fn mixed_block_roundtrip() {
    let mut block = Vec::new();
    block.extend([0x01]); // 暂停
    block.extend([0x03, 0x02]); // 设速度 fast
    let mut abil = vec![0x11];
    abil.extend(0x0042u16.to_le_bytes()); // AbilityFlags
    abil.extend(0x0D00_0003u32.to_le_bytes()); // rightclick 数值 ID
    abil.extend([0xFF; 8]); // unkA/unkB
    abil.extend(1234.5f32.to_le_bytes()); // X
    abil.extend((-987.25f32).to_le_bytes()); // Y
    block.extend(abil);
    block.extend([0x16, 0x01, 0x01, 0x00, 9, 0, 0, 0, 0, 0, 0, 0]); // 改选 1 单位
    block.extend([0x61]); // ESC
    let acts = parse_actions(&block).expect("混合块应解析");
    let mut rebuilt = Vec::new();
    for a in &acts {
        rebuilt.push(a.id);
        rebuilt.extend_from_slice(a.payload);
    }
    assert_eq!(rebuilt, block, "重组应还原原字节");
    assert_eq!(
        acts.iter().map(|a| a.id).collect::<Vec<_>>(),
        vec![0x01, 0x03, 0x11, 0x16, 0x61]
    );
}

// ————————————————————— 拒收路径 —————————————————————

/// 文档未载 id（0x00/0x15/0x63/0xFF）→ UnknownAction（宁拒不硬解）
#[test]
fn unknown_action_rejected() {
    for id in [0x00u8, 0x15, 0x63, 0x64, 0x65, 0xFF] {
        assert_eq!(parse_actions(&[id, 0, 0]), Err(W3gError::UnknownAction(id)));
        assert!(action_name(id).is_none());
    }
}

/// 载荷越出自述长 / 变长规则坏形 → Malformed
#[test]
fn malformed_actions_rejected() {
    // 0x11 声明 22 字节载荷只给 21
    let mut short = vec![0x11];
    short.extend([0u8; 21]);
    assert_eq!(
        parse_actions(&short),
        Err(W3gError::Malformed("动作载荷越出命令块"))
    );
    // 改选计数 2 但只装得下 1 条对象对
    let mut sel = vec![0x16, 0x01, 0x02, 0x00];
    sel.extend([0u8; 8]);
    assert_eq!(
        parse_actions(&sel),
        Err(W3gError::Malformed("动作载荷越出命令块"))
    );
    // 改选头（计数）被截
    assert_eq!(
        parse_actions(&[0x16, 0x01]),
        Err(W3gError::Malformed("选择/编组头越出命令块"))
    );
    // 存档串无终止
    assert_eq!(
        parse_actions(&[0x06, b'x']),
        Err(W3gError::Malformed("存档串无终止"))
    );
    // 触发聊天：8 字节头被截
    assert_eq!(
        parse_actions(&[0x60, 0, 0, 0]),
        Err(W3gError::Malformed("动作载荷越出命令块"))
    );
    // 触发聊天串无终止
    let mut trig = vec![0x60];
    trig.extend([0u8; 8]);
    trig.extend(b"-ap");
    assert_eq!(
        parse_actions(&trig),
        Err(W3gError::Malformed("触发聊天串无终止"))
    );
}

// ————————————————————— 整文件时间线 —————————————————————

/// 合成 v1 头 + 单压缩块（与 timeline::tests 同构，测试助手随模块走）
fn wrap_w3g(stream: &[u8]) -> Vec<u8> {
    let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    enc.write_all(stream).expect("zlib 编码");
    let comp = enc.finish().expect("zlib 收尾");
    let mut f = Vec::new();
    f.extend_from_slice(crate::w3g::MAGIC);
    f.extend_from_slice(&0x44u32.to_le_bytes());
    f.extend_from_slice(&0u32.to_le_bytes());
    f.extend_from_slice(&1u32.to_le_bytes());
    f.extend_from_slice(&0u32.to_le_bytes());
    f.extend_from_slice(&1u32.to_le_bytes());
    f.extend_from_slice(b"W3XP");
    f.extend_from_slice(&26u32.to_le_bytes());
    f.extend_from_slice(&6052u16.to_le_bytes());
    f.extend_from_slice(&0x8000u16.to_le_bytes());
    f.extend_from_slice(&12345u32.to_le_bytes());
    f.extend_from_slice(&0u32.to_le_bytes());
    f.extend_from_slice(&(comp.len() as u16).to_le_bytes());
    f.extend_from_slice(&(stream.len() as u16).to_le_bytes());
    f.extend_from_slice(&0u32.to_le_bytes());
    f.extend_from_slice(&comp);
    f
}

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

/// 整文件走读：动作带上时刻与归属；空命令块零动作；块边界与动作解码无关
#[test]
fn whole_file_walk_actions() {
    let mut stream = startup_stream(&["Blue"], 1, 7);
    stream.extend(timeslot(
        100,
        &[
            (1, &[0x01, 0x61]),             // 暂停 + ESC
            (2, &[]),                       // 空块：零动作
            (1, &[0x16, 0x01, 0x00, 0x00]), // 空选
        ],
    ));
    stream.extend(timeslot(
        50,
        &[(2, &[0x03, 0x01])], // 设速度 normal
    ));
    stream.extend([0u8; 8]);
    let file = wrap_w3g(&stream);
    let tl = walk_actions(&file).expect("整文件动作应走读");
    let shape: Vec<(u32, u8, u8)> = tl.iter().map(|t| (t.ms, t.player, t.action.id)).collect();
    assert_eq!(
        shape,
        vec![
            (100, 1, 0x01),
            (100, 1, 0x61),
            (100, 1, 0x16),
            (150, 2, 0x03)
        ]
    );
    assert_eq!(tl.get(1).unwrap().action.payload, b"");
    assert_eq!(tl.len(), 4);
}

// ————————————————————— 真语料定案（在场即验） —————————————————————

/// 真语料整局验证：每局每命令块动作串按长度表**恰好耗尽**、零未知 id。
/// 语料目录缺席时跳过（testdata 不入库）；在场环境（语料机）任何表项
/// 错误在此按局点名——这是长度表对文档字段和口径的最终裁判
#[test]
fn real_corpus_actions() {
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
    // 六号 ⚠ 解锁路径 b：本机 1.27 安装跑局产 LastReplay 落此处（在场即验，
    // 1.26/1.27 命令流同族——长度表若与 1.27 局争执按局点名，数据说话）
    push_dir(
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../testdata/WarcraftIIIFrozenThrone/replay"
        ),
        &mut paths,
    );
    if paths.is_empty() {
        eprintln!("真语料缺席（testdata/replays 与 1.27 replay 目录均不在）——长度表语料定案跳过");
        return;
    }
    let mut parsed = 0usize;
    for p in &paths {
        let bytes = fs::read(p).unwrap_or_else(|e| panic!("{} 读取失败：{e}", p.display()));
        if bytes.is_empty() {
            continue;
        }
        let name = p.file_name().unwrap().to_string_lossy();
        // 平台存根在时间线层已拒收（第三十六刀），此处沿用同判定跳过
        let tl = match walk_actions(&bytes) {
            Ok(a) => a,
            Err(W3gError::Malformed("PlayerRecord 附加数据长度非 1/8")) => continue,
            Err(e) => panic!("{name}：动作走读失败（长度表或布局漂移）：{e}"),
        };
        assert!(!tl.is_empty(), "{name}：整局零动作");
        // 逐 id 直方图（诊断面：语料机上一眼看出哪个 id 与表争执）
        let mut hist = std::collections::BTreeMap::new();
        for t in tl.iter() {
            *hist.entry(t.action.id).or_insert(0usize) += 1;
        }
        let top: Vec<String> = hist
            .iter()
            .map(|(&id, &n)| format!("{id:#04x}×{n}"))
            .collect();
        eprintln!("{name}：{} 动作，{}", tl.len(), top.join(" "));
        // 真实对局必有选框/技能面动作（0x16 改选是 APM 大头）
        assert!(
            hist.contains_key(&0x16) || hist.contains_key(&0x10),
            "{name}：无改选/技能动作——长度表可疑"
        );
        parsed += 1;
    }
    assert!(parsed >= 1, "至少一局真语料应参与动作定案，实际 {parsed}");
}

/// 0x6B gamecache 同步记录结构锁（真 1.26 语料定案的合成复刻）：
/// **3×cstr + 4 字节值**（missionKey/key/存档键三元组 + u32/4CC 值），
/// 一条动作一条记录、成串出现。样例字节逐位取自 NEVERMORE 局
/// ms=765 块（31 字节 = 两记录恰好耗尽）与 ms=1344 块的 "dr.x" 形——
/// 语料缺席环境也能锁住布局，语料在场则双局「恰好耗尽」另证
#[test]
fn sync_record_splits_key_and_value() {
    // 形一：短串三元组 "U","A","__0x0244__" + u32 12（ms=765 块首记录）
    let mut block = vec![0x6B];
    block.extend_from_slice(b"\x55\x00\x41\x00__0x0244__\x00\x0c\x00\x00\x00");
    // 形二："dr.x","Data","Modeimsp" + u32 1（ms=1344 块首记录）
    block.push(0x6B);
    block.extend_from_slice(b"dr.x\x00Data\x00Modeimsp\x00\x01\x00\x00\x00");
    block.push(0x01); // 尾随暂停——切分点错即两败俱伤
    let acts = parse_actions(&block).expect("同步记录应可切分");
    assert_eq!(acts.len(), 3);
    assert_eq!(acts[0].payload.len(), 19, "U(2)+A(2)+__0x0244__(11)+值(4)");
    assert_eq!(
        acts[1].payload.len(),
        23,
        "dr.x(5)+Data(5)+Modeimsp(9)+值(4)"
    );
    // 形一的三个串与值逐段可解（切分口径：串到终止符、值固定 4 字节）
    let p = acts[0].payload;
    let (s1, r1) = p.split_at(2);
    let (s2, r2) = r1.split_at(2);
    let (s3, r3) = r2.split_at(11);
    assert_eq!(
        (s1, s2, s3),
        (&b"U\0"[..], &b"A\0"[..], &b"__0x0244__\0"[..])
    );
    assert_eq!(r3, &[0x0c, 0x00, 0x00, 0x00]);
    assert_eq!(acts[2].id, 0x01);
}
