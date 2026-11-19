//! E-0214 记录侧编排测试（刀C）：命令 0x1b→TempReplay.w3g 开录→块追加→
//! 头落盘→LastReplay.w3g 落位 静态全序 + W3gBuilder/严格读侧 round-trip。
//!
//! 预期权威（全部在库，零新取证）：
//! - E-0214 事实③（记录链五步序：FUN_6f3098d0 命令 0x1b 触发 → FUN_6f2f3050
//!   游标 0x44 头先行 → FUN_6f2f2a80 块追加 → FUN_6f2f2c40 头落盘 →
//!   FUN_6f3122c0 Replay\LastReplay.w3g 落位+SetRecordState(0)+复位块）；
//! - E-0219 定谳①②（外层帧写序三原语 [子码][N u16][载荷]；载荷内层=泵批次链
//!   [发送者键][命令流长 u16][命令流]）；
//! - 尾块部分量形态锚：真档 LastReplay（sha256 e13d5b0b…）blk1 3360/8192。
//!
//! 边界：deflate 压缩块沿留（存储态合法）；块 0 游戏信息块格式未证不伪造
//! （E-0219 未决③）；逐 tick 驱动/真档对拍=K4 他机（E-0214 环境阻塞#3）。
//! 落盘一律走系统临时目录（仓内零写）。

use std::path::{Path, PathBuf};

use war3::replay::{
    next_batch, next_load_group, parse, walk_frames, BatchInput, GameCreateInfo, RecordError,
    RecordOutcome, RecordPhase, Recorder, RecorderState, W3gBuilder, LAST_REPLAY_DIR,
    LAST_REPLAY_NAME, MAGIC_PX3W, SUBCODE_TIME_EVENT, SUBCODE_TIME_SLOT, TEMP_REPLAY_FILE, VERSION,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// war3.mpq 档内 (2)BootyBay.w3m 提取到临时盘（与 game_session_e0212 同法）。
fn booty_path(tag: &str) -> PathBuf {
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("replay_record_e0214_booty_{tag}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

/// 测 1 块 0 期望字节（两帧：0x1f 双批次 15B + 0x1e 空载荷 3B）。
fn expected_block0() -> Vec<u8> {
    [
        0x1f, 0x0c, 0x00, // 帧1 头：子码 0x1f / N=12
        0x01, 0x04, 0x00, 0x75, 0x02, 0x00, 0x01, // 批1：键 01/len 4/命令流
        0x02, 0x02, 0x00, 0x22, 0x04, // 批2：键 02/len 2/命令流
        0x1e, 0x00, 0x00, // 帧2：子码 0x1e / N=0
    ]
    .to_vec()
}

/// 测 1 块 1 期望字节（收尾残量帧：0x1f 单批次 9B）。
fn expected_block1() -> Vec<u8> {
    [
        0x1f, 0x06, 0x00, // 帧头：子码 0x1f / N=6
        0x03, 0x03, 0x00, 0x6d, 0x00, 0x22, // 批：键 03/len 3/命令流
    ]
    .to_vec()
}

/// 五步全序 + 严格读侧 round-trip（纯内存三层：帧流→存储态块→容器字节）
/// + Recorder 内部即用 W3gBuilder 的逐字节等值（头落盘序复用刀10 面）。
#[test]
fn recorder_static_order_and_roundtrip() {
    let mut rec = Recorder::new();
    assert_eq!(rec.state(), RecorderState::Idle);
    rec.begin(None, 0x1b, MAGIC_PX3W, true).expect("开录");

    // 块 0：双批次 0x1f 帧 + 空载荷 0x1e 帧 → 显式封块。
    rec.push_command_batch(
        SUBCODE_TIME_SLOT,
        &[
            BatchInput {
                sender_key: 0x01,
                commands: &[0x75, 0x02, 0x00, 0x01],
            },
            BatchInput {
                sender_key: 0x02,
                commands: &[0x22, 0x04],
            },
        ],
    )
    .expect("批次帧 1");
    rec.push_frame(SUBCODE_TIME_EVENT, &[]).expect("空载荷帧");
    assert_eq!(rec.current_len(), 18);
    assert_eq!(rec.seal_block().unwrap(), 0, "块序号 0");

    // 块 1：单批次帧，不显式封（收尾残量自动成尾块——真档尾块部分量形态）。
    rec.push_command_batch(
        SUBCODE_TIME_SLOT,
        &[BatchInput {
            sender_key: 0x03,
            commands: &[0x6d, 0x00, 0x22],
        }],
    )
    .expect("批次帧 2");

    let outcome = rec.finish().expect("收尾");
    assert_eq!(rec.state(), RecorderState::Finalized);

    // 静态全序（五步+占位步）逐项。
    assert_eq!(
        rec.steps(),
        &[
            RecordPhase::Triggered,
            RecordPhase::TempOpened { temp_path: None },
            RecordPhase::BlockAppended {
                index: 0,
                bytes: 18
            },
            RecordPhase::BlockAppended { index: 1, bytes: 9 },
            RecordPhase::HeaderFlushed { data_pos: 111 },
            RecordPhase::SlicesFlushed,
            RecordPhase::Placed {
                blocks: 2,
                bytes: 111
            },
        ]
    );

    // 头终值全字段（0x44 + (8+18) + (8+9) = 111 = 0x6f；展开合计 18+9=27）。
    assert_eq!(outcome.blocks, 2);
    assert_eq!(outcome.bytes.len(), 111);
    assert_eq!(outcome.header.kind, 0x44);
    assert_eq!(outcome.header.sub_kind, 1);
    assert_eq!(outcome.header.magic, MAGIC_PX3W);
    assert_eq!(outcome.header.version, VERSION);
    assert_eq!(outcome.header.build, 0x8000_17ab, "构建旗标位形态");
    assert_eq!(outcome.header.n_blocks, 2);
    assert_eq!(outcome.header.data_pos, 111, "pos=尾位置");
    assert_eq!(outcome.header.field28, 27, "展开量合计");
    assert_eq!(outcome.temp_path, None);
    assert_eq!(outcome.last_replay_path, None);

    // 与 W3gBuilder 直装逐字节等值（Recorder 内部即用 builder——头落盘序复用）。
    let mut expect_builder = W3gBuilder::new();
    expect_builder.push_stored(&expected_block0());
    expect_builder.push_stored(&expected_block1());
    expect_builder.build_flag(true);
    assert_eq!(outcome.bytes, expect_builder.build(MAGIC_PX3W));

    // 严格读侧 round-trip：parse 全门（头 CRC/块目录双 crc16）→ 块明文逐字节。
    let r = parse(&outcome.bytes).expect("严格读侧接受收尾产物");
    assert_eq!(r.header, outcome.header, "头闭环");
    let p0 = r.blocks[0].plain().unwrap();
    assert_eq!(p0, expected_block0());
    let p1 = r.blocks[1].plain().unwrap();
    assert_eq!(p1, expected_block1());

    // 块明文消费链闭环：帧走查（E-0219 定谳①）→ 批次链走查（定谳②）。
    let frames = walk_frames(&p0, 0);
    assert_eq!(frames.len(), 2);
    let (h0, pay0, end0) = &frames[0];
    assert_eq!((h0.subcode, h0.payload_len), (SUBCODE_TIME_SLOT, Some(12)));
    assert_eq!(pay0.len, 12);
    assert_eq!(*end0, 15);
    let (b0, mid) = next_batch(pay0.bytes, 0).unwrap();
    assert_eq!(
        (b0.sender_key, b0.len, b0.commands),
        (0x01, 4, &[0x75u8, 0x02, 0x00, 0x01][..])
    );
    let (b1, end_batches) = next_batch(pay0.bytes, mid).unwrap();
    assert_eq!(
        (b1.sender_key, b1.len, b1.commands),
        (0x02, 2, &[0x22u8, 0x04][..])
    );
    assert_eq!(end_batches, pay0.bytes.len(), "批次链全耗");
    assert!(next_batch(pay0.bytes, end_batches).is_none());
    let (h1, pay1, end1) = &frames[1];
    assert_eq!((h1.subcode, h1.payload_len), (SUBCODE_TIME_EVENT, Some(0)));
    assert_eq!(pay1.bytes, &[][..]);
    assert_eq!(*end1, 18);
    let frames1 = walk_frames(&p1, 0);
    assert_eq!(frames1.len(), 1);
    assert_eq!(frames1[0].0.subcode, SUBCODE_TIME_SLOT);
    let (tb, tend) = next_batch(frames1[0].1.bytes, 0).unwrap();
    assert_eq!(
        (tb.sender_key, tb.len, tb.commands),
        (0x03, 3, &[0x6du8, 0x00, 0x22][..])
    );
    assert_eq!(tend, frames1[0].1.bytes.len());
}

/// 触发门与状态机门：非 0x1b 不开录（FUN_6f3098d0 门左支同形）；各状态违例、
/// 帧子码未证门、空块门、N/len 域门、收尾一次性。
#[test]
fn recorder_state_and_gate_errors() {
    // 未开录即写/收尾：状态门。
    let mut rec = Recorder::new();
    assert_eq!(
        rec.push_frame(SUBCODE_TIME_SLOT, &[0x6d, 0x00]),
        Err(RecordError::State(RecorderState::Idle))
    );
    assert_eq!(
        rec.finish().map(|o: RecordOutcome| o.blocks),
        Err(RecordError::State(RecorderState::Idle))
    );
    // 触发门：命令字节 != 0x1b 不开录（状态保持 Idle，可再试）。
    assert_eq!(
        rec.begin(None, 0x1a, MAGIC_PX3W, false),
        Err(RecordError::NotTriggerCommand(0x1a))
    );
    assert_eq!(rec.state(), RecorderState::Idle);
    rec.begin(None, 0x1b, MAGIC_PX3W, false).expect("重试开录");
    // 已开录再 begin：状态门。
    assert_eq!(
        rec.begin(None, 0x1b, MAGIC_PX3W, false),
        Err(RecordError::State(RecorderState::Recording))
    );
    // 帧子码未证门（E-0219 UNPROVEN u2：仅 0x1e/0x1f 文法定谳）。
    assert_eq!(
        rec.push_frame(0x22, &[0x04, 0x5b]),
        Err(RecordError::UnprovenFrame(0x22))
    );
    // 空块门。
    assert_eq!(rec.seal_block(), Err(RecordError::EmptyBlock));
    // N 域/len 域 u16 界。
    let huge = vec![0u8; 0x1_0000];
    assert_eq!(
        rec.push_frame(SUBCODE_TIME_SLOT, &huge),
        Err(RecordError::PayloadTooLarge(0x1_0000))
    );
    assert_eq!(
        rec.push_command_batch(
            SUBCODE_TIME_SLOT,
            &[BatchInput {
                sender_key: 0x01,
                commands: &huge,
            }]
        ),
        Err(RecordError::BatchTooLarge(0x1_0000))
    );
    // 收尾一次性：成功一次后复收/再写皆状态门。
    rec.push_frame(SUBCODE_TIME_EVENT, &[]).unwrap();
    rec.finish().expect("收尾");
    assert_eq!(
        rec.finish().map(|o| o.blocks),
        Err(RecordError::State(RecorderState::Finalized))
    );
    assert_eq!(
        rec.push_frame(SUBCODE_TIME_EVENT, &[]),
        Err(RecordError::State(RecorderState::Finalized))
    );
    assert_eq!(
        rec.seal_block(),
        Err(RecordError::State(RecorderState::Finalized))
    );
}

/// 块宽门（csize/usize 字段 u16 域）与零块收尾合法性（不伪造门：n_blocks=0
/// 容器严格读侧可解；引擎真档恒 ≥1 块，但块 0 游戏信息块格式未证不伪造）。
///
/// 2026-11-15 块宽刀更新：自动封块（8192 满块）落地后，累积超 u16 域的
/// 旧行为（显式 `seal_block` 报 `BlockTooLarge`）在公共流程**不可达**——
/// 推帧即按 8192 切分（含单帧超块宽的多次切分），`current` 恒 <8192；
/// `BlockTooLarge` 门保留为域文档（csize/usize u16 域）的防御性断言。
#[test]
fn recorder_block_size_and_zero_block_edges() {
    use war3::replay::RECORD_BLOCK_WIDTH;

    let mut rec = Recorder::new();
    rec.begin(None, 0x1b, MAGIC_PX3W, false).unwrap();
    // 两帧各 0x8000 载荷（单帧 3+0x8000=32771 已超块宽）：自动封块逐段切分。
    rec.push_frame(SUBCODE_TIME_SLOT, &vec![0u8; 0x8000])
        .unwrap();
    rec.push_frame(SUBCODE_TIME_SLOT, &vec![0u8; 0x8000])
        .unwrap();
    let total = 2 * (3 + 0x8000);
    let full = total / RECORD_BLOCK_WIDTH;
    let rest = total % RECORD_BLOCK_WIDTH;
    assert_eq!(rec.block_count(), full, "满块自动封（含单帧多次切分）");
    assert_eq!(rec.current_len(), rest, "残量恒 < 块宽（u16 域安全）");
    // 残量显式封块：合法（提前封块面），非 BlockTooLarge（不可达路径）。
    assert_eq!(rec.seal_block().unwrap(), full);
    let outcome = rec.finish().expect("收尾");
    let r = parse(&outcome.bytes).expect("严格读侧");
    assert_eq!(r.blocks.len(), full + 1);
    for (i, b) in r.blocks.iter().enumerate() {
        let expect = if i < full { RECORD_BLOCK_WIDTH } else { rest };
        assert_eq!(b.entry.c_size as usize, expect, "块{i} csize");
        assert_eq!(b.entry.u_size as usize, expect, "块{i} usize");
    }
    assert_eq!(r.header.field28 as usize, total, "展开量合计=帧流全长");

    // 零提交收尾：合法容器（0 块、纯头 0x44B）。
    let mut rec = Recorder::new();
    rec.begin(None, 0x1b, MAGIC_PX3W, false).unwrap();
    let outcome = rec.finish().expect("零块收尾");
    assert_eq!(outcome.blocks, 0);
    assert_eq!(outcome.bytes.len(), 0x44);
    let r = parse(&outcome.bytes).expect("零块容器严格读侧可解");
    assert_eq!(r.header.n_blocks, 0);
    assert_eq!(r.blocks.len(), 0);
    assert_eq!(
        rec.steps(),
        &[
            RecordPhase::Triggered,
            RecordPhase::TempOpened { temp_path: None },
            RecordPhase::HeaderFlushed { data_pos: 0x44 },
            RecordPhase::SlicesFlushed,
            RecordPhase::Placed {
                blocks: 0,
                bytes: 0x44
            },
        ],
        "零块收尾无 BlockAppended 步"
    );
}

/// 落盘原语（可选层）：开录建 TempReplay.w3g（0x44 头空间先行）→ 逐封块追加
/// → 收尾头回写 → 落位 Replay\LastReplay.w3g（TempReplay 迁出）；盘上字节与
/// 内存产物逐字节同；二次录制覆盖既有 LastReplay（真机每局重写形态）。
#[test]
fn recorder_disk_primitive_in_temp_dir() {
    let dir = std::env::temp_dir().join("replay_record_e0214_disk");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("临时目录");

    let mut rec = Recorder::new();
    rec.begin(Some(&dir), 0x1b, MAGIC_PX3W, true)
        .expect("开录（落盘）");
    let temp = dir.join(TEMP_REPLAY_FILE);
    let on_disk = std::fs::read(&temp).expect("TempReplay 已建");
    assert_eq!(on_disk.len(), 0x44, "游标 0x44 头先行：头空间预留");
    assert!(
        on_disk.iter().all(|&b| b == 0),
        "头内容未落（头落盘在收尾）"
    );

    // 单批次帧 → 显式封块：盘上=目录项+数据追加，头区仍零。
    rec.push_command_batch(
        SUBCODE_TIME_SLOT,
        &[BatchInput {
            sender_key: 0x01,
            commands: &[0x75, 0x01, 0xaa],
        }],
    )
    .unwrap();
    let frame = [0x1f, 0x06, 0x00, 0x01, 0x03, 0x00, 0x75, 0x01, 0xaa];
    rec.seal_block().unwrap();
    let on_disk = std::fs::read(&temp).unwrap();
    assert_eq!(on_disk.len(), 0x44 + 8 + frame.len());
    assert!(on_disk[..0x44].iter().all(|&b| b == 0), "头区仍预留");
    // 中段追加段与严格块序同构（目录项+数据）＝builder 全量输出的块段。
    let mut b = W3gBuilder::new();
    b.push_stored(&frame);
    b.build_flag(true);
    let full = b.build(MAGIC_PX3W);
    assert_eq!(&on_disk[0x44..], &full[0x44..], "追加段=目录项+数据");

    // 收尾：头回写 + 落位。
    let outcome = rec.finish().expect("收尾");
    assert!(!temp.exists(), "TempReplay 已迁出");
    let last = dir.join(LAST_REPLAY_DIR).join(LAST_REPLAY_NAME);
    let on_disk_last = std::fs::read(&last).expect("LastReplay 落位");
    assert_eq!(on_disk_last, outcome.bytes, "盘上=内存产物逐字节同");
    assert_eq!(outcome.last_replay_path.as_deref(), Some(last.as_path()));
    let r = parse(&on_disk_last).expect("落位文件严格读侧全门");
    assert_eq!(r.header, outcome.header);
    assert_eq!(r.blocks[0].plain().unwrap(), frame);

    // 二次录制覆盖既有 LastReplay。
    let mut rec2 = Recorder::new();
    rec2.begin(Some(&dir), 0x1b, MAGIC_PX3W, true).unwrap();
    rec2.push_command_batch(
        SUBCODE_TIME_SLOT,
        &[BatchInput {
            sender_key: 0x02,
            commands: &[0x6d, 0x00],
        }],
    )
    .unwrap();
    let outcome2 = rec2.finish().expect("二次收尾");
    assert_eq!(outcome2.bytes.len(), 0x44 + 8 + 8, "覆盖为新一局");
    assert_eq!(
        std::fs::read(&last).unwrap().len(),
        outcome2.bytes.len(),
        "既有 LastReplay 被覆盖"
    );

    // 清理（目标文件逐个删，不递归 shell）。
    let _ = std::fs::remove_file(&last);
    let _ = std::fs::remove_file(&temp);
    let _ = std::fs::remove_dir(dir.join(LAST_REPLAY_DIR));
    let _ = std::fs::remove_dir(&dir);
}

/// 会话接点（只加调用面）：Booty Bay 会话 开录→提交命令记录→退出链不受扰→
/// 结束落盘；产物全闭环；未开录/重复收尾的错误面。
#[test]
fn session_record_surface() {
    let tmp = booty_path("rec");
    let replay_dir = std::env::temp_dir().join("replay_record_e0214_session");
    let _ = std::fs::remove_dir_all(&replay_dir);
    std::fs::create_dir_all(&replay_dir).expect("录像临时目录");

    let mut session =
        match war3::game_session::LoadSession::new(&tmp, war3::game_session::LoadPolicy::default())
            .run()
        {
            war3::game_session::StartOutcome::Started(s) => s,
            other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
        };
    let _ = std::fs::remove_file(&tmp);

    // 未开录：提交/收尾=状态门。
    assert_eq!(
        session.record_command_batch(SUBCODE_TIME_SLOT, 0x01, &[0x75]),
        Err(RecordError::State(RecorderState::Idle))
    );
    assert!(matches!(
        session.finish_replay_record(),
        Err(RecordError::State(_))
    ));
    // 触发门不中：不开录（记录器不装）。
    session
        .start_replay_record(0x1a, MAGIC_PX3W, true, None)
        .unwrap_err();
    assert!(session.replay_recorder().is_none());
    // 开录（真档位形：PX3W + 构建旗标位）。
    session
        .start_replay_record(0x1b, MAGIC_PX3W, true, Some(replay_dir.clone()))
        .expect("会话开录");
    assert_eq!(
        session.replay_recorder().unwrap().state(),
        RecorderState::Recording
    );

    // 两个 tick 的命令批次记录（会话面无显式封块：收尾残量自动成尾块）。
    session
        .record_command_batch(SUBCODE_TIME_SLOT, 0x01, &[0x75, 0x01, 0xaa])
        .unwrap();
    session
        .record_command_batch(SUBCODE_TIME_SLOT, 0x02, &[0x6d, 0x00, 0x22, 0x04])
        .unwrap();

    // 录制不扰既有输入面：退出链照常（引擎终点带另挂，产品面显式收口）。
    assert_eq!(
        session.submit(war3::game_session::SessionCommand::ExitToMenu),
        war3::game_session::CommandResult::Exited(vec![
            war3::glue::ingame::Phase::Ending,
            war3::glue::ingame::Phase::ScoreScreen,
            war3::glue::ingame::Phase::BackToGlue
        ])
    );

    // 结束落盘：LastReplay 落位临时目录 + 全闭环。
    let outcome = session.finish_replay_record().expect("会话收尾落盘");
    assert_eq!(outcome.blocks, 1, "未显式封块：残量单块");
    let last = replay_dir.join(LAST_REPLAY_DIR).join(LAST_REPLAY_NAME);
    assert_eq!(outcome.last_replay_path.as_deref(), Some(last.as_path()));
    let on_disk = std::fs::read(&last).expect("LastReplay 落位");
    assert_eq!(on_disk, outcome.bytes);
    let r = parse(&on_disk).expect("严格读侧全门");
    assert_eq!(r.header.version, VERSION);
    assert_eq!(r.header.build, 0x8000_17ab);
    let plain0 = r.blocks[0].plain().unwrap();
    let frames = walk_frames(&plain0, 0);
    assert_eq!(frames.len(), 2, "两 tick 各一帧");
    let (tb0, e0) = next_batch(frames[0].1.bytes, 0).unwrap();
    assert_eq!(
        (tb0.sender_key, tb0.len, tb0.commands),
        (0x01, 3, &[0x75u8, 0x01, 0xaa][..])
    );
    assert_eq!(e0, frames[0].1.bytes.len());
    let (tb1, e1) = next_batch(frames[1].1.bytes, 0).unwrap();
    assert_eq!(
        (tb1.sender_key, tb1.len, tb1.commands),
        (0x02, 4, &[0x6du8, 0x00, 0x22, 0x04][..])
    );
    assert_eq!(e1, frames[1].1.bytes.len());
    assert_eq!(
        session.replay_recorder().unwrap().state(),
        RecorderState::Finalized
    );
    // 复收=状态门（Finalized 一次性）。
    assert!(matches!(
        session.finish_replay_record(),
        Err(RecordError::State(RecorderState::Finalized))
    ));

    // 清理。
    let _ = std::fs::remove_file(&last);
    let _ = std::fs::remove_dir(replay_dir.join(LAST_REPLAY_DIR));
    let _ = std::fs::remove_dir(&replay_dir);
}

/// 块宽 8192 自动封块（E-0230 增补3/4 消费，2026-11-15 刀）：帧累积跨
/// [`RECORD_BLOCK_WIDTH`] → 自动封满块（存储态 csize=usize=8192——真档
/// usize=8192 满块形态）+**帧跨界切半**（runA2 0x1f 帧头/runA3 记录体切半
/// 实证：块=明文 8192 分段非记录边界）+残量缓冲不落盘；收尾残量成部分量
/// 尾块（LastReplay blk1 3360/8192 形态）。块界驱动站点未证（E-0214 未决①）
/// ——产品面=固定阈值承载（语料形态对合）。
///
/// 语料锚：三档原版 TempReplay（git 在册 `evidence/experiments/e0230-rt/`）
/// 块目录 usize 恒 8192（头区全零中间态——目录自 0x44 起，E-0230 增补1）。
#[test]
fn block_width_auto_seal_corpus_shape() {
    use war3::replay::RECORD_BLOCK_WIDTH;

    // ── 语料锚：三档原版 TempReplay 块0 usize==8192（与测试常量单一源对合）。──
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../evidence/experiments/e0230-rt");
    for name in [
        "runA-vis2-TempReplay.w3g",
        "runA2-TempReplay.w3g",
        "runA3-TempReplay.w3g",
    ] {
        let p = corpus.join(name);
        assert!(p.exists(), "缺语料 {name}（git 在册，勿清）");
        let buf = std::fs::read(&p).expect("语料读取");
        let usize0 = u16::from_le_bytes([buf[0x44 + 2], buf[0x44 + 3]]) as usize;
        assert_eq!(usize0, RECORD_BLOCK_WIDTH, "{name} 块0 usize 语料锚=8192");
    }

    // ── 自动封块主链（纯内存；确定性图案）。──
    let payload1: Vec<u8> = (0..8000u32).map(|i| (i & 0xff) as u8).collect();
    let payload2: Vec<u8> = (0..1000u32).map(|i| ((i * 7) & 0xff) as u8).collect();
    let mut rec = Recorder::new();
    rec.begin(None, 0x1b, MAGIC_PX3W, false).expect("开录");
    // 帧 1（0x1f/N=8000）：current=8003 < 8192 不封。
    rec.push_frame(SUBCODE_TIME_SLOT, &payload1).expect("帧 1");
    assert_eq!(rec.block_count(), 0, "未满块宽不封");
    assert_eq!(rec.current_len(), 8003);
    // 帧 2（0x1e/N=1000）：current=9006 ≥ 8192 → 自动封 8192（帧 2 载荷切半
    // 跨界），残量 814 留缓冲（不落盘=记录期形态）。
    rec.push_frame(SUBCODE_TIME_EVENT, &payload2).expect("帧 2");
    assert_eq!(rec.block_count(), 1, "满块宽自动封");
    assert_eq!(rec.current_len(), 9006 - RECORD_BLOCK_WIDTH);
    assert_eq!(
        rec.steps()[2],
        RecordPhase::BlockAppended {
            index: 0,
            bytes: RECORD_BLOCK_WIDTH
        },
        "自动封块留痕（步序 0/1=Triggered/TempOpened）"
    );

    let outcome = rec.finish().expect("收尾");
    assert_eq!(rec.state(), RecorderState::Finalized);
    assert_eq!(outcome.blocks, 2, "满块+残量尾块");

    // 严格读侧 round-trip：满块 csize=usize=8192（存储态）+尾块部分量 814。
    let r = parse(&outcome.bytes).expect("严格读侧接受");
    assert_eq!(r.blocks[0].entry.c_size as usize, RECORD_BLOCK_WIDTH);
    assert_eq!(r.blocks[0].entry.u_size as usize, RECORD_BLOCK_WIDTH);
    assert_eq!(r.blocks[1].entry.c_size as usize, 814);
    assert_eq!(r.blocks[1].entry.u_size as usize, 814);
    assert_eq!(r.header.field28 as usize, 9006, "展开量合计=帧流全长");

    // ── 明文拼接 round-trip：块=明文分段非记录边界（跨界重组还原帧流）。──
    let p0 = r.blocks[0].plain().unwrap();
    let p1 = r.blocks[1].plain().unwrap();
    let mut joined = p0.clone();
    joined.extend_from_slice(&p1);
    let mut expect = vec![SUBCODE_TIME_SLOT];
    expect.extend_from_slice(&8000u16.to_le_bytes());
    expect.extend_from_slice(&payload1);
    expect.push(SUBCODE_TIME_EVENT);
    expect.extend_from_slice(&1000u16.to_le_bytes());
    expect.extend_from_slice(&payload2);
    assert_eq!(joined, expect, "拼接明文=逐帧写序原流");
    // 跨界帧走查形态（真档同款）：块 0 单独走查——帧 1 完整、帧 2 头在界内
    // 但载荷不足 → 截断即止（walk 不到帧 2）；拼接流走查两帧全量还原。
    let frames0 = walk_frames(&p0, 0);
    assert_eq!(frames0.len(), 1, "块 0 单独走查=帧 1（帧 2 切半跨界）");
    assert_eq!(frames0[0].0.payload_len, Some(8000));
    let frames_all = walk_frames(&joined, 0);
    assert_eq!(frames_all.len(), 2);
    assert_eq!(frames_all[1].0.subcode, SUBCODE_TIME_EVENT);
    assert_eq!(frames_all[1].1.bytes, &payload2[..]);

    // ── 确定性：同输入两跑容器字节逐位同值。──
    let mut rec2 = Recorder::new();
    rec2.begin(None, 0x1b, MAGIC_PX3W, false).expect("开录 2");
    rec2.push_frame(SUBCODE_TIME_SLOT, &payload1).unwrap();
    rec2.push_frame(SUBCODE_TIME_EVENT, &payload2).unwrap();
    let outcome2 = rec2.finish().expect("收尾 2");
    assert_eq!(outcome.bytes, outcome2.bytes, "确定性字节");
    assert_eq!(rec2.steps(), rec.steps(), "五步序留痕确定");
}

/// w36 R18：0x22 回声写方（push_round_hash）——真档主流 11B 周期形态对齐。
/// 引擎面（E-0219 增补二 u9）：0x1f 帧后 [env+0x1c64] 回合哈希 dword 经
/// CDataStoreCache<97> 落 [0x22][04][hash LE]；哈希值=宿主显式供给
/// （FUN_6f3130c0 五项 rotl3 折叠=运行期域，公式在档）。
#[test]
fn recorder_round_hash_echo_true_form() {
    let mut rec = Recorder::new();
    rec.begin(None, 0x1b, MAGIC_PX3W, true).expect("开录");
    let hashes = [0x8c01_701fu32, 0x0264_9ecb, 0x071d_abac];
    // 三周期：[1f|02 00|6d 00][22 04 hash LE]=11B/周期（E-0230 增补6 主流形态）。
    for (i, hash) in hashes.iter().enumerate() {
        rec.push_frame(SUBCODE_TIME_SLOT, &[0x6d, 0x00])
            .expect("周期帧");
        rec.push_round_hash(*hash).expect("0x22 回声");
        assert_eq!(rec.current_len(), (i + 1) * 11);
    }
    let outcome = rec.finish().expect("收尾");
    let r = parse(&outcome.bytes).expect("严格读侧");
    let plain = r.plaintext().expect("跨块明文");
    assert_eq!(plain.len(), 33);
    for (i, expect) in hashes.iter().enumerate() {
        let c = &plain[i * 11..i * 11 + 11];
        assert_eq!(&c[..5], &[0x1f, 0x02, 0x00, 0x6d, 0x00][..], "周期帧头");
        assert_eq!(&c[5..7], &[0x22, 0x04][..], "回声头");
        assert_eq!(&c[7..11], &expect.to_le_bytes()[..], "hash LE 快照");
    }
    // 走查读回（typed 全表+装载极性）：组 1=[1f]；后续组=[0x22][1f]。
    let g1 = next_load_group(&plain, 0);
    assert_eq!(
        (g1.frames.len(), g1.others.len(), g1.end, g1.stop),
        (1, 0, 5, None),
        "首组=单 0x1f 含尾退出"
    );
    for i in 1..3 {
        let g = next_load_group(&plain, (i - 1) * 11 + 5);
        assert_eq!(
            (
                g.others.iter().map(|o| o.subcode).collect::<Vec<_>>(),
                g.frames.len(),
                g.stop
            ),
            (vec![0x22], 1, None),
            "周期 i={i} 组=[0x22][1f]"
        );
    }
}

/// w36 R19：块 0 typed 前缀写方——真档首组 [0x10][0x19][0x1a][0x1b][0x1c]
/// [0x1f₁] 形态对齐（E-0219 增补 typed 全表写侧对偶；真档计数见
/// e0219h-typed-walk.py 探针）。
#[test]
fn recorder_block0_typed_prefix_true_form() {
    let mut rec = Recorder::new();
    rec.begin(None, 0x1b, MAGIC_PX3W, true).expect("开录");
    let info = GameCreateInfo {
        dword1: 1,
        byte1: 1,
        str1: "WorldEdit",
        blob4: &[0x00],
        str5: "当局域内的游戏",
        str6: "",
        str7: "slot-settings-blob-sample",
        dword8: 12,
        dword9: 9,
        dword10: 0x0135_f758,
    };
    rec.push_game_create(&info).expect("0x10");
    rec.push_slot_blob(&[0x60, 0x01, 0x64, 0x00, 0xff])
        .expect("0x19");
    rec.push_typed_dword(0x1a, 1).expect("0x1a");
    rec.push_typed_dword(0x1b, 1).expect("0x1b");
    rec.push_typed_dword(0x1c, 1).expect("0x1c");
    rec.push_frame(SUBCODE_TIME_SLOT, &[0x64, 0x00])
        .expect("首帧");
    let outcome = rec.finish().expect("收尾");
    let r = parse(&outcome.bytes).expect("严格读侧");
    let plain = r.plaintext().expect("跨块明文");
    // 首组走查（typed 全表+装载极性）：五 typed 记录+首帧含尾退出。
    let g = next_load_group(&plain, 0);
    assert_eq!(
        g.others.iter().map(|o| o.subcode).collect::<Vec<_>>(),
        vec![0x10, 0x19, 0x1a, 0x1b, 0x1c],
        "块 0 typed 前缀五记录（真档首组形态）"
    );
    assert_eq!((g.frames.len(), g.stop, g.end), (1, None, plain.len()));
    // 0x10 体字节锚（读器 6f83e290 文法逐段）。
    let o10 = &plain[..g.others[0].len];
    assert_eq!(o10[0], 0x10);
    assert_eq!(&o10[1..5], &1u32.to_le_bytes()[..], "dword1");
    assert_eq!(o10[5], 1, "byte1");
    assert_eq!(&o10[6..16], b"WorldEdit ", "str1 cstr16");
    assert_eq!(&o10[16..18], &[1, 0x00], "blob4 len=1+data");
    let tail = &o10[g.others[0].len - 12..];
    assert_eq!(&tail[..4], &12u32.to_le_bytes()[..], "dword8");

    // 门面：cap 越限/内嵌 NUL/子码域外/0x19 越限。
    let mut bad = info.clone();
    bad.str1 = "0123456789abcdefg"; // 17>16
    let mut r2 = Recorder::new();
    r2.begin(None, 0x1b, MAGIC_PX3W, true).expect("开录");
    assert!(matches!(
        r2.push_game_create(&bad),
        Err(RecordError::InvalidTypedBody(_))
    ));
    let mut bad2 = info.clone();
    bad2.blob4 = &[0u8; 9]; // 9>8
    assert!(matches!(
        r2.push_game_create(&bad2),
        Err(RecordError::InvalidTypedBody(_))
    ));
    let mut bad3 = info.clone();
    bad3.str6 = "a b"; // 内嵌 NUL
    assert!(matches!(
        r2.push_game_create(&bad3),
        Err(RecordError::InvalidTypedBody(_))
    ));
    assert!(matches!(
        r2.push_typed_dword(0x1d, 1),
        Err(RecordError::InvalidTypedBody(_))
    ));
    assert!(matches!(
        r2.push_slot_blob(&[0u8; 0x81]),
        Err(RecordError::InvalidTypedBody(_))
    ));
}
