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
//! - **验收窗增补**（2026-12-10 载图正式入口 headless 验收窗；基线 6234b74a，
//!   零 REA job）：自正式入口产出契约推进的三组向量（V1–V10）——正式入口=
//!   `MenuRuntime::loading_request_chain`（menuflow/runtime.rs 两生产调用点
//!   Skirmish Play 臂/LAN StartGame 臂同门）；UI 可达性回归=menuflow lib
//!   测试（lib-test 档当前被他窗 `textarea/scrollbar.rs` 编译错挡＝归该窗，
//!   本窗不碰）。**不建模面**（e0338.md 未决项）：会话接口 vt 实现体/TLS
//!   身份（未决1）、MM case0x16 fire 站（未决5）、跨线程次序（未决8）；
//!   +0x610 载荷=显式输入（生产接线沿留）。

#![allow(dead_code)]

mod common;

use common::sha256;
use war3::game_session::loadchain::{
    metadata_preload, normalize_session_mode, register_session_panel, session_load_exec,
    GameStartStationKind, LoadExecInput, SessionLoadExec, Slot55TailStep, SpeedClass,
    GAME_START_KEY_STATIONS, LOAD_EXEC_SAVED_GAME_BIT, SLOT55_COMPLETION_TAIL,
};
use war3::glue::loadingpump::{
    Case1FlapWalk, LoadRequestRecord, LoadingEvent, LoadingScreenRt, EVENT_KEY_GAME_START,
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
        got, "2bec87263f23df4b3c46af6cc6042676403e372800d08d6fd4d53f5d5cfe905a",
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
    assert_eq!(
        sends, 4,
        "Send 形 4 站（setup 带 284550/2847f0/284f90/285080）"
    );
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

// ─────────────────────────
// 验收窗增补（2026-12-10）：正式入口→通道/泵/键站/交接组合（V1–V10）
// ─────────────────────────

/// V1–V5：GameStart 键站适用域＋单一键源＋正式入口产出→通道派发组合。
///
/// 键站适用域规则（E-0338 G2 裁决列）：键 0x4009007e 十站中只有**发送形**
/// 站产生通知（Send×4 setup 带 census 形＋启动体体内自送＋槽55 完成尾真
/// 发送＋CNetEventGameStart 网络构造）；尾面板 0x6f2859ae＝**注册形**（键
/// 7e→启动体/twin 二选一，宿主 `FUN_6f2856d0`）；case1 0x6f2d58ba 与拆除体
/// 0x6f2d71ab＝**移除形**（字节裁决，非发送）。派发组合自正式入口产出契约
/// 推进（不绕过正式入口重造 UI 链）：布防旗＋尾面板通道布防＋槽55 完成尾
/// 显式输入（载荷=`FUN_6f30f560` +0x610 域）→通道通知单命中启动体
/// `FUN_6f2848d0`（E-0338 G2/G3 执行链全景的 headless 投影）。
#[test]
fn formal_entry_gamestart_dispatch_and_station_domain() {
    // V1 适用域分域（十行三域：发送 7／注册 1／移除 2）。
    let sends: Vec<_> = GAME_START_KEY_STATIONS
        .iter()
        .filter(|s| {
            matches!(
                s.kind,
                GameStartStationKind::Send
                    | GameStartStationKind::InBodySelfSend
                    | GameStartStationKind::Slot55CompletionSend
                    | GameStartStationKind::NetEventSend
            )
        })
        .collect();
    assert_eq!(sends.len(), 7, "发送形 7 站（E-0338 G2 裁决列：4+1+1+1）");
    let registers: Vec<_> = GAME_START_KEY_STATIONS
        .iter()
        .filter(|s| s.kind == GameStartStationKind::Register7e)
        .collect();
    assert_eq!(registers.len(), 1, "注册形恰一站");
    assert_eq!(registers[0].site, 0x6f28_59ae);
    assert_eq!(
        registers[0].host, "FUN_6f2856d0",
        "注册形宿主=会话编排（尾面板段）"
    );
    let removals: Vec<u32> = GAME_START_KEY_STATIONS
        .iter()
        .filter(|s| {
            matches!(
                s.kind,
                GameStartStationKind::Case1Unregister | GameStartStationKind::Teardown7eFamily
            )
        })
        .map(|s| s.site)
        .collect();
    assert_eq!(
        removals,
        vec![0x6f2d_58ba, 0x6f2d_71ab],
        "移除形两站（case1 注销＋拆除体；字节裁决＝非发送）"
    );

    // V2/V3 正式入口产出契约推进：布防＋尾面板布防＋完成尾→通道→启动体。
    let mut rt = LoadingScreenRt::new(3.0);
    rt.register_load_request(LoadRequestRecord {
        map_path: "Maps\\A.w3x".into(),
        flags: war3::game_session::PLAY_REQUEST_GATE_BIT,
        adv_flags: 0,
    });
    rt.arm_game_start_observer();
    assert!(
        rt.game_start_observer_armed,
        "布防旗=正式入口产出（E-0338 G2）"
    );
    let mut ch = SessionChannel::new();
    register_session_panel(&mut ch, 0x6f28_48d0);
    // V2 单一键源：通道注册键=pump 常量（register_session_panel 单源实参）
    // ＝桶 62；7e 桶内恰含启动体布防值。
    assert_eq!(SessionChannel::bucket_of(EVENT_KEY_GAME_START), 62);
    assert!(
        ch.bucket_nodes(EVENT_KEY_GAME_START)
            .iter()
            .any(|n| n.value == 0x6f28_48d0),
        "尾面板注册的启动体布防值在 7e 桶"
    );
    // V3 槽55 完成尾（Slot55CompletionSend 站 0x6f2bd9a3 宿主 FUN_6f2bd430）
    // →通道通知单命中启动体（Register7e 站布防的派发目标）。
    rt.slot55_completion_notify(0x610);
    assert!(matches!(
        rt.log.last(),
        Some(&LoadingEvent::GameStartNotified { payload: 0x610 })
    ));
    let hit = ch.notify(EVENT_KEY_GAME_START, 0);
    assert_eq!(
        hit,
        vec![0x6f28_48d0],
        "完成尾通知单命中启动体 FUN_6f2848d0（E-0338 G2/G3 全景）"
    );

    // V4 键域隔离：就绪门键→E-0231 事实B handler；twin 键不中启动体。
    assert_eq!(
        ch.notify(KEY_READY_GATE, 0),
        vec![0x6f28_47f0],
        "就绪门键 0x40090081→FUN_6f2847f0（E-0231 事实B 开战提交 handler）"
    );
    assert!(
        !ch.notify(KEY_TWIN_A_REG, 0).contains(&0x6f28_48d0),
        "twin 注册键域不含启动体（键域隔离）"
    );

    // V5 case1 注销（预算消费早退支）不产生 GameStart 通知（移除形站语义）。
    let mut rt_case1 = LoadingScreenRt::new(3.0);
    rt_case1.pump_case1(0.0, 4, Case1FlapWalk::stable(rt_case1.loading_active, true));
    assert!(
        rt_case1
            .log
            .iter()
            .any(|e| matches!(e, LoadingEvent::BudgetUnregister)),
        "case1 注销事件在案（FUN_6f2d58b0 预算消费形）"
    );
    assert!(
        !rt_case1
            .log
            .iter()
            .any(|e| matches!(e, LoadingEvent::GameStartNotified { .. })),
        "case1 路无 GameStart 通知（移除形站不发送）"
    );
}

/// V6–V8：就绪门两侧跨模块（泵带门 × 执行体存档局门，同位值 0x200）。
///
/// 证据：E-0338 G3-2 门序＝`[ecx+0xa0]&0x200`（与 loadingpump 带门 bit9
/// 编译期对合；E-0287 EV2 事实⑫ 存档局位）。两侧产出：正常侧＝建带＋
/// 就绪观察者＋就绪路可落地＋执行体 RegularMap（装载核委托形）；存档局
/// 侧＝结构化拒绝＋无观察者＋执行体 SavedGame（不调装载核）。
/// **同值异域注记**：`PLAY_REQUEST_GATE_BIT`（请求 `+0xc` 装载门位，档内
/// 路径探测形，E-0229 面2⑤）与 `LOAD_EXEC_SAVED_GAME_BIT`/
/// `GAME_TYPE_FLAGS_SAVED_GAME`（请求 `+0xa0` 存档局位，E-0338 G3-2）同值
/// 0x200 语义域分立——正式入口记录写 +0xc 域，执行体门读 +0xa0 域，不互推。
#[test]
fn formal_entry_readiness_gate_both_sides_cross_module() {
    // V8 三常量同值 0x200（语义域分立见函数头注）。
    assert_eq!(LOAD_EXEC_SAVED_GAME_BIT, GAME_TYPE_FLAGS_SAVED_GAME);
    assert_eq!(
        LOAD_EXEC_SAVED_GAME_BIT,
        war3::game_session::PLAY_REQUEST_GATE_BIT
    );
    assert_eq!(LOAD_EXEC_SAVED_GAME_BIT, 0x200);

    // V6 正常侧（flags&0x200==0）：带门过＝建带＋就绪观察者＋就绪路落地。
    let mut rt = LoadingScreenRt::new(3.0);
    assert!(rt.attach_band_gated(None, 0), "正常局：带门过");
    assert!(rt.ready_observer_armed, "带门过→就绪观察者注册态");
    assert!(rt.band.is_some());
    let route = war3::fdf::slot55::ready_route::PumpRecordHashRow::initialized(true, &[(0, 3)]);
    assert!(rt.player_ready_event(0, &route), "就绪观察者路可落地");
    match session_load_exec(&LoadExecInput {
        game_type_flags: 0,
        name: "Maps\\A.w3x".into(),
        packed_flags: 0x100_0000,
        field_9c: 1,
        field_31: 1,
        field_3c: 0,
        field_40: 0,
    }) {
        SessionLoadExec::RegularMap(w) => {
            assert!(w.map_path_installed);
            assert_eq!(
                w.speed_class,
                SpeedClass(0),
                "0x1000000→0（E-0338 G3-2 尾段表）"
            );
        }
        _ => panic!("正常侧执行体=RegularMap（不调门）"),
    }

    // V7 存档局侧（flags&0x200!=0）：结构化拒绝＋执行体不调装载核。
    let mut rt_saved = LoadingScreenRt::new(3.0);
    assert!(!rt_saved.attach_band_gated(None, 0x200));
    assert!(matches!(
        rt_saved.log.last(),
        Some(&LoadingEvent::BandGateSavedGameSkipped {
            game_type_flags: 0x200
        })
    ));
    assert!(!rt_saved.ready_observer_armed);
    assert!(rt_saved.band.is_none());
    assert!(
        !rt_saved.player_ready_event(0, &route),
        "存档局侧就绪路结构化拒绝（带未建）"
    );
    assert_eq!(
        session_load_exec(&LoadExecInput {
            game_type_flags: 0x200,
            name: String::new(),
            packed_flags: 0,
            field_9c: 0,
            field_31: 0,
            field_3c: 0,
            field_40: 0,
        }),
        SessionLoadExec::SavedGame,
        "存档局门位执行体＝不调装载核（E-0338 G3-2 门序）"
    );
}

/// V9–V10：正式入口交接载荷形→装载会话→开战交接终门（语料门）。
///
/// 证据：E-0229 面2⑧（Play 请求→启动体=装载序起点；`from_play_request`
/// 通道段折并=既有消费位）×E-0231 事实B（就绪门→开战提交→世界编排接缝）。
/// BootyBay 提取＝menuflow 接缝回归同法（临时盘真档；序号唯一防并行互踩
/// ——语料 Maps 树=空重打包，地图在 MPQ 内）。宿主=全门放行形（接缝回归
/// 同基线：世界编排终门过、走时门未开）。交接载荷形与 UI 链的可达性由
/// menuflow lib 正式入口回归承载（lib-test 档挡路面归他窗）。
#[test]
fn formal_entry_play_handover_to_world_chain_corpus() {
    use std::num::NonZeroUsize;
    use std::sync::atomic::{AtomicU32, Ordering};

    let corpus = repo_root().join("testdata").join("WarcraftIIIFrozenThrone");
    let src = corpus.join("war3.mpq");
    if !src.is_file() {
        println!("SKIP handover: corpus missing ({})", corpus.display());
        return;
    }
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp_root = std::env::temp_dir().join(format!("loadchain_e0338_handover_{seq}"));
    let maps_dir = tmp_root.join("Maps");
    std::fs::create_dir_all(&maps_dir).expect("临时 Maps 目录建");
    let map_abs = maps_dir.join("(2)BootyBay.w3m");
    std::fs::write(&map_abs, &blob).expect("临时容器写盘");

    // V9 正式入口登记的载荷形（PlayHandoff.request 同形：flags=门位 0x200
    // 档内路径探测形，E-0229 面2⑤）→装载会话。
    let session = match war3::game_session::LoadSession::from_play_request(
        war3::game_session::PlayRequest {
            map_path: map_abs.clone(),
            flags: war3::game_session::PLAY_REQUEST_GATE_BIT,
            // Skirmish 形＝bit9 清（带门证据；9 参形全值 UNPROVEN——
            // LMLOAD-SAVEDGAME-W 值域注记）。
            game_type_flags: 0,
        },
        war3::game_session::LoadPolicy::default(),
    )
    .run()
    {
        war3::game_session::StartOutcome::Started(s) => s,
        other => panic!("Booty Bay Play 请求应成功入会话，得 {other:?}"),
    };
    assert_eq!(
        session.origin(),
        war3::game_session::LoadOrigin::MenuPlay { gate_bit: true },
        "装载来源=菜单 Play（门位置位形可辨，E-0229 面2⑤）"
    );
    assert_eq!(
        session.hud_snapshot().map_name,
        "Booty Bay",
        "会话地图名（w3i 面）"
    );

    // V10 开战交接终门（E-0231 事实B 接缝；FUN_6f1c5bb0 十三段编排）。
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
        .expect("世界启动编排过终门（FUN_6f1c5bb0 十三段）");
    assert_eq!(
        chain.chain_phase(),
        war3::world_entry::ChainPhase::WorldInitialized,
        "交接可观测态：世界编排终门已过、走时门未开（E-0231 事实B 接缝）"
    );
    let _ = std::fs::remove_dir_all(&tmp_root);
}
