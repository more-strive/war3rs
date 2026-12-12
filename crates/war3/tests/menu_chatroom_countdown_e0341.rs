//! E-0341 屏 11 对局开始倒计时承载公开契约与真语料验收套件（COUNTDOWN-W R205，
//! 2026-12-12；与 `menuflow::lan::tests::e2e_t11` 运行期链互补——本件＝公开
//! 转录面＋字节锚＋语料锚，零 REA job。MENU-W12 R207 消费 E-0341 增补 EV2：
//! 注记对齐＋T6 EV2 字节锚）。
//!
//! 权威面＝`docs/evidence/e0341.md` 事实③④＋增补 EV2 事实⑥–⑩；验收向量＝
//! `evidence/summaries/menu-ev22-countdown-face.txt`（53/53 PASS 双跑同哈希
//! `0ac8e21fe4c8a656…`，C 节 tick 体字节锚＋D 节常量族＋E 节注册表锚＋H 节
//! MPQ 语料面逐行摘抄）＋`evidence/summaries/e0341ev2-countdown-followups.txt`
//! （92/92 PASS 双跑同哈希 `14cc8034…`）；模型来源＝
//! `evidence/parsers/probe_menu_ev22_countdown_face.py`、
//! `evidence/parsers/probe_e0341ev2_countdown_followups.py`。
//! 钉值机械引用／模型逐句转录；期望值机械摘自摘要，不取自本实现输出。
//!
//! 登记面边界（E-0341 增补 EV2 后未决④⑤⑥⑧全闭＝定谳、产品仍登记不承载，
//! 见 countdown 档头）：tag3 保险/case3 超时族、at3/at2 附加面、取消＝退房族
//! 即清倒计时（无专用取消帧维持）。

mod common;

use std::path::Path;

use common::sha256;
use war3::glue::cases::{
    game_chatroom_case, CCHATROOM_MAIN_VT, CCHATROOM_NAME_FIELD_BINDINGS, CCHATROOM_VT_COL_PTR,
    COUNTDOWN_EV22_REF_CANDIDATE, DISPATCH_GAME_CHATROOM, FN_COUNTDOWN_ARM, FN_COUNTDOWN_TICK,
    FN_COUNTDOWN_TIMEOUT,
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

/// T2 注册表锚＋case 表 join（摘要 E 节＋EV2 事实⑥勘正＋glue 单源）：分派器
/// VA、COL 指针/主虚表/EV22 伪影候选三锚、三名串三绑定、case2/6/3 三行
/// handler=倒计时三体（勘正后形）。
#[test]
fn t2_dispatch_table_anchors_and_case_join() {
    assert_eq!(
        DISPATCH_GAME_CHATROOM, 0x6f2d_1b70,
        "分派器 VA（E-0341 事实④；EV2 事实⑥＝CGameChatroom 主表 slot3）"
    );
    assert_eq!(
        COUNTDOWN_EV22_REF_CANDIDATE, 0x6f98_2f88,
        "EV22 普查伪影候选 VA（EV2 事实⑥：.text 0 站＝非注册引用，留锚勘正）"
    );
    assert_eq!(
        CCHATROOM_VT_COL_PTR, 0x6f98_2f78,
        "COL 指针（=0x6fa812b0＝COL；EV22「表首槽」读法勘正＝EV2 事实⑥）"
    );
    assert_eq!(
        CCHATROOM_MAIN_VT, 0x6f98_2f7c,
        "CGameChatroom 主虚表（EV2 事实⑥ RTTI 定谳）"
    );
    assert_eq!(
        CCHATROOM_NAME_FIELD_BINDINGS,
        [
            ("StartGameButton", 0x214),
            ("CancelButton", 0x218),
            ("StartGameBackdrop", 0x210)
        ],
        "slot55 三名串三绑定（EV2 事实⑨ 字节钉：班中勘误＝+0x218 文件字节定谳 CancelButton）"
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
        "超时支 VA（体级闭＝尾虚派发〔EV2 事实⑦〕）"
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

/// T6 EV2 增补面字节锚（MENU-W12 R207 消费 E-0341 增补 EV2 事实⑥⑦⑨⑩；期望值
/// 机械摘自 e0341.md EV2 节＋摘要 `e0341ev2-countdown-followups.txt`，rel32/
/// disp32 一律机械解码不手抄字节）：①COL/TD/主虚表三锚、②NetPlayer 表身份
/// 与 slot19 双表排歧、④三名串三绑定、⑥退房双拆站与双持有域、⑩band 伪站
/// 销案。③秒源差（IAT 运行期面）与⑤广播域位语义＝注记面不设锚。
#[test]
fn t6_e0341ev2_addendum_byte_anchors() {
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
    let dword_at = |va: u32| -> u32 {
        let b = read_at(va, 4);
        u32::from_le_bytes([b[0], b[1], b[2], b[3]])
    };
    let cstr_at = |va: u32, max: usize| -> String {
        let b = read_at(va, max);
        let end = b.iter().position(|&c| c == 0).unwrap_or(max);
        String::from_utf8_lossy(&b[..end]).into_owned()
    };
    // ── ①（EV2 事实⑥）：0x6f982f78＝COL 指针（COL 0x6fa812b0 {sig/offset/
    // cdOffset=0, pTD=0x6fb8a4e0, pCHD=0x6fa812c4}→TD 名 .?AVCGameChatroom@@）；
    // 主虚表 0x6f982f7c slot0=0x6f031fb0 shim。
    assert_eq!(
        dword_at(CCHATROOM_VT_COL_PTR),
        0x6fa8_12b0,
        "0x6f982f78 dword＝COL VA（EV22「表首槽」读法勘正）"
    );
    let col = read_at(0x6fa8_12b0, 20);
    assert!(
        col[0..12].iter().all(|&b| b == 0),
        "COL sig/offset/cdOffset=0"
    );
    assert_eq!(
        u32::from_le_bytes([col[12], col[13], col[14], col[15]]),
        0x6fb8_a4e0,
        "COL pTD"
    );
    assert_eq!(
        u32::from_le_bytes([col[16], col[17], col[18], col[19]]),
        0x6fa8_12c4,
        "COL pCHD"
    );
    assert_eq!(
        cstr_at(0x6fb8_a4e8, 24),
        ".?AVCGameChatroom@@",
        "TD 名（RTTI 定谳＝屏 11 屏类）"
    );
    assert_eq!(
        dword_at(CCHATROOM_MAIN_VT),
        0x6f03_1fb0,
        "主虚表 slot0＝shim（EV2 事实⑥ 28 槽直读）"
    );
    // ── ②（EV2 事实⑦）：Net::NetPlayer 主表 0x6fa67830 slot19@0x6fa6787c=
    // 0x6f859fb0（vt+0x4c 归属）；COL 0x6facf3a8 {offset=0, pTD=0x6fbb7104}→
    // TD 名 .?AUNetPlayer@Net@@；CNetClient 主表 0x6fa678b4 slot19@0x6fa67900=
    // 0x6f85b8f0（排歧钉）。
    assert_eq!(
        dword_at(0x6fa6_787c),
        0x6f85_9fb0,
        "NetPlayer slot19（vt+0x4c＝FUN_6f859fb0 队列逐节点派发）"
    );
    assert_eq!(dword_at(0x6fac_f3a8 + 4), 0, "NetPlayer COL offset=0");
    assert_eq!(dword_at(0x6fac_f3a8 + 12), 0x6fbb_7104, "NetPlayer COL pTD");
    assert_eq!(
        cstr_at(0x6fbb_710c, 28),
        ".?AUNetPlayer@Net@@",
        "NetPlayer TD 名（0xE0 连接记录类定谳）"
    );
    assert_eq!(
        dword_at(0x6fa6_7900),
        0x6f85_b8f0,
        "CNetClient slot19 排歧钉（主表 0x6fa678b4+0x4c）"
    );
    // ── ④（EV2 事实⑨）：slot55 三名串（班中勘误＝+0x218 文件字节定谳
    // CancelButton，非 StartGameBackdrop）。
    assert_eq!(cstr_at(0x6f98_3280, 24), "StartGameButton");
    assert_eq!(cstr_at(0x6f97_9814, 20), "CancelButton");
    assert_eq!(cstr_at(0x6f98_3290, 24), "StartGameBackdrop");
    // ── ⑥（EV2 事实⑨）：退房第一跳 FUN_6f2e4220 内双拆站＝两处 E8 机械解码
    // 目标均＝FUN_6f7c0420；臂侧双持有域＝lea ecx,[esi+disp32] 的 disp32 解码
    // ＝0x1c0/0x1dc（tag2@0x6f2d3973/tag3@0x6f2d399a 前导）。
    let call_target = |station: u32| -> u32 {
        let b = read_at(station, 5);
        assert_eq!(b[0], 0xE8, "站 {station:#x} 首 byte＝E8 call");
        let rel = u32::from_le_bytes([b[1], b[2], b[3], b[4]]);
        station.wrapping_add(5).wrapping_add(rel)
    };
    assert_eq!(
        call_target(0x6f2e_4242),
        0x6f7c_0420,
        "退房双拆站 1（FUN_6f7c0420 [+0x1c0]）"
    );
    assert_eq!(
        call_target(0x6f2e_424d),
        0x6f7c_0420,
        "退房双拆站 2（FUN_6f7c0420 [+0x1dc]）"
    );
    // 臂侧双持有域（EV2 事实⑨ case6 臂 FUN_6f2d3950：tag2 1.0f@0x6f2d396f→
    // FUN_6f7c0480@0x6f2d3973、tag3 6.0f@0x6f2d3996→FUN_6f7c0480@0x6f2d399a；
    // lea ecx,[esi+disp32] 在 call 前窗内机械回搜解码）。
    assert_eq!(
        dword_at(0x6f2d_396f),
        1.0f32.to_bits(),
        "tag2 1.0f imm32（c7 04 24 尾四字节）"
    );
    assert_eq!(dword_at(0x6f2d_3996), 6.0f32.to_bits(), "tag3 6.0f imm32");
    let lea_disp_before = |station: u32| -> u32 {
        let win = read_at(station.wrapping_sub(20), 20);
        let pos = win
            .windows(2)
            .rposition(|w| w[0] == 0x8D && w[1] == 0x8E)
            .expect("lea ecx,[esi+disp32] 前导在 call 前 20B 窗内");
        u32::from_le_bytes([win[pos + 2], win[pos + 3], win[pos + 4], win[pos + 5]])
    };
    assert_eq!(lea_disp_before(0x6f2d_3973), 0x1c0, "tag2 持有域 disp32");
    assert_eq!(lea_disp_before(0x6f2d_399a), 0x1dc, "tag3 持有域 disp32");
    // ── ⑩（EV2 事实⑩）：band 第 5 站销案＝0x6f872887 处 6 byte＝JZ rel32
    // （rel32==0x16c、target==0x6f8729f9＝跳转位移恰值非域访问）。
    let jz = read_at(0x6f87_2887, 6);
    assert_eq!(&jz[0..2], &[0x0F, 0x84], "0x6f872887＝JZ rel32 形");
    assert_eq!(
        u32::from_le_bytes([jz[2], jz[3], jz[4], jz[5]]),
        0x16c,
        "rel32 位移恰 0x16c＝band 普查伪站根因"
    );
    assert_eq!(
        0x6f87_2887u32.wrapping_add(6).wrapping_add(0x16c),
        0x6f87_29f9,
        "JZ 目标＝0x6f8729f9（EV2 事实⑩ 勘正算式）"
    );
}
