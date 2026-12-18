//! 世界状态快照 + 命令/选择接缝 + WaitWorld→Live 链验收（2026-11-16 P2
//! 本地世界模拟刀面·纯消费零新取证）。
//!
//! 证据（在库）：
//! - E-0212（HM3W 容器/内嵌 MPQ/w3e 宽高引擎口径 w−1/h−1/doo v7 记录）+
//!   E-0229 增补面3②（HM3W 名后 flags+玩家槽计数；FUN_6f6f0d20 对 w3i
//!   玩家 stride 0x84 逐槽计 `[+4]==1`）/勘误三·消费注记六（doo 实体快照）；
//! - E-0231 事实D/F（GAME_STATE/game_ms/暂停旗标层）/事实I①（速度 1/1 初值）/
//!   事实L（观察者→站解禁）；
//! - E-0210 表1/表3（0x10/0x11 载荷序）+ 实时门（FUN_6f30e460 只放行
//!   {0x62,0x68,0x69,0x6a} 恒真/{0x01,0x02,0x06} 惰门，其余丢弃）；
//! - E-0206/E-0104（Live 观测纪律）+ E-0213 面三（`+0x610`/`+0x2288` 判据）。
//!
//! **边界声明**：本套件证明真档数据链→世界状态快照的读数正确、命令提交
//! 到泵 fire 的门面环回、以及两域（glue 相位机 vs 世界相位）分立投影。
//! 不宣称可玩：世界模拟本体=Pending，单位移动/寻路/战斗/AI=Unsupported，
//! 实体快照=静态审计对象（`operational_units` 恒 false）。
//!
//! 语料门：war3.mpq（Booty Bay 真档链）缺失即 panic（基准必在）。

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use war3::entity_store::DooFamilyBands;
use war3::game_session::{self, LoadPolicy, StartOutcome};
use war3::glue::ingame::Phase;
use war3::live_state::{LiveObservation, ObservationSource};
use war3::netcmd::{DispatchEvent, GateEnv, SendGateReadings, SuppressReason, WireValue};
use war3::netsession::{state, DESCRIPTOR_DWORDS};
use war3::objdb::{EffectChain, UnitObjDb};
use war3::tick_runtime::WorldTickHost;
use war3::world_entities::EntityId;
use war3::world_entry::{ChainPhase, WorldEntryChain};
use war3::world_order::UnitOrder;
use war3::world_prelude::DooOutcomeKind;
use war3::world_runtime::WorldPhase;
use war3::world_state::{MODEL_DECLARATIONS, PLAYER_PENDING};
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// war3.mpq 档内 (2)BootyBay.w3m 提取到临时盘（序号唯一路径防并行互踩）。
fn booty_path(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("world_state_booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

/// 装载完成的会话（Booty Bay；LoadSession 全链）。
fn loaded_session(tag: &str) -> game_session::GameSession {
    let tmp = booty_path(tag);
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    }
}

/// 入口链（2 槽、本机槽 1——同 world_entry/world_runtime 测试基线）。
fn mk_chain(tag: &str) -> WorldEntryChain {
    WorldEntryChain::new(loaded_session(tag), NonZeroUsize::new(2).unwrap(), 1)
}

/// 库侧装配输入（对象库/族带——标准带依赖安装根语料）。
fn open_db() -> UnitObjDb {
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    UnitObjDb::load(&mut chain).expect("单位/物品族装载")
}

fn open_families() -> DooFamilyBands {
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    DooFamilyBands::load(&mut chain).expect("族带装载")
}

/// worldstart 全门放行 + tick 宿主信用供给 25/可暂停（world_entry 基线同形）。
#[derive(Default)]
struct FullHost;

impl WorldStartHost for FullHost {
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
    fn gfx_adapter_ok(&mut self) -> bool {
        true
    }
    fn has_pending_result(&mut self) -> bool {
        false
    }
}

impl WorldTickHost for FullHost {
    fn can_pause(&mut self, _who: u8) -> bool {
        true
    }
    fn command_chain_step(&mut self) -> Option<i32> {
        Some(25)
    }
    fn command_pump(&mut self, _event: war3::worldclock::ClockEvent) {}
}

/// F3 开跑合法链：join→state3→playing（触发源已证=记录流 0x1c GameReady 类键 0x4009007f·显式注入纪律沿守）。
fn open_gate(chain: &mut WorldEntryChain, host: &mut FullHost) {
    let desc = [0u32; DESCRIPTOR_DWORDS];
    assert!(chain.net_join(host, 0, 1, true, &desc, 1, 7).unwrap());
    assert!(chain.net_event_state3(host, 0, 1).unwrap());
    assert!(chain.net_event_playing(host, 0, 1).unwrap());
    assert!(chain.world().clock_gate_open());
    assert_eq!(chain.world().session_gate_state(), state::PLAYING);
}

fn fired_events(chain: &WorldEntryChain) -> Vec<&DispatchEvent> {
    chain
        .command_chain()
        .journal()
        .iter()
        .flat_map(|r| r.events.iter())
        .filter(|e| matches!(e, DispatchEvent::Fired(_)))
        .collect()
}

fn ok_obs() -> LiveObservation {
    LiveObservation {
        t_ms: 7000,
        source: ObservationSource::OtherMachineProbe,
        objects_ready: true,
        in_game_mode: true,
        state_tag: 0,
    }
}

// ===== 面一：真档 → 世界状态快照（地形/玩家槽/实体/时钟） =====

/// Booty Bay 真档快照：w3e 193×97（引擎 192×96）/ HM3W 玩家槽 2 与 w3i
/// `[+4]==1` 重算对拍一致 / doo v7·2011 条全过两段门（异常台账空）/
/// 时钟 1/1 初值·WaitWorld / 模型声明与实体红线（非可操作单位）。
#[test]
fn world_state_snapshot_reads_real_map() {
    let mut chain = mk_chain("snap");
    let db = open_db();
    let families = open_families();
    chain.assemble_prelude(&db, &families);

    let snap = chain.world_state();

    // HUD 面=会话快照透传。
    assert_eq!(snap.hud, chain.session().hud_snapshot());
    assert_eq!(snap.hud.map_name, "Booty Bay");
    assert_eq!(snap.hud.phase, Phase::WaitWorld);
    assert!(snap.hud.player_count > 0);

    // 时钟/状态两域并列（world.clock 持久源）。
    assert_eq!(snap.clock.chain_phase, ChainPhase::WaitWorld);
    assert_eq!(snap.clock.world_phase, WorldPhase::WaitWorld);
    assert_eq!(snap.clock.game_state, chain.world().session_gate_state());
    assert_eq!(
        (snap.clock.speed_num, snap.clock.speed_den),
        (1, 1),
        "E-0231 事实I①"
    );
    assert_eq!(snap.clock.game_ms, 0);
    assert_eq!(snap.clock.paused_flag_22bc, 0);
    assert!(!snap.clock.session_paused);
    assert_eq!(snap.clock.local_slot_0610, 1);

    // 地形面=w3e 单一源（引擎存储口径 w−1/h−1）。
    let t = snap.terrain.expect("Booty Bay w3e 在档");
    let terrain = chain.session().terrain().expect("会话语料同源");
    assert_eq!((t.w3e_version, t.width, t.height), (11, 193, 97));
    assert_eq!((t.engine_width, t.engine_height), (192, 96));
    assert_eq!(t.tiles, 193 * 97);
    assert_eq!(t.tileset_letter, terrain.tileset_letter);
    assert_eq!(t.tileset_flag, terrain.tileset_flag);

    // 玩家槽面：HM3W 声明计数（E-0229 增补面3②）与 w3i `[+4]==1` 重算对拍。
    let meta = chain.session().metadata();
    assert_eq!(meta.hm3w_flags, 0x1c14, "名后 flags（变长偏移）");
    assert_eq!(snap.players.declared_slots, meta.hm3w_player_slots);
    assert_eq!(snap.players.declared_slots, 2, "Booty Bay 双人对战槽");
    assert_eq!(snap.players.counted_slots, 2, "w3i 玩家项 [+4]==1 双命中");
    assert!(snap.players.slots_consistent, "两计数对拍一致");
    assert_eq!(snap.players.items.len(), snap.hud.player_count);
    assert_eq!(snap.players.pending, PLAYER_PENDING);
    for slot in snap.players.items.iter() {
        assert_eq!(slot.counted_slot, slot.fields_a[1] == Some(1));
        assert_eq!(slot.name, String::from_utf8_lossy(&slot.name_raw));
    }
    // 名字非空（真档玩家名在流上可读；编码语义仍 UNPROVEN——只断言非空）。
    assert!(snap.players.items.iter().all(|s| !s.name.is_empty()));

    // 实体面：doo 头 v7/子格式 9/2011 条 → 全过两段门。
    assert_eq!(snap.entities.doo_outcome, DooOutcomeKind::Loaded);
    assert!(snap.entities.doo_header_present);
    assert_eq!(snap.entities.placed, 2011);
    assert_eq!(snap.entities.rejected, 0);
    assert!(snap.entities.anomalies.is_empty(), "良构语料异常台账空");
    assert_eq!(snap.entities.pending_fields.len(), 5);
    assert!(!snap.entities.operational_units, "红线：实体≠可操作单位");

    // 选择模型空档 + 模型声明清单。
    assert!(snap.selection.is_empty());
    assert_eq!(snap.models, MODEL_DECLARATIONS);

    // 未装配前置快照的快照面：实体空档（Absent）。
    let bare = mk_chain("bare");
    let snap = bare.world_state();
    assert_eq!(snap.entities.doo_outcome, DooOutcomeKind::Absent);
    assert!(!snap.entities.doo_header_present);
    assert_eq!((snap.entities.placed, snap.entities.rejected), (0, 0));
    assert!(snap.terrain.is_some(), "地形不依赖前置快照");
}

// ===== 面二：选择模型（实体存在性门；模型层不上线） =====

#[test]
fn selection_model_gates_on_prelude_entities() {
    let mut chain = mk_chain("sel");
    assert!(chain.selection().is_empty());
    // 未装配/未知 id 均拒（模型层门）。
    assert!(!chain.select_entity(EntityId::new(u32::MAX)));

    let db = open_db();
    let families = open_families();
    chain.assemble_prelude(&db, &families);
    let first = chain
        .prelude()
        .unwrap()
        .entities
        .instances()
        .next()
        .expect("真档实体非空")
        .entity_id;
    let second = chain
        .prelude()
        .unwrap()
        .entities
        .instances()
        .nth(1)
        .expect("Booty Bay 2011 条")
        .entity_id;
    assert_ne!(first, second);

    assert!(chain.select_entity(first));
    assert_eq!(chain.selection().ids(), vec![first]);
    // 单选替换语义。
    assert!(chain.select_entity(second));
    assert_eq!(chain.selection().ids(), vec![second]);
    assert!(
        !chain.select_entity(EntityId::new(u32::MAX)),
        "未知 id 不动选择"
    );
    assert_eq!(chain.selection().ids(), vec![second]);
    // 快照投影同一选择集。
    assert_eq!(chain.world_state().selection, vec![second]);
    chain.clear_selection();
    assert!(chain.world_state().selection.is_empty());
}

// ===== 面三：单位命令提交（0x10/0x11 → 泵 fire；实时门/发送者门保持） =====

#[test]
fn unit_orders_walk_outbox_chain_pump() {
    let mut chain = mk_chain("order");
    let mut host = FullHost::default();
    open_gate(&mut chain, &mut host);
    // 实时门放行 0x10..0x15 需 e460 前置全放行位（E-0210 门面——不发明语义）。
    chain.set_pump_gate_env(GateEnv {
        admit_all: true,
        ..GateEnv::default()
    });
    chain.register_tick_handlers();

    // 0x11 目标点：22B 勘正形 wire 序（E-0250 事实G：[u16][u32×3][f32×2]）。
    let rec = chain
        .submit_unit_order(
            UnitOrder::point_order(0xd0012, 100.0, -200.5),
            &SendGateReadings::OPEN,
        )
        .expect("目标点可编码过出站门");
    assert_eq!((rec.subcode, rec.code), (0x11, 0x000a_0011));
    assert_eq!(rec.name, "UnitOrderTargetPoint");
    assert_eq!(rec.payload.len(), 22, "E-0250 事实G 勘正形");
    assert_eq!(chain.input_bus_mut().outbox().len(), 1);
    let rec = chain.flush_outbox(0x1f, 0x42, 0, false).expect("非空缓冲");
    assert_eq!(rec.frame, 0x1f);
    assert_eq!(chain.command_chain().len(), 1);
    let rep = chain.frame(&mut host, 25).expect("走时门开");
    assert!(rep.gate_open);
    let fired = fired_events(&chain);
    assert_eq!(fired.len(), 1);
    match fired[0] {
        DispatchEvent::Fired(d) => {
            assert_eq!((d.subcode, d.code, d.sender), (0x11, 0x000a_0011, 0));
            assert_eq!(d.name, "UnitOrderTargetPoint");
            assert_eq!(
                d.values,
                vec![
                    WireValue::Word(0),
                    WireValue::Dword(0xd0012),
                    WireValue::Dword(100.0f32.to_bits()),
                    WireValue::Dword((-200.5f32).to_bits()),
                    WireValue::Float(0.0),
                    WireValue::Float(0.0)
                ]
            );
        }
        other => panic!("应 Fired，得 {other:?}"),
    }
    assert_eq!(chain.command_chain().len(), 0, "记录链排空");

    // 0x10 基本命令：word+dword×3 wire 序。
    let rec = chain
        .submit_unit_order(
            UnitOrder::Basic {
                a: 7,
                b: 1,
                c: 2,
                d: 3,
            },
            &SendGateReadings::OPEN,
        )
        .expect("基本命令可编码");
    assert_eq!((rec.subcode, rec.code), (0x10, 0x000a_0010));
    assert_eq!(rec.payload.len(), 14);
    assert!(chain.flush_outbox(0x1f, 0x42, 0, false).is_some());
    chain.frame(&mut host, 50).expect("走时门开");
    let fired = fired_events(&chain);
    assert_eq!(fired.len(), 2);
    match fired[1] {
        DispatchEvent::Fired(d) => {
            assert_eq!((d.subcode, d.code), (0x10, 0x000a_0010));
            assert_eq!(d.name, "UnitOrderBasic");
            assert_eq!(
                d.values,
                vec![
                    WireValue::Word(7),
                    WireValue::Dword(1),
                    WireValue::Dword(2),
                    WireValue::Dword(3)
                ]
            );
        }
        other => panic!("应 Fired，得 {other:?}"),
    }
    assert_eq!(chain.command_chain().len(), 0);
}

/// 实时门语义保持：默认门 env（admit_all=false）下 0x11 被 RealtimeGate 抑制
/// ——单位族不在 `realtime_admit` 恒放行集（E-0210 门面，非本链发明）。
#[test]
fn unit_order_blocked_by_default_realtime_gate() {
    let mut chain = mk_chain("order_gate");
    let mut host = FullHost::default();
    open_gate(&mut chain, &mut host);
    chain
        .submit_unit_order(
            UnitOrder::point_order(0xd0012, 0.0, 0.0),
            &SendGateReadings::OPEN,
        )
        .expect("出站门只看发送门读数");
    assert!(chain.flush_outbox(0x1f, 0x42, 0, false).is_some());
    chain.frame(&mut host, 25).expect("帧");
    assert!(fired_events(&chain).is_empty());
    assert!(chain
        .command_chain()
        .journal()
        .iter()
        .any(|r| r.events.iter().any(|e| matches!(
            e,
            DispatchEvent::Suppressed {
                subcode: 0x11,
                reason: SuppressReason::RealtimeGate,
                ..
            }
        ))));
}

// ===== 面四：WaitWorld→Live 链 + 两域分立 =====

#[test]
fn enter_live_chain_and_two_domain_separation() {
    let mut chain = mk_chain("live");
    let rec = chain.enter_live(ok_obs()).expect("外部观测应过门");
    assert_eq!(rec.session_phase_before, Phase::WaitWorld);
    assert_eq!(rec.world_phase_at_entry, WorldPhase::WaitWorld);
    assert_eq!(rec.live.source, ObservationSource::OtherMachineProbe);
    assert_eq!(rec.live.t_ms, 7000);
    assert_eq!(chain.session().phase(), Phase::Live);
    // 世界域不动：Live 只是会话观测簿记。
    assert_eq!(chain.world().phase(), WorldPhase::WaitWorld);
    assert_eq!(chain.chain_phase(), ChainPhase::WaitWorld);
    let snap = chain.world_state();
    assert_eq!(snap.hud.phase, Phase::Live);
    assert_eq!(snap.clock.world_phase, WorldPhase::WaitWorld);

    // 来源纪律：本机/模型自观测拒，零残留。
    let mut chain2 = mk_chain("live_self");
    let mut obs = ok_obs();
    obs.source = ObservationSource::HeadlessSelf;
    let err = chain2.enter_live(obs).expect_err("自观测必须拒绝");
    assert!(err.reason().contains("E-0206"));
    assert_eq!(chain2.session().phase(), Phase::WaitWorld);
    assert!(chain2.session().live_entry().is_none());

    // 反向分立：世界初始化到 Playing 不推导 Live。
    let mut chain3 = mk_chain("live_world");
    let mut host = FullHost::default();
    chain3.begin_world(&mut host, true, 0, 0).unwrap();
    open_gate(&mut chain3, &mut host);
    assert_eq!(chain3.chain_phase(), ChainPhase::Playing);
    assert_eq!(chain3.world().phase(), WorldPhase::Playing);
    assert_eq!(
        chain3.session().phase(),
        Phase::WaitWorld,
        "世界 Playing≠Live"
    );
    assert!(!chain3.session().phase_history().contains(&Phase::Live));
    let snap = chain3.world_state();
    assert_eq!(snap.clock.chain_phase, ChainPhase::Playing);
    assert_eq!(snap.hud.phase, Phase::WaitWorld);
}
