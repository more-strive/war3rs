//! E-0338 装载会话执行链——写码窗 LOADCHAIN-W 消费套件（2026-12-10）。
//!
//! 证据契约：
//! - **权威面**＝`docs/evidence/e0338.md` G1/G2/G3 节（取证窗 ac5cb0652d6d）；
//!   验收向量＝`evidence/summaries/e0338-loadchain.txt`（sha256
//!   `2bec87263f23df4b3c46af6cc6042676403e372800d08d6fd4d53f5d5cfe905a`，LF 归一）。
//! - **模型来源**＝`glue/session_channel.rs`（通道 64 桶键注册表）＋
//!   `game_session/loadchain.rs`（键站表/模式归一/装载执行体/槽55 完成尾/
//!   元数据预载）＋`glue/loadingpump.rs`（类型化装载请求）。钉值机械引用，
//!   模型逐句转录；**消费窗零 REA job**（本套件零语料依赖——纯结构钉）。
//! - 模块内单测已钉各表；本套件钉**跨模块单一源对合**与**执行链组合序**。

#![allow(dead_code)]

mod common;

use common::sha256;
use war3::game_session::loadchain::{
    normalize_session_mode, session_load_exec, metadata_preload, register_session_panel,
    GameStartStationKind, GAME_START_KEY_STATIONS, LOAD_EXEC_SAVED_GAME_BIT, LoadExecInput,
    SLOT55_COMPLETION_TAIL, Slot55TailStep, SpeedClass, SessionLoadExec,
};
use war3::glue::loadingpump::{
    LoadRequestRecord, LoadingEvent, LoadingScreenRt, EVENT_KEY_GAME_START,
    EVENT_KEY_PLAYER_READY, GAME_TYPE_FLAGS_SAVED_GAME,
};
use war3::glue::session_channel::{
    ChannelEvent, SessionChannel, BNET_MAGIC, CALLBACK_OBSERVER_VT, CHANNEL_BUCKET_COUNT,
    KEY_PANEL_CB, KEY_READY_GATE, KEY_TWIN_A_REG, KEY_TWIN_B_REG,
};

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_evidence(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

/// 摘要文件完整性钉（确定性提取产物；双跑同哈希由取证窗登记）。
#[test]
fn summary_digest_pin() {
    let raw = read_evidence("evidence/summaries/e0338-loadchain.txt");
    // LF 归一（提取器 newline="\n" 落盘；防 CRLF 盘面漂移）。
    let text = String::from_utf8(raw).expect("utf8");
    let norm = text.replace("\r\n", "\n");
    let got = hex(sha256(norm.as_bytes()));
    assert_eq!(
        got,
        "2bec87263f23df4b3c46af6cc6042676403e372800d08d6fd4d53f5d5cfe905a",
        "摘要 sha256（31 调用 0 错误确定性提取）"
    );
    assert!(norm.contains("# 计数 calls=31 err=0"), "自检计数行在案");
}

fn hex(b: [u8; 32]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// 跨模块键单一源对合（GameStart/PlayerReady/带门位三锚；漂移即编译/断言红）。
#[test]
fn cross_module_key_single_source() {
    assert_eq!(EVENT_KEY_GAME_START, 0x4009_007e);
    assert_eq!(EVENT_KEY_PLAYER_READY, 0x4009_007b);
    assert_eq!(GAME_TYPE_FLAGS_SAVED_GAME, 0x200);
    assert_eq!(LOAD_EXEC_SAVED_GAME_BIT, GAME_TYPE_FLAGS_SAVED_GAME);
    assert_eq!(CHANNEL_BUCKET_COUNT, 64);
    assert_eq!(CALLBACK_OBSERVER_VT, 0x6f98_6ff4);
    assert_eq!(BNET_MAGIC, 0x424e_4554);
    // GameStart 键落桶 62（7e & 0x3f）。
    assert_eq!(SessionChannel::bucket_of(EVENT_KEY_GAME_START), 62);
}

/// 执行链组合序：尾面板注册→模式归一→装载执行体→槽55 完成尾→通道通知
/// （E-0338 G3 全景的 headless 投影；每站显式输入驱动）。
#[test]
fn execution_chain_composition() {
    let mut ch = SessionChannel::new();
    // ① 会话编排尾面板注册（键 7e→启动体 FUN_6f2848d0；E-0229⑥⑦ 对合）。
    register_session_panel(&mut ch, 0x6f28_48d0);
    // ② 模式归一（skirmish cb mode 3、非 BNET、无 setup 旗标→保持 3）。
    let (mode, sha1) = normalize_session_mode(true, 0, 0, 3);
    assert_eq!((mode, sha1), (3, false));
    // ③ 装载执行体（常规图支→字段写＋速度分类）。
    let req = LoadExecInput {
        game_type_flags: 0,
        name: "Maps\\Foo.w3x".into(),
        packed_flags: 0x100_0000,
        field_9c: 5,
        field_31: 1,
        field_3c: 0,
        field_40: 0,
    };
    assert!(matches!(
        session_load_exec(&req),
        SessionLoadExec::RegularMap(_)
    ));
    assert_eq!(SpeedClass::from_packed(0x100_0000), SpeedClass(0));
    // ④ 槽55 完成尾 7 步序末步=通知 GameStart。
    assert_eq!(SLOT55_COMPLETION_TAIL[6], Slot55TailStep::NotifyGameStart);
    // ⑤ 通道通知 7e→启动体载荷派发。
    let hit = ch.notify(EVENT_KEY_GAME_START, 0);
    assert_eq!(hit, vec![0x6f28_48d0], "启动体经通道派发");
    assert!(matches!(
        ch.log().last(),
        Some(ChannelEvent::Dispatched { invoked: 1, .. })
    ));
}

/// 键站表与站址域（E-0338 G2 十行；字节裁决三行的 kind 面复核）。
#[test]
fn game_start_station_domains() {
    let sends = GAME_START_KEY_STATIONS
        .iter()
        .filter(|s| s.kind == GameStartStationKind::Send)
        .count();
    assert_eq!(sends, 4, "Send 形 4 站（setup 带 284550/2847f0/284f90/285080）");
    assert_eq!(
        GAME_START_KEY_STATIONS
            .iter()
            .filter(|s| s.kind == GameStartStationKind::Slot55CompletionSend)
            .map(|s| s.site)
            .collect::<Vec<_>>(),
        vec![0x6f2b_d9a3],
        "槽55 完成尾真发送站"
    );
    assert_eq!(
        GAME_START_KEY_STATIONS
            .iter()
            .filter(|s| s.kind == GameStartStationKind::Case1Unregister)
            .map(|s| s.site)
            .collect::<Vec<_>>(),
        vec![0x6f2d_58ba],
        "case1=注销（非发送）"
    );
}

/// 装载请求类型化链（loadingpump 面；登记＋布防事件序）。
#[test]
fn load_request_chain_events() {
    let mut rt = LoadingScreenRt::new(3.0);
    rt.register_load_request(LoadRequestRecord {
        map_path: "Maps\\A.w3x".into(),
        flags: 0x200,
        adv_flags: 0x10,
    });
    rt.arm_game_start_observer();
    let tail: Vec<&LoadingEvent> = rt.log.iter().rev().take(2).collect();
    assert!(
        matches!(tail[1], LoadingEvent::LoadRequestRegistered),
        "登记事件在布防事件之前"
    );
    assert!(matches!(tail[0], LoadingEvent::GameStartObserverArmed));
    rt.slot55_completion_notify(0x1234);
    assert!(matches!(
        rt.log.last(),
        Some(&LoadingEvent::GameStartNotified { payload: 0x1234 })
    ));
}

/// 元数据预载（Play 时轻通过＋逐槽填充；步长 0x6c/头偏移 8）。
#[test]
fn metadata_preload_shape() {
    let p = metadata_preload("Maps\\C.w3x", 2);
    assert_eq!(p.record_count, 2);
    assert_eq!(p.slot_fills, vec![(0, 8), (1, 8 + 0x6c)]);
    assert_eq!(p.load_core_args.1, 1, "flag=1 元数据轻通过形");
    assert_eq!(p.load_core_args.2, 0xffff_ffff);
}

/// 键族常量面板（census 0x40090072..81 消费面钉值）。
#[test]
fn channel_key_panel_pins() {
    assert_eq!(KEY_PANEL_CB, 0x4009_0078);
    assert_eq!(KEY_TWIN_A_REG, 0x4009_0079);
    assert_eq!(KEY_TWIN_B_REG, 0x4009_007a);
    assert_eq!(KEY_READY_GATE, 0x4009_0081);
}
