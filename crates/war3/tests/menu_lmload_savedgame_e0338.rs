//! LAN 读档局（`.w3z`）→ 会话装载入口 → 世界相位 契约验收套件
//! （LMLOAD-SAVEDGAME-W，2026-12-11；E-0338 增补 LMLOAD-EV 消费）。
//!
//! - 头注释契约：E-ID＝E-0338 增补 LMLOAD-EV（LMLOAD-EV 纯取证窗，菜单台账
//!   R188，落库 `800964c2`）；写码窗代号 LMLOAD-SAVEDGAME-W；权威面＝
//!   `docs/evidence/e0338.md`「增补（LMLOAD-EV …）」S3/S5/S7＋G3-2＋消费注记
//!   （LMLOAD-W R190）；验收向量＝`evidence/summaries/e0338ev4-lmload-ev.txt`
//!   （**110/110 PASS**，7,862 B，sha256 `226a1d8e…5658c`）；模型来源＝
//!   `evidence/parsers/probe_e0338ev4_lmload_ev.py`（零桥 capstone 脚手架）＋
//!   `game_session/savedgame.rs`（本刀产品件）。声明「钉值机械引用」「消费窗
//!   零 REA job」。
//! - 钉值纪律：全部期望值＝摘要 S3/S5/S7 行机械摘取（地址/门/安装序），**绝不
//!   取自本实现输出**；自产存档往返期望值＝`save::encode/decode` 既有单源
//!   （`save_restore_p2` 同域），世界相位终门形＝`loadchain_e0338` V10 同法。
//! - **UNPROVEN 不造面**（套件不断言）：`FUN_6f283320` 12 参形逐参语义
//!   （`+0x379/+0x37c/+0x404/+0x430` 值域＝未决③）；`FUN_6f2c5980` 体（洞）；
//!   存档内容→世界状态应用（`world_state` 域沿留）。
//! - 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 REA job。

#![allow(dead_code)]

mod common;

use std::path::{Path, PathBuf};

use war3::game_session::loadchain::{session_load_exec, LoadExecInput, SessionLoadExec};
use war3::game_session::savedgame::{embedded_map_path, setup_install, SAVED_GAME_GATE_BIT};
use war3::game_session::{
    LoadOrigin, LoadPolicy, LoadSession, LoadStage, PlayRequest, SessionError, StartOutcome,
    Transition, PLAY_REQUEST_GATE_BIT,
};
use war3::glue::loadingpump::GAME_TYPE_FLAGS_SAVED_GAME;
use war3::save::{MapSessionFace, SavegameContent, SlotRecordFace, TimerDomainFace};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const SUMMARY_REL: &str = "evidence/summaries/e0338ev4-lmload-ev.txt";
const SUMMARY_LEN: usize = 7_862;
const SUMMARY_SHA256: &str = "226a1d8e6923db3d11c1760c1505ce0a57cb3981dc9244749e5e0498b935658c";

fn summary() -> String {
    let path = Path::new(ROOT).join(SUMMARY_REL);
    let raw = std::fs::read(&path).expect("e0338ev4 摘要应存在");
    assert_eq!(raw.len(), SUMMARY_LEN, "摘要 7,862 B");
    assert_eq!(
        war3::loader::installroot::sha256_file(&path).expect("摘要可读"),
        SUMMARY_SHA256,
        "摘要 sha256（--write/--check 双跑同哈希在档）"
    );
    String::from_utf8(raw).expect("摘要 UTF-8")
}

fn assert_line(sb: &str, needle: &str) {
    assert!(sb.lines().any(|l| l == needle), "摘要应有整行：{needle}");
}

// ─────────────────────────
// T1：证据身份钉（摘要哈希＋S3/S5/S7 关键钉值行——机械引用）
// ─────────────────────────

#[test]
fn t1_evidence_identity_and_savedgame_branch_pins() {
    let sb = summary();
    assert_eq!(sb.matches("[PASS]").count(), 110, "110 PASS");
    assert_eq!(sb.matches("[FAIL]").count(), 0, "零 FAIL");
    // S3：读档源直调形 flags=0x200 字面（交接载荷 game_type_flags 域锚）。
    assert_line(
        &sb,
        "[PASS] S3.flags-0x200-literal  FUN_6f283320 call@0x6f2cd3df 实参块含 push 0x200",
    );
    // S5：存档局支门序与安装序（路由前置面锚）。
    assert_line(
        &sb,
        "[PASS] S5.gate-[ebx+0xa0]+test-0x200  mov@0x6f283016 test@0x6f28301c",
    );
    assert_line(
        &sb,
        "[PASS] S5.call-存档会话 getter  存档会话 getter=0x6f2821f0",
    );
    assert_line(&sb, "[PASS] S5.call-路径安装  路径安装=0x6f051310");
    assert_line(
        &sb,
        "[PASS] S5.call-地图路径 getter  地图路径 getter=0x6f1c62b0",
    );
    assert_line(&sb, "[PASS] S5.call-存档名安装  存档名安装=0x6f1bfba0");
    assert_line(&sb, "[PASS] S5.gate-0x430  [存档会话+0x430] 比对站在体");
    assert_line(&sb, "[PASS] S5.gate-0x400  +0x400 门站×4");
    assert_line(
        &sb,
        "[PASS] S5.names-movdqu-0x348  movdqu×4 名拷贝自 [esi+0x348]（32B=+0x348..+0x364 八 dword）",
    );
    assert_line(&sb, "[PASS] S5.to-obj-0x48  [obj+0x48]=[setup+0x3e4]");
    assert_line(&sb, "[PASS] S5.to-obj-0x38  [obj+0x38]=[setup+0x37c]");
    // S7：存档名安装体（在场支 lea +0x424→FUN_6f0512e0；缺席支清）。
    assert_line(
        &sb,
        "[PASS] S7.6f1bfba0-gate-0x400  存档名在场门 cmp [ecx+0x400],0",
    );
    assert_line(
        &sb,
        "[PASS] S7.6f1bfba0-0x424  lea eax,[ecx+0x424] 摘要域站在体",
    );
}

// ─────────────────────────
// T2：自产存档读面＋S5 安装记录投影（值域＝已建立面）
// ─────────────────────────

/// 最小自产存档内容（族计数门=4——`decode_savegame` 门；槽面 2 条）。
fn test_content(embedded_map_path: &str) -> SavegameContent {
    SavegameContent {
        map: MapSessionFace {
            map_name: embedded_map_path.as_bytes().to_vec(),
            w3i_version: 25,
            declared_player_slots: 2,
            session_paused: false,
        },
        slots: vec![SlotRecordFace::default(), SlotRecordFace::default()],
        timers: TimerDomainFace {
            families: vec![
                Default::default(),
                Default::default(),
                Default::default(),
                Default::default(),
            ],
            ..Default::default()
        },
        ..Default::default()
    }
}

#[test]
fn t2_save_read_and_setup_install_projection() {
    let content = test_content("Maps\\(2)BootyBay.w3m");
    let file = war3::save::write_savegame(&content)
        .archive_bytes()
        .to_vec();
    // 自动长度探测读面（stored 形对合；E-0119 未决⑤ 显式 None→错误）。
    let (_archive, back) = war3::save::read_savegame_auto_len(&file).expect("自产存档读面");
    assert_eq!(
        embedded_map_path(&back),
        "Maps\\(2)BootyBay.w3m",
        "嵌入地图路径（FUN_6f1c62b0 getter 域；sp_meta content.map.map_name 同源）"
    );
    assert_eq!(back.slots.len(), 2, "槽面往返");
    // S5/S7 安装记录投影（在场支＝本路由唯一可达支：读成功才落记录）。
    let install = setup_install(Path::new("Save\\Profile1\\lan_save.w3z"), &back);
    assert!(
        install.save_name_present,
        "[setup+0x400] 在场门（S5 门×4 站 0x6f2830e7..0x6f28316e 同域）"
    );
    assert_eq!(
        install.save_name_installed, "Save\\Profile1\\lan_save.w3z",
        "FUN_6f1bfba0 在场支安装（lea [ecx+0x424]→FUN_6f0512e0）"
    );
    assert_eq!(
        install.map_path_installed, "Maps\\(2)BootyBay.w3m",
        "FUN_6f051310(FUN_6f1c62b0()) getter 二次安装域"
    );
    assert!(
        install.name_buffer_installed,
        "setup+0x348..0x364 32B movdqu 名拷贝安装（站 0x6f283105，在场支）"
    );
}

// ─────────────────────────
// T3：存档局路由→会话装载入口→世界相位（语料门）
// ─────────────────────────

/// 临时台（映射 V9 同法）：语料 BootyBay 提取＋自产存档嵌入绝对地图路径
/// （嵌入路径按装载链存在门语义消费——组合根安装根解析域沿留注记）。
/// TEMP 子目录落盘（rust 进程写 TEMP 根 code 5 机器级护栏——项目记忆）。
struct TempSave {
    root: PathBuf,
    map_abs: PathBuf,
    save_abs: PathBuf,
}

impl TempSave {
    fn create(seq: u32) -> Option<Self> {
        let corpus = Path::new(ROOT)
            .join("testdata")
            .join("WarcraftIIIFrozenThrone");
        let src = corpus.join("war3.mpq");
        if !src.is_file() {
            println!(
                "SKIP savedgame route: corpus missing ({})",
                corpus.display()
            );
            return None;
        }
        let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
        let crypt = war3::mpq::CryptTable::new();
        let blob = archive
            .read_file(&crypt, b"(2)BootyBay.w3m")
            .expect("BootyBay 提取失败");
        let root = std::env::temp_dir().join(format!("lmload_savedgame_e0338_{seq}"));
        let maps_dir = root.join("Maps");
        let save_dir = root.join("Save").join("Profile1");
        std::fs::create_dir_all(&maps_dir).expect("临时 Maps 目录建");
        std::fs::create_dir_all(&save_dir).expect("临时 Save 目录建");
        let map_abs = maps_dir.join("(2)BootyBay.w3m");
        std::fs::write(&map_abs, &blob).expect("临时容器写盘");
        let save_abs = save_dir.join("lan_save.w3z");
        let content = test_content(&map_abs.display().to_string());
        let file = war3::save::write_savegame(&content)
            .archive_bytes()
            .to_vec();
        std::fs::write(&save_abs, &file).expect("临时存档写盘");
        Some(Self {
            root,
            map_abs,
            save_abs,
        })
    }
}

impl Drop for TempSave {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[test]
fn t3_saved_game_route_reaches_world_phase() {
    use std::num::NonZeroUsize;
    use std::sync::atomic::{AtomicU32, Ordering};

    static SEQ: AtomicU32 = AtomicU32::new(0);
    let Some(env) = TempSave::create(SEQ.fetch_add(1, Ordering::Relaxed)) else {
        return;
    };

    // 交接载荷形（(11,0) 读档源臂：flags=装载门位 0x200〔+0xc 域〕，
    // game_type_flags=存档局位 0x200 字面〔+0xa0 域——S3 LM_LOAD_FLAGS_LITERAL〕；
    // 同值异域注记＝E-0338 验收注记口径）。
    let session = match LoadSession::from_play_request(
        PlayRequest {
            map_path: env.save_abs.clone(),
            flags: PLAY_REQUEST_GATE_BIT,
            game_type_flags: SAVED_GAME_GATE_BIT,
        },
        LoadPolicy::default(),
    )
    .run()
    {
        StartOutcome::Started(s) => s,
        other => panic!("读档源请求应入会话，得 {other:?}"),
    };
    assert_eq!(
        session.origin(),
        LoadOrigin::MenuPlay { gate_bit: true },
        "装载来源=菜单 Play 门位置位形（+0xc 域不变）"
    );
    // S5 安装记录＋存档内容面（GameSession::saved_game）。
    let face = session.saved_game().expect("存档局路由应落读档局会话面");
    assert!(face.install.save_name_present);
    assert_eq!(
        face.install.save_name_installed,
        env.save_abs.display().to_string(),
        "FUN_6f1bfba0 在场支安装值=交接存档路径"
    );
    assert_eq!(
        face.install.map_path_installed,
        env.map_abs.display().to_string(),
        "FUN_6f1c62b0 getter 域＝嵌入地图路径"
    );
    assert!(face.install.name_buffer_installed);
    assert_eq!(face.content.slots.len(), 2, "存档内容 wire 面随行");
    assert_eq!(face.content.map.w3i_version, 25);
    // 转换录：SaveRead→SavedGameInstall 在链上显式留痕。
    assert!(
        session
            .transitions()
            .iter()
            .any(|t| matches!(t, Transition::SaveRead { slots: 2, .. })),
        "Transition::SaveRead（存档局路由前置面）"
    );
    assert!(
        session.transitions().iter().any(|t| matches!(
            t,
            Transition::SavedGameInstall {
                save_name_present: true
            }
        )),
        "Transition::SavedGameInstall（S5 安装记录落位）"
    );
    // 链输入切换面：会话地图面＝嵌入地图（启动体开档链两态共用，S3 注记核）。
    assert_eq!(
        session.hud_snapshot().map_name,
        "Booty Bay",
        "嵌入地图链产物（w3i 面）"
    );
    // 世界相位：WaitWorld（headless 自主推进上限）。
    assert_eq!(session.phase(), war3::glue::ingame::Phase::WaitWorld);
    assert!(
        session
            .phase_history()
            .contains(&war3::glue::ingame::Phase::WaitWorld),
        "相位史含世界相位"
    );

    // 世界相位终门（V10 同法——E-0231 事实B 接缝；FUN_6f1c5bb0 十三段编排）。
    struct GateOpenHost;
    impl war3::worldstart::WorldStartHost for GateOpenHost {
        fn world_init(&mut self) -> bool {
            true
        }
        fn gate_flag(&mut self) -> bool {
            true
        }
        fn session_switch_reset(&mut self) -> bool {
            true
        }
        fn gate_0x104(&mut self) -> bool {
            true
        }
        fn mapset_ready(&mut self) -> bool {
            true
        }
        fn jass_session(&mut self, _arg: u32, _extras_ok: bool) -> bool {
            true
        }
        fn rate_idx_param(&mut self) -> u32 {
            0
        }
        fn probe_0210a0(&mut self) -> bool {
            true
        }
        fn cgameui_present(&mut self) -> bool {
            true
        }
        fn in_game_mode(&mut self) -> bool {
            true
        }
        fn has_pending_result(&mut self) -> bool {
            false
        }
    }
    let mut chain =
        war3::world_entry::WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
    let mut host = GateOpenHost;
    chain
        .begin_world(&mut host, true, 0, 0)
        .expect("读档局会话世界启动编排过终门");
    assert_eq!(
        chain.chain_phase(),
        war3::world_entry::ChainPhase::WorldInitialized,
        "世界相位终门已过（.w3z 交接推进到世界相位）"
    );
}

// ─────────────────────────
// T4：显式失败面（不静默不猜）
// ─────────────────────────

#[test]
fn t4_saved_game_route_explicit_failures() {
    use std::sync::atomic::{AtomicU32, Ordering};

    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    // TEMP 子目录（rust 进程写 TEMP 根 code 5 机器级护栏——项目记忆）。
    let root = std::env::temp_dir().join(format!("lmload_savedgame_e0338_fail_{seq}"));
    std::fs::create_dir_all(&root).expect("临时目录建");

    // (a) 存档缺席 → Failed(Locate, MapNotFound)（锚②同门）。
    let missing = root.join("absent.w3z");
    match LoadSession::from_play_request(
        PlayRequest {
            map_path: missing.clone(),
            flags: PLAY_REQUEST_GATE_BIT,
            game_type_flags: SAVED_GAME_GATE_BIT,
        },
        LoadPolicy::default(),
    )
    .run()
    {
        StartOutcome::Failed(f) => {
            assert_eq!(f.stage, LoadStage::Locate, "失败阶段=定位");
            assert_eq!(f.error, SessionError::MapNotFound(missing.clone()));
        }
        other => panic!("缺席存档应显式失败，得 {other:?}"),
    }

    // (b) 档坏（非 zlib 流）→ Failed(ReadSave, SaveRead)——显式不静默
    //     （真版 .w3z 内容域帧未开档＝E-0119 未决⑤；真 deflate 档长度探测
    //     None 同面）。
    let bad = root.join("bad.w3z");
    std::fs::write(&bad, b"not-a-savegame").expect("坏档写盘");
    match LoadSession::from_play_request(
        PlayRequest {
            map_path: bad,
            flags: PLAY_REQUEST_GATE_BIT,
            game_type_flags: SAVED_GAME_GATE_BIT,
        },
        LoadPolicy::default(),
    )
    .run()
    {
        StartOutcome::Failed(f) => {
            assert_eq!(f.stage, LoadStage::ReadSave, "失败阶段=存档读面");
            assert!(
                matches!(f.error, SessionError::SaveRead(_)),
                "SaveRead 显式"
            );
        }
        other => panic!("坏档应显式失败，得 {other:?}"),
    }

    // (c) 存档可读但嵌入地图缺席 → 链上 Locate 失败指嵌入路径（显式——
    //     不静默补默认；嵌入路径按存在门语义消费）。
    let maps_dir = root.join("Maps");
    std::fs::create_dir_all(&maps_dir).expect("临时 Maps 目录建");
    let ghost_map = maps_dir.join("(2)Ghost.w3m");
    let content = test_content(&ghost_map.display().to_string());
    let save_abs = root.join("ghost_ref.w3z");
    let file = war3::save::write_savegame(&content)
        .archive_bytes()
        .to_vec();
    std::fs::write(&save_abs, &file).expect("存档写盘");
    match LoadSession::from_play_request(
        PlayRequest {
            map_path: save_abs,
            flags: PLAY_REQUEST_GATE_BIT,
            game_type_flags: SAVED_GAME_GATE_BIT,
        },
        LoadPolicy::default(),
    )
    .run()
    {
        StartOutcome::Failed(f) => {
            assert_eq!(f.stage, LoadStage::Locate, "嵌入地图缺席=定位阶段");
            assert_eq!(
                f.error,
                SessionError::MapNotFound(ghost_map.clone()),
                "失败路径＝嵌入地图路径（FUN_6f1c62b0 getter 域）"
            );
        }
        other => panic!("嵌入地图缺席应显式失败，得 {other:?}"),
    }

    // (d) 空存档（0 字节）→ ChunkStream at_end 空载荷 → stored 长度探测
    //     None → ReadSave/SaveRead 显式（不静默）。
    let empty = root.join("empty.w3z");
    std::fs::write(&empty, b"").expect("空存档写盘");
    match LoadSession::from_play_request(
        PlayRequest {
            map_path: empty,
            flags: PLAY_REQUEST_GATE_BIT,
            game_type_flags: SAVED_GAME_GATE_BIT,
        },
        LoadPolicy::default(),
    )
    .run()
    {
        StartOutcome::Failed(f) => {
            assert_eq!(f.stage, LoadStage::ReadSave, "空存档阶段=存档读面");
            assert!(
                matches!(f.error, SessionError::SaveRead(_)),
                "空存档显式 SaveRead（stored-zlib 长度探测失败承载）"
            );
        }
        other => panic!("空存档应显式失败，得 {other:?}"),
    }

    // (e) 嵌入地图名为空（名称域失配面：HM3W 容器名域空）→ ReadSave/SaveRead
    //     显式（`FUN_6f1c62b0` getter 域空名不受控装载）。名称不匹配的
    //     模型层受控面＝`world_state::restore_savegame` MapMismatch
    //     （save_restore_p2::restore_gates_reject_structured 已盖）——
    //     本链路只承载读面空名显式失败，不评 S5 `[+0x430]` 失配门
    //     （值域 UNPROVEN 未决③，登记不造）。
    let anon = root.join("anon.w3z");
    let anon_content = test_content("");
    let anon_bytes = war3::save::write_savegame(&anon_content)
        .archive_bytes()
        .to_vec();
    std::fs::write(&anon, &anon_bytes).expect("空名存档写盘");
    match LoadSession::from_play_request(
        PlayRequest {
            map_path: anon,
            flags: PLAY_REQUEST_GATE_BIT,
            game_type_flags: SAVED_GAME_GATE_BIT,
        },
        LoadPolicy::default(),
    )
    .run()
    {
        StartOutcome::Failed(f) => {
            assert_eq!(f.stage, LoadStage::ReadSave, "空嵌入名阶段=存档读面");
            match &f.error {
                SessionError::SaveRead(msg) => {
                    assert!(
                        msg.contains("嵌入地图路径"),
                        "空名显式错误应指嵌入地图路径域：{msg}"
                    );
                }
                other => panic!("空嵌入名应 SaveRead，得 {other:?}"),
            }
        }
        other => panic!("空嵌入名应显式失败，得 {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&root);
}

// ─────────────────────────
// T6：CSaveGame 读面单源对合（sp_meta 列表面 vs LoadSession 会话路由面同一读面）
// ─────────────────────────

/// 单一来源验收（任务事实 4）：同一 `.w3z` 字节流，`LoadSaved` 列表面
/// （`sp_meta::extract_w3z_metadata`，E-0329③）与存档局路由读面
/// （`save::read_savegame_auto_len`，LMLOAD-SAVEDGAME-W）共用
/// `save::stored_zlib_uncompressed_len` 单源探测——两消费面产物逐值一致。
#[test]
fn t6_save_read_single_source_sp_meta_and_session_route() {
    let content = test_content("Maps\\(2)BootyBay.w3m");
    let file = war3::save::write_savegame(&content)
        .archive_bytes()
        .to_vec();
    // 列表面（LoadSaved 屏 14 case2 同域；sp_meta 同一探测原语）。
    let meta = war3::glue::sp_meta::extract_w3z_metadata(&file).expect("sp_meta 列表读面");
    assert_eq!(
        meta.map_path, "Maps\\(2)BootyBay.w3m",
        "sp_meta map_path=content.map.map_name（E-0329③ 同源）"
    );
    assert!(
        meta.summary.contains("slots=2"),
        "列表摘要槽计数=2：{}",
        meta.summary
    );
    // 会话路由面（同一字节流，读面单源）。
    let (_archive, back) = war3::save::read_savegame_auto_len(&file).expect("会话路由读面");
    assert_eq!(back.slots.len(), 2, "会话路由槽面");
    assert_eq!(
        war3::game_session::savedgame::embedded_map_path(&back),
        meta.map_path,
        "两消费面同一读面产物（stored 探测+decode 单源）"
    );
    assert_eq!(
        meta.version_words[0], content.map.w3i_version,
        "版本字随读面（6×u32 版本字段首字）"
    );
    assert_eq!(
        meta.version_words[2] as usize,
        back.slots.len(),
        "槽计数字随读面"
    );
}

// ─────────────────────────
// T5：常规局零存档面＋同值异域对合
// ─────────────────────────

#[test]
fn t5_regular_request_no_saved_face_and_domain_notes() {
    use std::sync::atomic::{AtomicU32, Ordering};

    static SEQ: AtomicU32 = AtomicU32::new(0);
    let Some(env) = TempSave::create(SEQ.fetch_add(1, Ordering::Relaxed) + 100) else {
        return;
    };
    // game_type_flags=0（bit9 清——带门证据承载）：存档局路由不命中，
    // 请求路径按既有地图链直走（此处对 .w3z 路径显式失败＝既有
    // 容器尾缀门面，结构性负记录）。
    match LoadSession::from_play_request(
        PlayRequest {
            map_path: env.save_abs.clone(),
            flags: PLAY_REQUEST_GATE_BIT,
            game_type_flags: 0,
        },
        LoadPolicy::default(),
    )
    .run()
    {
        StartOutcome::Failed(f) => {
            assert_eq!(
                f.error,
                SessionError::NotMapContainer,
                "存档局门未命中→既有尾缀门显式失败（.w3z 非地图容器）"
            );
        }
        other => panic!("常规形对存档路径应走既有链显式失败，得 {other:?}"),
    }
    // 常规图请求（BootyBay 直走）：零存档面（既有链不变）。
    let session = match LoadSession::from_play_request(
        PlayRequest {
            map_path: env.map_abs.clone(),
            flags: PLAY_REQUEST_GATE_BIT,
            game_type_flags: 0,
        },
        LoadPolicy::default(),
    )
    .run()
    {
        StartOutcome::Started(s) => s,
        other => panic!("常规图请求应入会话，得 {other:?}"),
    };
    assert!(
        session.saved_game().is_none(),
        "常规局零存档面（saved_game=None）"
    );
    // 同值异域对合（三常量 0x200；域分立＝E-0338 验收注记/V8 口径维持）。
    assert_eq!(SAVED_GAME_GATE_BIT, 0x200);
    assert_eq!(SAVED_GAME_GATE_BIT, GAME_TYPE_FLAGS_SAVED_GAME);
    assert_eq!(SAVED_GAME_GATE_BIT, PLAY_REQUEST_GATE_BIT);
    // 装载执行体门（既有 loadchain 纯核）与路由位一致：bit9 命中=SavedGame
    // 支（不调装载核）——本路由的前置面依据。
    let req = LoadExecInput {
        game_type_flags: SAVED_GAME_GATE_BIT,
        name: String::new(),
        packed_flags: 0,
        field_9c: 0,
        field_31: 0,
        field_3c: 0,
        field_40: 0,
    };
    assert!(
        matches!(session_load_exec(&req), SessionLoadExec::SavedGame),
        "执行体门 [ecx+0xa0]&0x200＝本路由同一位（G3-2）"
    );
}
