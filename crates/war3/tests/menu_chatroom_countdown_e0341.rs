//! E-0341 屏 11 对局开始倒计时承载公开契约与真语料验收套件（COUNTDOWN-W R204，
//! 2026-12-12；与 `menuflow::lan::tests::e2e_t11` 运行期链互补——本件＝公开
//! 转录面＋字节锚＋语料锚，零 REA job）。
//!
//! 权威面＝`docs/evidence/e0341.md` 事实③④；验收向量＝
//! `evidence/summaries/menu-ev22-countdown-face.txt`（53/53 PASS 双跑同哈希
//! `0ac8e21fe4c8a656…`，C 节 tick 体字节锚＋D 节常量族＋E 节注册表锚＋H 节
//! MPQ 语料面逐行摘抄）；模型来源＝`evidence/parsers/probe_menu_ev22_countdown_face.py`。
//! 钉值机械引用／模型逐句转录；期望值机械摘自摘要，不取自本实现输出。
//!
//! UNPROVEN 边界（E-0341 未决④⑤⑥⑧＝登记不承载，见 countdown 档头）：
//! tag3 保险/case3 超时族、`[+0x218]`/`[+0x1f8]` 对象面、倒计时专用取消站。

mod common;

use std::path::Path;

use common::sha256;
use war3::glue::cases::{
    game_chatroom_case, COUNTDOWN_DISPATCH_SLOT4_REF, COUNTDOWN_OBSERVER_TABLE_HEAD,
    DISPATCH_GAME_CHATROOM, FN_COUNTDOWN_ARM, FN_COUNTDOWN_TICK, FN_COUNTDOWN_TIMEOUT,
};
use war3::menuflow::lan::countdown::{
    format_countdown_line, ChatroomCountdownState, CountdownTickOutcome, COUNTDOWN_BROADCAST_AT,
    COUNTDOWN_EVENT_AT, COUNTDOWN_ROUND_BIAS, COUNTDOWN_STEP_SECS, COUNTDOWN_TOTAL_SECS,
    TIMER_COUNTDOWN_KEY, TIMER_TICK_SOUND,
};
use war3::pe::PeImage;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn corpus_ready() -> bool {
    Path::new(CORPUS).join("War3.mpq").is_file()
}

/// T1 tick 体字节锚（摘要 C 节逐行）：0x6f2dd3d0..0x6f2dd50d 的 6 钉＋3 call
/// 目标＋D 节常量族 f32 直读（产品常量以位型对合）。
#[test]
fn t1_tick_body_byte_anchors_and_constant_family() {
    let dll_path = Path::new(CORPUS).join("Game.dll");
    let raw = std::fs::read(&dll_path).expect("read Game.dll");
    assert_eq!(
        hex(&sha256(&raw)),
        GAME_DLL_SHA256,
        "基准哈希（E-0341 档头）"
    );
    let pe = PeImage::parse(&raw).expect("parse Game.dll");
    let read_at = |va: u32, n: usize| -> Vec<u8> {
        let rva = pe
            .va_to_rva(va)
            .unwrap_or_else(|| panic!("VA {va:#x} below image base"));
        pe.read(rva, n)
            .unwrap_or_else(|| panic!("RVA {rva:#x} unmapped"))
            .to_vec()
    };
    // movss xmm1,[0x6f9654d8]（6.0f 总长）。
    assert_eq!(
        read_at(0x6f2d_d3e3, 8),
        [0xf3, 0x0f, 0x10, 0x0d, 0xd8, 0x54, 0x96, 0x6f],
        "0x6f2dd3e3 movss 锚（摘要 C 节）"
    );
    // jc 0x6f2dd434（剩余>0 tick 支；fall-through=完成支≤0）。
    assert_eq!(read_at(0x6f2d_d418, 2), [0x72, 0x1a], "0x6f2dd418 jc 锚");
    // call [eax+0x10c]（+0x218 对象＝未决⑤ 登记面）。
    assert_eq!(
        read_at(0x6f2d_d462, 6),
        [0xff, 0x90, 0x0c, 0x01, 0x00, 0x00],
        "0x6f2dd462 vt+0x10c 形锚"
    );
    // mov ecx,0x6f983110（TIMER_COUNTDOWN 名串）／0x6f983120（ChatroomTimerTick）。
    assert_eq!(
        read_at(0x6f2d_d496, 5),
        [0xb9, 0x10, 0x31, 0x98, 0x6f],
        "0x6f2dd496 名串锚"
    );
    assert_eq!(
        read_at(0x6f2d_d4dd, 5),
        [0xb9, 0x20, 0x31, 0x98, 0x6f],
        "0x6f2dd4dd 音名锚"
    );
    // 常量族 f32 直读（[0x6f9654d8]/[0x6f95fe7c]/[0x6f95ad98]/[0x6f950d88]/
    // [0x6f950d8c]；摘要 D 节）＝产品常量位型对合。
    let f32_at = |va: u32| -> f32 {
        let b = read_at(va, 4);
        f32::from_le_bytes([b[0], b[1], b[2], b[3]])
    };
    assert_eq!(
        f32_at(0x6f96_54d8).to_bits(),
        COUNTDOWN_TOTAL_SECS.to_bits(),
        "6.0f"
    );
    assert_eq!(
        f32_at(0x6f95_fe7c).to_bits(),
        COUNTDOWN_EVENT_AT.to_bits(),
        "3.0f"
    );
    assert_eq!(
        f32_at(0x6f95_ad98).to_bits(),
        COUNTDOWN_BROADCAST_AT.to_bits(),
        "2.0f"
    );
    assert_eq!(
        f32_at(0x6f95_0d88).to_bits(),
        COUNTDOWN_ROUND_BIAS.to_bits(),
        "0.5f"
    );
    assert_eq!(
        f32_at(0x6f95_0d8c).to_bits(),
        COUNTDOWN_STEP_SECS.to_bits(),
        "1.0f"
    );
}

/// T2 注册表锚＋case 表 join（摘要 E 节＋glue 单源）：分派器 VA、观察者接口表
/// slot4 数据引用与首槽 VA、case2/6/3 三行 handler=倒计时三体（本窗勘正后形）。
#[test]
fn t2_dispatch_table_anchors_and_case_join() {
    assert_eq!(
        DISPATCH_GAME_CHATROOM, 0x6f2d_1b70,
        "分派器 VA（E-0341 事实④）"
    );
    assert_eq!(
        COUNTDOWN_DISPATCH_SLOT4_REF, 0x6f98_2f88,
        "注册数据引用（表 slot4）"
    );
    assert_eq!(
        COUNTDOWN_OBSERVER_TABLE_HEAD, 0x6f98_2f78,
        "观察者接口表首槽（=0x6fa812b0，摘要 E 节）"
    );
    let c2 = game_chatroom_case(0x02).expect("case2 行");
    assert_eq!(c2.handler_va, FN_COUNTDOWN_TICK, "case2=倒计时 tick 体");
    let c6 = game_chatroom_case(0x06).expect("case6 行");
    assert_eq!(c6.handler_va, FN_COUNTDOWN_ARM, "case6=倒计时武装体");
    let c3 = game_chatroom_case(0x03).expect("case3 行");
    assert_eq!(c3.handler_va, FN_COUNTDOWN_TIMEOUT, "case3=倒计时超时支");
    assert_eq!(
        FN_COUNTDOWN_TICK, 0x6f2d_d3d0,
        "tick 体 VA（0x6f2dd3d0 起点即 case2 行）"
    );
    assert_eq!(FN_COUNTDOWN_ARM, 0x6f2d_3950, "武装体 VA（E-0341 事实③）");
    assert_eq!(
        FN_COUNTDOWN_TIMEOUT, 0x6f2d_59c0,
        "超时支 VA（体未逐＝未决④）"
    );
    assert_eq!(TIMER_COUNTDOWN_KEY, "TIMER_COUNTDOWN");
    assert_eq!(TIMER_TICK_SOUND, "ChatroomTimerTick");
}

/// T3 tick 链向量（摘要 C 节转录面）：5→4→3→2→1 五显示 tick＋第 6 tick 完成
/// 支；at_three/at_two 恰站序第 3/第 4；完成支 armed 置否＋counter=6.0。
#[test]
fn t3_tick_chain_vectors() {
    let mut cd = ChatroomCountdownState::default();
    cd.arm();
    let mut outs: Vec<CountdownTickOutcome> = Vec::new();
    for _ in 0..6 {
        outs.push(cd.tick());
    }
    let rounded: Vec<i32> = outs.iter().map(|o| o.remaining_rounded).collect();
    assert_eq!(rounded, [5, 4, 3, 2, 1, 0], "trunc(remaining+0.5f) 序");
    assert!(
        outs[2].at_three,
        "remaining==3.0f 恰第 3 tick（comiss 0x6f95fe7c）"
    );
    assert!(
        outs[3].at_two,
        "remaining==2.0f 恰第 4 tick（comiss 0x6f95ad98）"
    );
    assert_eq!(outs.iter().filter(|o| o.at_three).count(), 1);
    assert_eq!(outs.iter().filter(|o| o.at_two).count(), 1);
    assert!(!outs[..5].iter().any(|o| o.completed), "前五 tick 无完成支");
    assert!(
        outs[5].completed,
        "第 6 tick remaining=0 完成支（jc fall-through）"
    );
    assert!(
        !cd.armed && cd.counter == 6.0,
        "完成支＝armed 置否＋+0x1bc=6.0"
    );
    // 0.5f 偏置形：remaining=1.0 → trunc(1.5)=1（四舍五入秒的截断承载面）。
    let mut cd2 = ChatroomCountdownState::default();
    cd2.arm();
    let mut o = cd2.tick();
    for _ in 1..5 {
        o = cd2.tick();
    }
    assert_eq!(o.remaining_rounded, 1, "第 5 tick=1（非 2）");
}

/// T4 MPQ 语料面（摘要 H 节）：War3Patch.mpq GlobalStrings.fdf 的
/// TIMER_COUNTDOWN 行＝`|Cffff0000游戏将在|R%d|Cffff0000秒后开始…`（与
/// War3xLocal 行同 sha256 `c4cdd753…`）；UISounds.slk ChatroomTimerTick 行
/// 邻接 BattleNetTick.wav＋Sound\Interface\（Vol=80 列原文在档）。
#[test]
fn t4_corpus_timer_countdown_line_and_tick_sound_row() {
    if !corpus_ready() {
        println!("SKIP t4: corpus missing");
        return;
    }
    let crypt = war3::mpq::CryptTable::new();
    let patch = Path::new(CORPUS).join("War3Patch.mpq");
    let mut archive = war3::mpq::Archive::open(&patch).expect("War3Patch.mpq 打开");
    let fdf = archive
        .read_file(&crypt, b"UI\\FrameDef\\GlobalStrings.fdf")
        .expect("GlobalStrings.fdf 读");
    let text = String::from_utf8_lossy(&fdf);
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with(TIMER_COUNTDOWN_KEY))
        .expect("TIMER_COUNTDOWN 行在场（E-0341 事实④）");
    assert!(
        line.contains("|Cffff0000游戏将在|R%d|Cffff0000秒后开始…"),
        "War3Patch 行文本（行 sha256 c4cdd753… 同 War3xLocal）：{line}"
    );
    // UISounds.slk 生效带＝war3.mpq（E-0341 事实④ war3 行 Y8/35,835B
    // `b3b37427…`；War3x 行 Y9）；读取走语料域单源 [`war3::soundinfo::
    // SoundInfoTable`]（E-0279 装载带——columns X2 File/X3 Dir/X4 Volume 原文格）。
    let mut base =
        war3::mpq::Archive::open(&Path::new(CORPUS).join("war3.mpq")).expect("war3.mpq 打开");
    let uisounds = base
        .read_file(&crypt, war3::soundinfo::UISOUNDS_PATH.as_bytes())
        .expect("UISounds.slk 读");
    let ui = war3::soundinfo::SoundInfoTable::load(&uisounds).expect("UISounds 装载");
    let tick = ui
        .entry(TIMER_TICK_SOUND)
        .expect("ChatroomTimerTick 声名行在场（E-0341 事实④）");
    assert_eq!(
        tick.files,
        vec!["BattleNetTick.wav"],
        "File=BattleNetTick.wav（UISounds.slk 行）"
    );
    assert_eq!(tick.dir_base, "Sound\\Interface\\", "Directory 列");
    assert_eq!(tick.volume, "80", "Volume=80 列原文格（E-0341 事实④）");
}

/// T5 行格式化（Ordinal_578 %d 形）：语料形首 `%d` 换显示秒；miss 空串＝空行
/// （引擎 FUN_6f090b00 dest 清空面）。
#[test]
fn t5_format_countdown_line() {
    let corpus = "|Cffff0000游戏将在|R%d|Cffff0000秒后开始…";
    assert_eq!(
        format_countdown_line(corpus, 5),
        "|Cffff0000游戏将在|R5|Cffff0000秒后开始…",
        "首 %d 换 5"
    );
    assert_eq!(format_countdown_line("", 1), "", "miss=空行");
}
