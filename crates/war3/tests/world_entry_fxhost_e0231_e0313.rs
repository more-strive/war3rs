//! 帧宿主接线验收（E-0231 事实G＋E-0313「增补（FXENV-EV2）」B 节消费；FXHOST-W
//! 2026-12-07 纯消费写码窗，零 REA job 零新 E-ID 零 War3.exe；同日 EV4-W 消费窗
//! 增补**面七**＝EV4 E 节光照槽读序 ②③⑦ 帧；同日 FHDRV-W 消费窗增补**面八~十二**
//! ＝E-0313 增补（FXENV-EV6）§A 走查容器 FUN_6f099210 派发模型：帧宿主臂重锚进
//! 槽 11 自派发语境（门序/槽 12/13 注册/子链槽 9 递归/首走 latch/块 dt 级联）＋
//! EV6 摘要与 e94a raw 在库机械锚）；2026-12-08 FHDRV-W 追补窗增补**面十三~十七**
//! ＝E-0313 增补（FXENV-EV2/EV3）CPU 帧走查合同（取值链前置于主门/翻转与矩形 A/B
//! 交换回存/剪裁推弹数值站序/槽 11 三实参与帧宿主落账）；2026-12-09 FHDRV-W3
//! 消费窗增补**面十八~二十一**＝E-0313 增补（FHDRV-EV5，R203）契约 C-EV5-1..6
//! 消费（写方链链式承载/门关保留/溢出臂/e0313k 机械锚/OS→UI 对拍）：
//!
//! 正常对局帧链（[`WorldEntryChain::frame`]／[`FrameDriver::push_frame`]）把泵步
//! 累计的 `[CGameUI+0x238]`（IdleTick 载荷累计——E-0231 事实G `FUN_6f361830`
//! 写站，产品=`TickConsumers.idle_ui.idle_secs_238`）交给
//! [`FxEnvState::advance_frame`]（EV4 E 定谳内序＝⑬环境推进〔贴花→闪电〕先于
//! ⑭池₁ TextTag @0x6f368892<0x6f3688ba 地址序勘正）并按帧尾清零字节钉
//! （`mov [esi+0x238],0` @0x6f368a51）清零。AsyncIdleTick 的 +0x23c 累计
//! ＝**链式承载**（FHDRV-EV5 §A 写方链闭合＝U-FH-4 闭：deposit 侧
//! `FUN_6f3617d0` 累加存入体〔on_async_idle 既有模型面〕→帧宿主帧头取出清零
//! 0x6f3684af/0x6f3684ce→dt23c＝施加体 p1／`frame_host.traversal_p1`——随根
//! 槽 11 派发走，门关帧累加器保留）；精灵显式时钟与世界时钟不在本套件面。
//!
//! 断言全走**实际环境状态**（TextTag age／闪电 uv_phase／贴花相位 tick／光照域
//! snapshot_18c 与 slot_refresh_log）与既有报告读数（`hud_face().idle`／tick
//! journal `IdleDownstream`），不直调 `advance_frame`。
//!
//! 证据（在库，零新取证）：
//! - E-0231 事实G（三事件键消费链；IdleTick handler `FUN_6f34d440`→
//!   `FUN_6f361830` 累加 +0x238；cgameui getter 门）；
//! - E-0313 EV2 B 节（帧宿主 `FUN_6f368480` 中段读 +0x238→帧尾清零）；emu T4
//!   host 段（`host.todtag-adv`／`host.dt-clear` 0x6f368a51 字节钉）；
//! - E-0313 EV2 C/D 节＋消费注记三（`FUN_6f770670` 内序＝贴花链→闪电尾段；
//!   贴花 2^-8 门；闪电每帧体三段）；
//! - E-0313 EV4 E 节（面七：②槽 7 读 @0x6f368785→③槽 8 读 @0x6f368797→⑤天空站
//!   边界 @0x6f3687c0→⑦槽 7 二读 @0x6f3687f3→`[+0x18c..0x194]` 12B 直写
//!   @0x6f3687ff..0e；⑬环境推进 @0x6f368892 实参 `[+0x238]`＝U-FH-1 闭合→⑭池₁
//!   TextTag @0x6f3688ba）；`evidence/summaries/e0313d-fxenv-ev4-static.txt` §2。
//!
//! 缺证调用边不在断言面：④`FUN_6f1398e0(&A)` 消费体、⑧`FUN_6f770670(&A,&B,5.0f)`
//! 的 `[+0x38c]` 置位来源体（置位体 `FUN_6f346440` 的软浮和/阈——门读与定步支已随
//! 2026-12-09 FHHOST-W 接线，验收在 `world_entry_frame_host_gate_e0313.rs`）、⑫⑯模型站
//! （渲染域）、主支进入走查门 `FUN_6f0a2300`、
//! 帧宿主与泵主循环相对序（U-FH-2）、宿主槽 7/8 的 cbfn 绑定站（EV4 C 注册面恰
//! 6 站全在模型上＝显式输入登记）。
//!
//! 语料门：war3.mpq（Booty Bay 真档链）缺失即 panic（基准必在）。

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

mod common;

use war3::frame_driver::{FrameDriver, FrameInput};
use war3::game_input::mouse_event::CMouseEvent;
use war3::game_input::world_pick::{HoveredEntity, PickEntityKind, WorldPickInput};
use war3::game_session::{self, LoadPolicy, StartOutcome};
use war3::netsession::DESCRIPTOR_DWORDS;
use war3::tick_runtime::{JournalOp, WorldTickHost};
use war3::world_entry::{
    mouse_hit_walk, FrameBlocked, FrameTailEvent, FrameTailMouseState, FrameWalkEvent,
    FrameWalkNode, HoverJournalEvent, MouseHitEvent, SceneSyncEvent, SceneSyncKind,
    WorldEntryChain, WALKER_ROOT_FLAGS_CONVENTION, WALKER_VT_SHARED_INSTALL_COUNT,
    WALK_FLAG_GATE_A, WALK_FLAG_GATE_B, WALK_FLAG_LATCH, WALK_FLAG_STATE_MASK,
};
use war3::world_runtime::fx_env::daynight::{
    LightColormapObject, LightDomainConfig, LightSlotCallback, LightSlotHost, LightSlotRecord,
    LIGHT_SLOT_INDEX, LIGHT_SLOT_INDEX_SNAPSHOT_SRC, SLOT_GATE_REFRESH,
};
use war3::world_runtime::fx_env::image_splat::UberSplatDataRow;
use war3::world_runtime::fx_env::lightning::LightningDataRow;
use war3::worldclock::PAYLOAD_SCALE;
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 仓库根（证据机械锚读点；面十二）。
const REPO: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
/// EV6 静态摘要身份钉（纯 LF；2026-12-07 sha256sum 原字节实算＝LF 归一同值）。
const EV6_SUMMARY_SHA: &str = "b12cb15763c6188867263958b3122259b5448488d8479b046293f71d634a0036";
/// e94a raw（走查容器体伪码在库件）身份钉。
const E94A_RAW_SHA: &str = "5657f6aef9cb4dc962a12ebf0d29566239e9aec03e1f9f01c464c0bb68378214";
/// EV3（FHDRV-EV3）静态摘要身份钉（纯 LF；2026-12-08 sha256sum 原字节实算）。
const EV3_SUMMARY_SHA: &str = "558d23f52aeed5e45f81a813c584932628b20b22115f14ad66237583e7610d10";
/// EV2（FHDRV-EV2）静态摘要身份钉（纯 LF；同法实算）。
const EV2_SUMMARY_SHA: &str = "8d44addf14049537fd0cb401661729d4ceb56067f340df82aa868af335717424";
/// EV5（FHDRV-EV5）静态摘要身份钉（纯 LF；2026-12-09 sha256sum 原字节实算＝
/// 双跑同哈希，R203 取证窗登记值）。
const EV5_SUMMARY_SHA: &str = "131000aa0792beee513bd8fe509483f37dc90cdc5016ea4815bf00a95476beeb";

fn read_ev(rel: &str) -> Vec<u8> {
    std::fs::read(format!("{REPO}/{rel}")).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// war3.mpq 档内 (2)BootyBay.w3m 提取到临时盘（world_entry_e0231 同法）。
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
    let tmp = std::env::temp_dir().join(format!("fxhost_booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

/// 装载完成的会话（Booty Bay）。
fn loaded_session(tag: &str) -> game_session::GameSession {
    let tmp = booty_path(tag);
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    }
}

/// 入口链（2 槽、本机槽 1——跳过自适应支；world_entry_e0231 基线）。
fn mk_chain(tag: &str) -> WorldEntryChain {
    WorldEntryChain::new(loaded_session(tag), NonZeroUsize::new(2).unwrap(), 1)
}

/// 合并 host：worldstart 全门放行（rate=0 档＝每 turn 3 子步 15ms）+ tick 宿主
/// 信用供给 25/步；事实G 消费者门读数（CGameUI 在场等）由 `consumer_gates` 显式
/// 开关——帧宿主步与累加写门同一读数域（E-0231 事实G getter 门同型）。
#[derive(Default)]
struct FullHost {
    /// CGameUI 在场读数（默认关＝消费链零边；开＝累加+帧宿主步活跃）。
    consumer_gates: bool,
}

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
        Some(25) // 有限信用（PAUSED 回充形态可退出；本套件不进暂停面）
    }
    fn cgameui_present(&mut self) -> bool {
        self.consumer_gates
    }
    fn idle_second_hop_armed(&mut self) -> bool {
        self.consumer_gates
    }
    fn cgameui_258_zero(&mut self) -> bool {
        self.consumer_gates
    }
    fn timer_batch_gate_3c(&mut self) -> bool {
        self.consumer_gates
    }
    fn timer_gate_38(&mut self) -> bool {
        self.consumer_gates
    }
    fn command_pump(&mut self, _event: war3::worldclock::ClockEvent) {}
    fn hud_refresh(&mut self, _cause: war3::tick_runtime::HudRefreshCause) {}
}

/// F3 开跑合法链（join→state3→playing；站体单一源，触发源已证=记录流 0x1c GameReady 类键 0x4009007f·显式注入纪律沿守）。
fn open_gate(chain: &mut WorldEntryChain, host: &mut FullHost) {
    let desc = [0u32; DESCRIPTOR_DWORDS];
    assert!(chain.net_join(host, 0, 1, true, &desc, 1, 7).unwrap());
    assert!(chain.net_event_state3(host, 0, 1).unwrap());
    assert!(chain.net_event_playing(host, 0, 1).unwrap());
}

/// 空程序脚本车道（fx_env 宿主=TickExecCore；空字流装载遍零函数＝合法车道）。
fn install_empty_lane(chain: &mut WorldEntryChain) {
    chain
        .install_script_lane(Vec::new(), Vec::new())
        .expect("空字流车道装载");
}

/// fx 环境观测件：TextTag（age）＋闪电（uv_phase，TCS=2.0）＋贴花（birth=1.0s）。
/// 返回 (texttag 句柄, lightning 句柄, ubersplat 句柄)。
fn seed_fx_observables(chain: &mut WorldEntryChain) -> (i32, i32, i32) {
    let domain = chain.script_exec_mut().expect("车道在");
    let fx = domain.core.fx_env_mut();
    // 池₁ TextTag（初 flags=ACTIVE|PERMANENT、age=0、lifespan=100）。
    let tt = fx.texttags.create_text_tag();
    assert!(tt != 0, "池未满（首个句柄=99，0=null）");
    // 闪电：合成行（AvgSegLen=20→n=7、TCS=2.0、NS=0.5）；A=(0,0,0) B=(100,0,0)。
    fx.lightning.table.insert_row(LightningDataRow {
        name: "FXHOST".to_string(),
        comment: String::new(),
        dir: String::new(),
        file: String::new(),
        texture_path: None,
        avg_seg_len: 20.0,
        width: 3.0,
        color: 0xFFFF_FFFF,
        noise_scale: 0.5,
        tex_coord_scale: 2.0,
        duration: 3.0,
        valid: true,
    });
    let lt = fx.lightning.add_lightning_ex(
        Some("FXHOST"),
        false,
        0.0,
        0.0,
        0.0,
        100.0,
        0.0,
        0.0,
        |_, _| true,
    );
    assert!(lt != 0, "闪电句柄=索引+1");
    // 贴花：合成行（birth=1.0s=256 tick、pause=0、decay=2.0s）。
    fx.image_splat.ubersplat_table.insert_row(UberSplatDataRow {
        name: "FXHOST".to_string(),
        comment: String::new(),
        dir: String::new(),
        file: String::new(),
        texture_path: String::new(),
        scale: 2.0,
        birth_time: 1.0,
        pause_time: 0.0,
        decay: 2.0,
        blend_mode: 0,
        start_color: 0xFFFF_FFFF,
        middle_color: 0xFFFF_FFFF,
        end_color: 0xFFFF_FFFF,
        sound: String::new(),
    });
    let ub = fx
        .image_splat
        .create_ubersplat(0.0, 0.0, "FXHOST", 255, 255, 255, 255, false, false);
    assert!(ub >= 0, "贴花槽分配（headless 图像面零失败）");
    (tt, lt, ub)
}

/// 泵步 IdleTick 载荷（机械同式：`(emitted_ms as f64 as f32) * PAYLOAD_SCALE`；
/// RATE_TABLE[0]=3 子步×5ms=15ms）。
fn idle_dt_15ms() -> f32 {
    15.0f32 * PAYLOAD_SCALE
}

/// 闪电 uv_phase 一步（每帧体 ①：f32 和 addss 先行→CRT fmod f64 域→as f32）。
fn uv_phase_step(dt: f32, phase: f32) -> f32 {
    (f64::from(dt + phase) % f64::from(2.0f32)) as f32
}

/// 贴花相位 tick（`trunc(dt×256)`；dt≤2^-8 门=0 tick 不推）。
fn uber_tick(dt: f32) -> i32 {
    war3::world_runtime::fx_env::cvttss2si_i32(dt * 256.0f32)
}

// ===== 面一：IdleTick 累计值进入环境推进＋帧尾清零（契约行 1–4） =====

/// 门开帧：泵 3 子步 15ms→IdleTick 0.015 累计→帧宿主步推进三域→帧尾清零。
#[test]
fn idle_accumulation_enters_fx_env_advance_and_frame_tail_clears() {
    let mut chain = mk_chain("adv");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    install_empty_lane(&mut chain);
    let (tt, lt, ub) = seed_fx_observables(&mut chain);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;

    let dt = idle_dt_15ms();
    let r1 = chain.frame(&mut host, 30).expect("帧 1");
    assert!(r1.gate_open);
    assert!(r1.cause.idle_tick, "本帧派发 IdleTick");

    // 累计面：journal IdleDownstream 记录消费时刻累加器读数=本帧载荷。
    let idle_down = chain
        .ticks()
        .journal()
        .iter()
        .filter_map(|e| match e.op {
            JournalOp::IdleDownstream { secs_238, .. } => Some(secs_238),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(idle_down, vec![dt], "IdleTick 载荷累计进入累加器（事实G）");

    // 推进面（实际环境状态）：池₁ TextTag age／闪电 uv_phase／贴花相位 tick。
    let fx = chain.script_exec_mut().unwrap().core.fx_env();
    let rec = fx.lightning.get(lt).unwrap();
    let uber = fx.image_splat.ubersplat(ub).unwrap();
    assert_eq!(fx.texttags.get(tt).unwrap().age.to_bits(), dt.to_bits());
    assert_eq!(
        rec.uv_phase.to_bits(),
        uv_phase_step(dt, 0.0).to_bits(),
        "闪电相位=每帧体①经帧链驱动"
    );
    assert_eq!(uber.phase_start_tick, uber_tick(dt), "贴花+4=tick 前进");

    // 帧尾清零面（0x6f368a51）：帧后累加器读数归零（hud_face 既有读数）。
    assert_eq!(
        chain.hud_face().idle.idle_secs_238,
        0.0,
        "帧尾清零＝下一帧读数归零"
    );
    // AsyncIdle 累计＝链式承载（FHDRV-EV5 §A 写方链闭合＝U-FH-4 闭）：本帧
    // delta=30→0.03 在帧宿主帧头取出清零（0x6f3684af/0x6f3684ce）——帧后读数
    // 归零，取走值落 traversal_p1（面十八专测）。
    assert_eq!(
        chain.hud_face().idle.async_secs_23c.to_bits(),
        0.0f32.to_bits(),
        "帧头取出清零＝链式承载（C-EV5-1）"
    );
}

// ===== 面二：下一帧无新累计＝无重复消费（契约行 4） =====

/// ts 停走（delta=0→无 turn→无 IdleTick）帧：dt=0.0 推进，age/uv_phase/贴花
/// 位型逐位不变——累计值不被二次消费。
#[test]
fn next_frame_without_new_accumulation_consumes_zero() {
    let mut chain = mk_chain("no2x");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    install_empty_lane(&mut chain);
    let (tt, lt, ub) = seed_fx_observables(&mut chain);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;

    let dt = idle_dt_15ms();
    chain.frame(&mut host, 30).expect("帧 1");
    chain.frame(&mut host, 60).expect("帧 2"); // 再 15ms→age=dt+dt
    let age2 = dt + dt;
    let phase2 = uv_phase_step(dt, uv_phase_step(dt, 0.0));
    let tick2 = uber_tick(dt) + uber_tick(dt);

    // 帧 3：ts 不走（60→60）→delta=0→预算枯竭（余 10<25）→零子步零 IdleTick。
    let r3 = chain.frame(&mut host, 60).expect("帧 3");
    assert!(!r3.cause.idle_tick, "无新累计帧零 IdleTick");
    assert_eq!(r3.cause.game_ticks, 0);
    let fx = chain.script_exec_mut().unwrap().core.fx_env();
    let rec = fx.lightning.get(lt).unwrap();
    let uber = fx.image_splat.ubersplat(ub).unwrap();
    assert_eq!(
        fx.texttags.get(tt).unwrap().age.to_bits(),
        age2.to_bits(),
        "dt=0 帧 age 位型不变＝无重复消费"
    );
    assert_eq!(rec.uv_phase.to_bits(), phase2.to_bits());
    assert_eq!(uber.phase_start_tick, tick2);
    assert_eq!(chain.hud_face().idle.idle_secs_238, 0.0);
}

// ===== 面三：退出后拒绝推进（契约行 6） =====

/// ExitToMenu 后 frame=Err(SessionExited)（帧宿主步不达），fx_env 状态冻结。
#[test]
fn exit_refuses_frame_host_advance() {
    let mut chain = mk_chain("exit");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    install_empty_lane(&mut chain);
    let (tt, lt, _ub) = seed_fx_observables(&mut chain);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;

    let dt = idle_dt_15ms();
    chain.frame(&mut host, 30).expect("帧 1");
    let age1 = chain
        .script_exec_mut()
        .unwrap()
        .core
        .fx_env()
        .texttags
        .get(tt)
        .unwrap()
        .age;
    assert_eq!(age1.to_bits(), dt.to_bits());
    let phase1 = chain
        .script_exec_mut()
        .unwrap()
        .core
        .fx_env()
        .lightning
        .get(lt)
        .unwrap()
        .uv_phase;

    // 退出链（glue 离场三段）→ Exited；帧拒绝＝帧宿主步不达。
    use war3::game_session::{CommandResult, SessionCommand};
    match chain.session_mut().submit(SessionCommand::ExitToMenu) {
        CommandResult::Exited(_) => {}
        other => panic!("应 Exited，得 {other:?}"),
    }
    assert_eq!(chain.frame(&mut host, 60), Err(FrameBlocked::SessionExited));
    let fx = chain.script_exec_mut().unwrap().core.fx_env();
    assert_eq!(
        fx.texttags.get(tt).unwrap().age.to_bits(),
        age1.to_bits(),
        "拒绝帧不推进"
    );
    assert_eq!(fx.lightning.get(lt).unwrap().uv_phase, phase1);
}

// ===== 面四：无脚本域路径（契约行 7） =====

/// 车道未装＝无 fx_env 推进目标：帧不 panic、两累加器每帧随帧宿主体清零
/// （[+0x238] 帧尾直写＋[+0x23c] 帧头取出清零＝FHDRV-EV5 §A 链式承载，C-EV5-1）。
#[test]
fn no_script_lane_clears_both_accumulators_chain_borne() {
    let mut chain = mk_chain("nolane");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    assert!(chain.script_exec_mut().is_none(), "车道未装前置");

    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    chain.frame(&mut host, 30).expect("帧 1");
    assert!(chain.script_exec_mut().is_none());
    assert_eq!(
        chain.hud_face().idle.idle_secs_238,
        0.0,
        "无车道帧宿主步清零照跑（帧尾直写无车道分支）"
    );
    assert_eq!(
        chain.hud_face().idle.async_secs_23c.to_bits(),
        0.0f32.to_bits(),
        "+0x23c 帧头取出清零随帧宿主体走（C-EV5-1）"
    );

    chain.frame(&mut host, 60).expect("帧 2");
    assert_eq!(chain.hud_face().idle.idle_secs_238, 0.0);
    assert_eq!(
        chain.hud_face().idle.async_secs_23c.to_bits(),
        0.0f32.to_bits()
    );
}

// ===== 面五：门关＝累加与消费两侧同眠（契约行 5） =====

/// cgameui_present=false：零累计（journal 零 IdleDownstream 边）零消费
/// （fx_env 全零）——帧宿主步与累加写门同一读数域。
#[test]
fn consumer_gate_closed_dormant_on_both_sides() {
    let mut chain = mk_chain("gateoff");
    let mut host = FullHost::default(); // consumer_gates=false
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    install_empty_lane(&mut chain);
    let (tt, lt, ub) = seed_fx_observables(&mut chain);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;

    chain.frame(&mut host, 30).expect("帧 1");
    chain.frame(&mut host, 60).expect("帧 2");
    let idle_edges = chain
        .ticks()
        .journal()
        .iter()
        .filter(|e| matches!(e.op, JournalOp::IdleDownstream { .. }))
        .count();
    assert_eq!(idle_edges, 0, "门关＝零累加边（dispatch_event 既有门）");
    let fx = chain.script_exec_mut().unwrap().core.fx_env();
    assert_eq!(fx.texttags.get(tt).unwrap().age, 0.0, "门关＝帧宿主步不达");
    assert_eq!(fx.lightning.get(lt).unwrap().uv_phase, 0.0);
    assert_eq!(fx.image_splat.ubersplat(ub).unwrap().phase_start_tick, 0);
}

// ===== 面六：FrameDriver 正常帧链路径（任务书「从正常 FrameDriver…帧入口驱动」） =====

/// `FrameDriver::push_frame` 同步获得帧宿主步（接线在 chain.frame 内——驱动器
/// 零改动随链获得）：推进+清零+无重复消费全链一致。
#[test]
fn frame_driver_push_frame_wires_same_step() {
    let chain = mk_chain("driver");
    let host = FullHost {
        consumer_gates: true,
    };
    let mut driver = FrameDriver::new(chain, host);
    let mut handles = (0i32, 0i32, -1i32);
    driver.act(|chain, host| {
        chain.begin_world(host, true, 0xaa, 0xbb).unwrap();
        open_gate(chain, host);
        chain.register_tick_handlers();
        install_empty_lane(chain);
        handles = seed_fx_observables(chain);
        chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    });

    let dt = idle_dt_15ms();
    let rep = driver.push_frame(FrameInput::tick(30));
    assert!(rep.drive.expect("帧报告").cause.idle_tick);
    let (tt, lt, _ub) = handles;
    let fx = driver
        .chain_mut()
        .script_exec_mut()
        .expect("车道在")
        .core
        .fx_env();
    assert_eq!(
        fx.texttags.get(tt).unwrap().age.to_bits(),
        dt.to_bits(),
        "正常帧链驱动同一帧宿主步"
    );
    assert_eq!(
        fx.lightning.get(lt).unwrap().uv_phase.to_bits(),
        uv_phase_step(dt, 0.0).to_bits()
    );
    assert_eq!(driver.chain().hud_face().idle.idle_secs_238, 0.0);

    // 无新累计帧（ts 停走）同链一致：位型不变。
    driver.push_frame(FrameInput::tick(60));
    let age2 = dt + dt;
    let phase2 = uv_phase_step(dt, uv_phase_step(dt, 0.0));
    driver.push_frame(FrameInput::tick(60));
    let fx = driver
        .chain_mut()
        .script_exec_mut()
        .expect("车道在")
        .core
        .fx_env();
    assert_eq!(fx.texttags.get(tt).unwrap().age.to_bits(), age2.to_bits());
    assert_eq!(
        fx.lightning.get(lt).unwrap().uv_phase.to_bits(),
        phase2.to_bits()
    );
}

// ===== 面七：光照槽读序（E-0313 EV4 E ②③⑦；snapshot_18c＝第二次槽 7 读数） =====

/// 正常对局帧入口：②槽 7 读→③槽 8 读（刷新分派点本身）→⑤天空站边界→⑦槽 7 二读
/// 12B 直写 `[+0x18c..0x194]`。可区分向量＝槽 7 绑 cb A（blend 位型＝emu L.A1
/// `0x3eaaaaab`，a=2、b=3、T=0.5）使首读提交后快照可观测变化，二读零分派
/// （`slot_refresh_log`＝[7,8] 不增）；snapshot_18c 字 0＝blend 位型、字 1/2＝canary
/// （槽 7＝4B 型提交）。宿主槽 7/8 的 cbfn 绑定站未取证＝显式输入（登记）；
/// 槽 8 空回调＝仅清门。IdleTick 推进与帧尾清零保持。
#[test]
fn light_slot_reads_write_snapshot_18c_from_second_slot7_read() {
    let mut chain = mk_chain("lslot");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    install_empty_lane(&mut chain);
    let (tt, lt, ub) = seed_fx_observables(&mut chain);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;

    // 光照域装配（EV4 B 读式槽值 a=2/b=3）＋宿主槽记录显式建立与注册。
    {
        let fx = chain.script_exec_mut().unwrap().core.fx_env_mut();
        fx.daynight.apply_light_domain_config(LightDomainConfig {
            scaled_anim_time: 2.0,
            day_hours: 3.0,
        });
        fx.daynight.time_of_day = 0.5;
        let mut table: Vec<Option<LightSlotRecord>> = vec![None; LIGHT_SLOT_INDEX + 1];
        table[LIGHT_SLOT_INDEX_SNAPSHOT_SRC] = Some(LightSlotRecord {
            gate: SLOT_GATE_REFRESH, // bit1 清＝vt+4 臂（提交）
            snapshot: [40.0, -3.0, 9.5],
            ..LightSlotRecord::default()
        });
        table[LIGHT_SLOT_INDEX] = Some(LightSlotRecord {
            gate: SLOT_GATE_REFRESH, // 空回调＝仅清门
            snapshot: [5.0, 6.0, 7.0],
            ..LightSlotRecord::default()
        });
        fx.daynight.light.colormap_obj_19c = Some(LightColormapObject {
            slot_host: Some(LightSlotHost { slot_table: table }),
        });
        fx.daynight
            .register_host_slot_callback(
                LIGHT_SLOT_INDEX_SNAPSHOT_SRC,
                LightSlotCallback::DayBlend,
                0.0,
            )
            .expect("槽 7 在表");
    }

    let dt = idle_dt_15ms();
    let r1 = chain.frame(&mut host, 30).expect("帧 1");
    assert!(r1.cause.idle_tick, "本帧派发 IdleTick");

    let fx = chain.script_exec_mut().unwrap().core.fx_env();
    let dn = &fx.daynight;
    // 读序＝EV4 E ②③（刷新分派各 1；⑦二读零分派）。
    assert_eq!(
        dn.light.slot_refresh_log,
        vec![LIGHT_SLOT_INDEX_SNAPSHOT_SRC, LIGHT_SLOT_INDEX],
        "EV4 E ②③ 读序＝槽7→槽8"
    );
    assert_eq!(dn.light.slot_refresh_dispatches, 2, "二读不再分派");
    assert_eq!(dn.light.last_slot_refresh_arm, Some(4), "槽 7 臂＝vt+4");
    // snapshot_18c＝第二读 12B：字 0＝cb A 提交位型（L.A1 0x3eaaaaab），
    // 字 1/2＝canary（4B 型提交不动预置字）。
    assert_eq!(
        dn.light.snapshot_18c[0].to_bits(),
        0x3EAA_AAAB,
        "⑦二读写 [+0x18c]（emu L.A1 位型）"
    );
    assert_eq!(dn.light.snapshot_18c[1].to_bits(), (-3.0f32).to_bits());
    assert_eq!(dn.light.snapshot_18c[2].to_bits(), 9.5f32.to_bits());

    // IdleTick 推进与帧尾清零保持（面一同链）。
    assert_eq!(fx.texttags.get(tt).unwrap().age.to_bits(), dt.to_bits());
    assert_eq!(
        fx.lightning.get(lt).unwrap().uv_phase.to_bits(),
        uv_phase_step(dt, 0.0).to_bits()
    );
    assert_eq!(
        fx.image_splat.ubersplat(ub).unwrap().phase_start_tick,
        uber_tick(dt)
    );
    assert_eq!(chain.hud_face().idle.idle_secs_238, 0.0);

    // 下一帧：门已清＝零分派；snapshot_18c 位型保持（引擎每帧重写同一快照）。
    chain.frame(&mut host, 60).expect("帧 2");
    let fx = chain.script_exec_mut().unwrap().core.fx_env();
    assert_eq!(fx.daynight.light.slot_refresh_log.len(), 2, "门清＝零分派");
    assert_eq!(
        fx.daynight.light.snapshot_18c[0].to_bits(),
        0x3EAA_AAAB,
        "帧 2 二读同快照"
    );
}

// ===== 面八~十二：走查容器派发模型（E-0313 增补（FXENV-EV6）§A；FHDRV-W 2026-12-07） =====

/// 面八：缺省约定投影下（flags=0x2C，&3==0∧&4∧&8∧&0x20）每帧走查＝门序全开→
/// 槽 11/12/13 自派发序→块 dt 递减（0.0 缺省＝零变化）→无子链→无 latch（已置）；
/// 槽 11 臂效果与帧尾清零＝面一同链（journal 为本窗新观测面）。
#[test]
fn walk_default_convention_dispatches_slots_11_12_13_in_order() {
    let mut chain = mk_chain("walk8");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    install_empty_lane(&mut chain);
    let (tt, lt, ub) = seed_fx_observables(&mut chain);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;

    let dt = idle_dt_15ms();
    chain.frame(&mut host, 30).expect("帧 1");

    assert_eq!(
        chain.frame_walk_journal(),
        &[
            FrameWalkEvent::GetterChainRegistered,
            FrameWalkEvent::Slot11Dispatched {
                dt_p1: 0.0,
                fraction_p2: 0.0,
                rect_b_p3: [0.0; 4],
            },
            FrameWalkEvent::Slot12Dispatched,
            FrameWalkEvent::Slot13Dispatched,
            FrameWalkEvent::BlockDtDecremented {
                before: 0.0,
                after: 0.0
            },
        ],
        "缺省投影＝门序全开＋自派发序槽 11→12→13（EV6 §A）"
    );
    // 槽 11 臂效果与帧尾清零（面一同链——臂随派发执行）。
    let fx = chain.script_exec_mut().unwrap().core.fx_env();
    assert_eq!(fx.texttags.get(tt).unwrap().age.to_bits(), dt.to_bits());
    assert_eq!(
        fx.lightning.get(lt).unwrap().uv_phase.to_bits(),
        uv_phase_step(dt, 0.0).to_bits()
    );
    assert_eq!(
        fx.image_splat.ubersplat(ub).unwrap().phase_start_tick,
        uber_tick(dt)
    );
    assert_eq!(chain.hud_face().idle.idle_secs_238, 0.0);
}

/// 面九（a/b）：入口门关（&3≠0∧&0x20≠0）／主门关（&4∧&8 不全）＝走查全跳、
/// 槽 11 臂不达——帧内新累计**不清**（EV5 §C「清零站只在主支内」同形）。
#[test]
fn walk_entry_and_main_gate_closed_skip_arm_and_keep_accumulator() {
    // (a) 入口门关：flags=0x23（&3=3≠0∧&0x20≠0）。
    let mut chain = mk_chain("walk9a");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    install_empty_lane(&mut chain);
    let (tt, lt, ub) = seed_fx_observables(&mut chain);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    chain.frame_walk_state().root.flags_b0 = WALK_FLAG_STATE_MASK | WALK_FLAG_LATCH;

    let dt = idle_dt_15ms();
    chain.frame(&mut host, 30).expect("帧 1");
    assert_eq!(
        chain.frame_walk_journal(),
        &[FrameWalkEvent::EntryGateClosed],
        "入口门关＝体全跳（e94a raw 体入条件反德摩根）"
    );
    assert_eq!(
        chain.hud_face().idle.idle_secs_238.to_bits(),
        dt.to_bits(),
        "臂不达＝帧内新累计保留（清零站只在主支内）"
    );
    let fx = chain.script_exec_mut().unwrap().core.fx_env();
    assert_eq!(fx.texttags.get(tt).unwrap().age.to_bits(), 0.0f32.to_bits());
    assert_eq!(
        fx.lightning.get(lt).unwrap().uv_phase.to_bits(),
        0.0f32.to_bits()
    );
    assert_eq!(fx.image_splat.ubersplat(ub).unwrap().phase_start_tick, 0);

    // (b) 主门关：flags=0x20（&3==0 入体、&4/&8 不全＝取值链/派发/子链全跳）。
    let mut chain = mk_chain("walk9b");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    install_empty_lane(&mut chain);
    let (tt, lt, ub) = seed_fx_observables(&mut chain);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    chain.frame_walk_state().root.flags_b0 = WALK_FLAG_LATCH;

    chain.frame(&mut host, 30).expect("帧 1");
    assert_eq!(
        chain.frame_walk_journal(),
        &[
            FrameWalkEvent::GetterChainRegistered,
            FrameWalkEvent::MainGateClosed,
        ],
        "主门关＝取值链已跑（伪码行 44-48 先于主门行 49）、交换块/自派发/子链/latch 全跳"
    );
    assert_eq!(chain.hud_face().idle.idle_secs_238.to_bits(), dt.to_bits());
    let fx = chain.script_exec_mut().unwrap().core.fx_env();
    assert_eq!(fx.texttags.get(tt).unwrap().age.to_bits(), 0.0f32.to_bits());
    assert_eq!(fx.image_splat.ubersplat(ub).unwrap().phase_start_tick, 0);
    let _ = lt;
}

/// 面九（c）：派发复门关＋首走 latch（flags=0x0F＝&3≠0∧&4∧&8∧无 &0x20——入体走
/// &0x20==0 析支）：取值链照跑、槽 11/12/13 全跳、子链照走（此处无子链）、尾段
/// latch 置位持久（|=0x20）——次帧入口门关（&3≠0∧&0x20≠0）。
#[test]
fn walk_dispatch_gate_closed_children_still_walk_and_latch_persists() {
    let mut chain = mk_chain("walk9c");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    install_empty_lane(&mut chain);
    let (tt, _lt, _ub) = seed_fx_observables(&mut chain);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    chain.frame_walk_state().root.flags_b0 =
        WALK_FLAG_STATE_MASK | WALK_FLAG_GATE_A | WALK_FLAG_GATE_B;

    let dt = idle_dt_15ms();
    chain.frame(&mut host, 30).expect("帧 1");
    assert_eq!(
        chain.frame_walk_journal(),
        &[
            FrameWalkEvent::GetterChainRegistered,
            FrameWalkEvent::DispatchGateClosed,
            FrameWalkEvent::BlockDtDecremented {
                before: 0.0,
                after: 0.0
            },
            FrameWalkEvent::FirstWalkLatch {
                slot30_registered: true
            },
        ],
        "复门关＝自派发三槽跳、取值链/递减/latch 照走"
    );
    assert_eq!(
        chain.frame_walk_state().root.flags_b0,
        WALKER_ROOT_FLAGS_CONVENTION | WALK_FLAG_STATE_MASK,
        "latch 置位持久（|=0x20 写站，e94a raw 尾段行）"
    );
    assert_eq!(
        chain.hud_face().idle.idle_secs_238.to_bits(),
        dt.to_bits(),
        "槽 11 未派发＝累计不清"
    );
    assert_eq!(
        chain
            .script_exec_mut()
            .unwrap()
            .core
            .fx_env()
            .texttags
            .get(tt)
            .unwrap()
            .age
            .to_bits(),
        0.0f32.to_bits(),
        "臂不达"
    );

    // 次帧：latch 已置＋&3≠0＝入口门关（两读同域，EV6 §A 门序）。
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    chain.frame(&mut host, 60).expect("帧 2");
    assert_eq!(
        chain.frame_walk_journal(),
        &[FrameWalkEvent::EntryGateClosed],
        "latch 跨帧持久＝次帧入口门关"
    );
    assert_eq!(
        chain.hud_face().idle.idle_secs_238.to_bits(),
        (dt + dt).to_bits(),
        "两帧累计均未消费"
    );
}

/// 面十：派发态首走 latch（flags=0x0C＝&3==0∧&4∧&8∧无 &0x20）＝帧 1 派发三槽齐＋
/// 臂达＋latch 置位（0x0C→0x2C）；帧 2 无 latch 事件、派发照常（位 5 只置一次）。
#[test]
fn walk_first_walk_latch_fires_once_on_dispatching_flags() {
    let mut chain = mk_chain("walk10");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    install_empty_lane(&mut chain);
    let (tt, _lt, _ub) = seed_fx_observables(&mut chain);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    chain.frame_walk_state().root.flags_b0 = WALK_FLAG_GATE_A | WALK_FLAG_GATE_B;

    let dt = idle_dt_15ms();
    chain.frame(&mut host, 30).expect("帧 1");
    assert_eq!(
        chain.frame_walk_journal(),
        &[
            FrameWalkEvent::GetterChainRegistered,
            FrameWalkEvent::Slot11Dispatched {
                dt_p1: 0.0,
                fraction_p2: 0.0,
                rect_b_p3: [0.0; 4],
            },
            FrameWalkEvent::Slot12Dispatched,
            FrameWalkEvent::Slot13Dispatched,
            FrameWalkEvent::BlockDtDecremented {
                before: 0.0,
                after: 0.0
            },
            FrameWalkEvent::FirstWalkLatch {
                slot30_registered: true
            },
        ],
        "首走＝派发三槽齐＋latch 尾置（EV6 §A 尾段序）"
    );
    assert_eq!(
        chain.frame_walk_state().root.flags_b0,
        WALKER_ROOT_FLAGS_CONVENTION,
        "0x0C→0x2C（latch 位 5 就地写回）"
    );
    assert_eq!(
        chain
            .script_exec_mut()
            .unwrap()
            .core
            .fx_env()
            .texttags
            .get(tt)
            .unwrap()
            .age
            .to_bits(),
        dt.to_bits(),
        "臂随槽 11 派发达"
    );

    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    chain.frame(&mut host, 60).expect("帧 2");
    assert_eq!(
        chain.frame_walk_journal(),
        &[
            FrameWalkEvent::GetterChainRegistered,
            FrameWalkEvent::Slot11Dispatched {
                dt_p1: 0.0,
                fraction_p2: 0.0,
                rect_b_p3: [0.0; 4],
            },
            FrameWalkEvent::Slot12Dispatched,
            FrameWalkEvent::Slot13Dispatched,
            FrameWalkEvent::BlockDtDecremented {
                before: 0.0,
                after: 0.0
            },
        ],
        "次帧无 latch 事件、派发照常"
    );
    assert_eq!(
        chain
            .script_exec_mut()
            .unwrap()
            .core
            .fx_env()
            .texttags
            .get(tt)
            .unwrap()
            .age
            .to_bits(),
        (dt + dt).to_bits()
    );
}

/// 面十一：子链槽 9 递归＋块 dt 级联——根（0x2C）＋子 A（0x2C）＋子 B（0x23＝
/// 入口门关）：journal 序＝根自派发→根递减→ChildWalk(1,0)→子 A 自派发（类槽 11
/// 覆写未入档＝仅注册，臂不二跑）→子 A 递减→ChildWalk(1,1)→子 B 入口门关；
/// 块 dt 逐级级联（0.015→0.010→0.005）；子 B 子树零下钻、旗域零变化。
#[test]
fn walk_child_chain_recurses_with_cascading_block_dt() {
    let mut chain = mk_chain("walk11");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    install_empty_lane(&mut chain);
    let (tt, _lt, _ub) = seed_fx_observables(&mut chain);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    {
        let state = chain.frame_walk_state();
        state.root.children = vec![
            FrameWalkNode::default(),
            FrameWalkNode {
                flags_b0: WALK_FLAG_STATE_MASK | WALK_FLAG_LATCH,
                ..FrameWalkNode::default()
            },
        ];
        state.dt_consumed_6fbb9e18 = 0.005;
        state.block.fraction_p2 = 0.015;
    }

    let dt = idle_dt_15ms();
    let d1 = 0.015f32 - 0.005f32;
    let d2 = d1 - 0.005f32;
    chain.frame(&mut host, 30).expect("帧 1");
    assert_eq!(
        chain.frame_walk_journal(),
        &[
            FrameWalkEvent::GetterChainRegistered,
            FrameWalkEvent::Slot11Dispatched {
                dt_p1: 0.0,
                fraction_p2: 0.015,
                rect_b_p3: [0.0; 4],
            },
            FrameWalkEvent::Slot12Dispatched,
            FrameWalkEvent::Slot13Dispatched,
            FrameWalkEvent::BlockDtDecremented {
                before: 0.015,
                after: d1
            },
            FrameWalkEvent::ChildWalkDispatched { depth: 1, index: 0 },
            FrameWalkEvent::GetterChainRegistered,
            FrameWalkEvent::Slot11Dispatched {
                dt_p1: 0.0,
                fraction_p2: d1,
                rect_b_p3: [0.0; 4],
            },
            FrameWalkEvent::Slot12Dispatched,
            FrameWalkEvent::Slot13Dispatched,
            FrameWalkEvent::BlockDtDecremented {
                before: d1,
                after: d2
            },
            FrameWalkEvent::ChildWalkDispatched { depth: 1, index: 1 },
            FrameWalkEvent::EntryGateClosed,
        ],
        "子链递归＝[this+0x1c] 链序＋块分数级联（EV6 §A 闭环）"
    );
    // 臂恰一次（根）；子控件槽 11＝注册不调臂。
    assert_eq!(
        chain
            .script_exec_mut()
            .unwrap()
            .core
            .fx_env()
            .texttags
            .get(tt)
            .unwrap()
            .age
            .to_bits(),
        dt.to_bits(),
        "槽 11 臂只挂根（子控件类槽 11 覆写未入档＝仅注册）"
    );
    // 旗域零变化（三实例 &0x20 均已置或未达 latch）。
    let state = chain.frame_walk_state();
    assert_eq!(state.root.flags_b0, WALKER_ROOT_FLAGS_CONVENTION);
    assert_eq!(
        state.root.children[0].flags_b0,
        WALKER_ROOT_FLAGS_CONVENTION
    );
    assert_eq!(
        state.root.children[1].flags_b0,
        WALK_FLAG_STATE_MASK | WALK_FLAG_LATCH,
        "入口门关子树零下钻零写"
    );
}

// ===== 面十三~十七：帧数据块/交换块/剪裁推弹/帧宿主落账（FHDRV-W 2026-12-08 追补；
// 期望取自 e94a 伪码行 44-173 与 EV2 §2/§10、EV3 §5/§9 站窗，非实现输出反推） =====

/// 矩形 A（帧数据序 `[y0,x0,y1,x1]`）→视口内存序 `[x0/0.8,y0/0.6,x1/0.8,y1/0.6]`
/// （FUN_6f78a1d0 列主序；伪码行 81-87 换算公式独立书写）。
fn walk_viewport(rect_a: [f32; 4]) -> [f32; 4] {
    let (dx, dy) = (0.8f32, 0.6f32);
    [
        rect_a[1] / dx,
        rect_a[0] / dy,
        rect_a[3] / dx,
        rect_a[2] / dy,
    ]
}

/// 推栈六实参 `(vp0,vp2,vp1,vp3,1−v,1−u)`（伪码行 86-87）。
fn walk_push_args(viewport: [f32; 4], u: f32, v: f32) -> [f32; 6] {
    [
        viewport[0],
        viewport[2],
        viewport[1],
        viewport[3],
        1.0 - v,
        1.0 - u,
    ]
}

/// 弹栈六实参 `(vp0,vp2,vp1,vp3,0,1.0)`（伪码行 158）。
fn walk_pop_args(viewport: [f32; 4]) -> [f32; 6] {
    [viewport[0], viewport[2], viewport[1], viewport[3], 0.0, 1.0]
}

/// 面十三：翻转＋矩形 A/B 双交换的嵌套恢复。根（翻转位＋A/B 支）→子（翻转位＋
/// 自带 A 支）：事件序＝换入→推栈→派发→递减→子→B 回存→A 回存→弹栈→翻转
/// 回存；子实例换入前值=根换入后值（共享块逐级级联）；帧末块矩形 A/B、翻转值、
/// 基 A 全局、视口逐项复原。
#[test]
fn walk_nested_swaps_restore_block_flip_and_base_a() {
    let mut chain = mk_chain("walk13");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    install_empty_lane(&mut chain);
    let _ = seed_fx_observables(&mut chain);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    let root_rect = [10.0f32, 8.0, 30.0, 24.0];
    let root_bound = [4.0f32, 2.0, 6.0, 3.0];
    let root_inner = [5.0f32, 6.0, 7.0, 8.0];
    let child_bound = [2.0f32, 1.0, 3.0, 2.0];
    let orig_b = [1.0f32, 2.0, 3.0, 4.0];
    {
        let state = chain.frame_walk_state();
        state.root.flip_bit_c = true;
        state.root.boundary_rect = Some(root_bound);
        state.root.inner_rect = Some(root_inner);
        state.root.children = vec![FrameWalkNode {
            flip_bit_c: true,
            boundary_rect: Some(child_bound),
            ..FrameWalkNode::default()
        }];
        state.block.rect_a = root_rect;
        state.block.rect_b = orig_b;
        state.block.flip_2c = 7;
        state.block.fraction_p2 = 0.02;
        state.block.dt_p1 = 0.033;
        state.dt_consumed_6fbb9e18 = 0.005;
        state.base_a_globals = [9, 11];
    }

    chain.frame(&mut host, 30).expect("帧 1");
    let d1 = 0.02f32 - 0.005f32;
    let d2 = d1 - 0.005f32;
    let vp_root_bound = walk_viewport(root_bound);
    let vp_child_bound = walk_viewport(child_bound);
    let vp_orig = walk_viewport(root_rect);
    assert_eq!(
        chain.frame_walk_journal(),
        &[
            // 根前缀
            FrameWalkEvent::GetterChainRegistered,
            FrameWalkEvent::FlipStateEntered {
                node_flip: 1,
                saved_2c: 7
            },
            FrameWalkEvent::RectABoundarySwappedIn { rect: root_bound },
            FrameWalkEvent::ClipPushed {
                u: 0.0,
                v: 1.0,
                viewport: vp_root_bound,
                args: walk_push_args(vp_root_bound, 0.0, 1.0),
            },
            FrameWalkEvent::RectBInnerSwappedIn { rect: root_inner },
            FrameWalkEvent::Slot11Dispatched {
                dt_p1: 0.033,
                fraction_p2: 0.02,
                rect_b_p3: root_inner,
            },
            FrameWalkEvent::Slot12Dispatched,
            FrameWalkEvent::Slot13Dispatched,
            FrameWalkEvent::BlockDtDecremented {
                before: 0.02,
                after: d1
            },
            FrameWalkEvent::ChildWalkDispatched { depth: 1, index: 0 },
            // 子实例：共享块（B 仍为根换入值、翻转值 1）
            FrameWalkEvent::GetterChainRegistered,
            FrameWalkEvent::FlipStateEntered {
                node_flip: 1,
                saved_2c: 1
            },
            FrameWalkEvent::RectABoundarySwappedIn { rect: child_bound },
            FrameWalkEvent::ClipPushed {
                u: 0.0,
                v: 1.0,
                viewport: vp_child_bound,
                args: walk_push_args(vp_child_bound, 0.0, 1.0),
            },
            FrameWalkEvent::Slot11Dispatched {
                dt_p1: 0.033,
                fraction_p2: d1,
                rect_b_p3: root_inner,
            },
            FrameWalkEvent::Slot12Dispatched,
            FrameWalkEvent::Slot13Dispatched,
            FrameWalkEvent::BlockDtDecremented {
                before: d1,
                after: d2
            },
            // 子实例回存（换入前值＝根换入后值）
            FrameWalkEvent::RectABoundaryRestored { rect: root_bound },
            FrameWalkEvent::ClipPopped {
                viewport: vp_root_bound,
                args: walk_pop_args(vp_root_bound),
            },
            FrameWalkEvent::FlipStateRestored { value_2c: 1 },
            // 根回存
            FrameWalkEvent::RectBInnerRestored { rect: orig_b },
            FrameWalkEvent::RectABoundaryRestored { rect: root_rect },
            FrameWalkEvent::ClipPopped {
                viewport: vp_orig,
                args: walk_pop_args(vp_orig),
            },
            FrameWalkEvent::FlipStateRestored { value_2c: 7 },
        ],
        "换入/回存站序（伪码行 50-169）＋共享块级联"
    );
    let state = chain.frame_walk_state();
    assert_eq!(state.block.rect_a, root_rect, "矩形 A 复原");
    assert_eq!(state.block.rect_b, orig_b, "矩形 B 复原");
    assert_eq!(state.block.flip_2c, 7, "翻转值复原");
    assert_eq!(state.block.fraction_p2, d2, "分数逐级递减终值");
    assert_eq!(state.base_a_globals, [9, 11], "基 A 全局换回");
    assert_eq!(state.viewport_6fbb9e28, vp_orig, "视口按复原矩形重算");
}

/// 面十四：兄弟帧分数传播——同块递减就地级联逐子下发：根派发 0.02→子 0 0.015→
/// 子 1 0.010；帧末块分数=0.005（子 1 递减后）。
#[test]
fn walk_sibling_frames_share_decremented_fraction() {
    let mut chain = mk_chain("walk14");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    install_empty_lane(&mut chain);
    let _ = seed_fx_observables(&mut chain);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    {
        let state = chain.frame_walk_state();
        state.root.children = vec![FrameWalkNode::default(), FrameWalkNode::default()];
        state.block.fraction_p2 = 0.02;
        state.dt_consumed_6fbb9e18 = 0.005;
    }
    chain.frame(&mut host, 30).expect("帧 1");
    let fractions: Vec<f32> = chain
        .frame_walk_journal()
        .iter()
        .filter_map(|e| match e {
            FrameWalkEvent::Slot11Dispatched { fraction_p2, .. } => Some(*fraction_p2),
            _ => None,
        })
        .collect();
    let d1 = 0.02f32 - 0.005f32;
    let d2 = d1 - 0.005f32;
    assert_eq!(
        fractions,
        vec![0.02, d1, d2],
        "p2 同块递减逐节点下发（伪码行 112-114）"
    );
    assert_eq!(
        chain.frame_walk_state().block.fraction_p2,
        d2 - 0.005f32,
        "帧末块分数＝末子递减后"
    );
}

/// 面十五：剪裁带预置早退与数值站序——FPS 轨恰 0→等值早退保留预置
/// `(u=0.0,v=1.0)`；FPS 非零→`u=[+0x70]*fps`、`v=([+0x6c]+[+0x70])*fps`；
/// 视口列主序 `[x0/0.8,y0/0.6,x1/0.8,y1/0.6]`、推栈实参 `(vp0,vp2,vp1,vp3,
/// 1−v,1−u)`、弹栈 `(…,0,1.0)`（EV3 §5/§6 站窗）。
#[test]
fn walk_clip_preset_and_numeric_station_order() {
    let bound = [4.0f32, 2.0, 6.0, 3.0];
    let orig = [10.0f32, 8.0, 30.0, 24.0];
    let vp_bound = walk_viewport(bound);
    let vp_orig = walk_viewport(orig);

    // (a) FPS 轨 0.0＝等值早退：u/v 保留调用方预置（伪码行 62/65 先置 0.0/1.0）。
    let mut chain = mk_chain("walk15a");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    install_empty_lane(&mut chain);
    let _ = seed_fx_observables(&mut chain);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    {
        let state = chain.frame_walk_state();
        state.root.boundary_rect = Some(bound);
        state.block.rect_a = orig;
    }
    chain.frame(&mut host, 30).expect("帧 1");
    let journal = chain.frame_walk_journal();
    let pushed = journal
        .iter()
        .find_map(|e| match e {
            FrameWalkEvent::ClipPushed {
                u,
                v,
                viewport,
                args,
            } => Some((*u, *v, *viewport, *args)),
            _ => None,
        })
        .expect("ClipPushed");
    assert_eq!(
        pushed,
        (0.0, 1.0, vp_bound, walk_push_args(vp_bound, 0.0, 1.0)),
        "等值早退＝预置 (0.0,1.0)＋列主序视口与实参置换"
    );
    assert_eq!(
        journal
            .iter()
            .find_map(|e| match e {
                FrameWalkEvent::ClipPopped { viewport, args } => Some((*viewport, *args)),
                _ => None,
            })
            .expect("ClipPopped"),
        (vp_orig, walk_pop_args(vp_orig)),
        "弹栈＝复原矩形视口＋(0,1.0)"
    );

    // (b) FPS 非零：u=offset*fps、v=(base+offset)*fps（伪码站 0x6f0986a8..c9）。
    let mut chain = mk_chain("walk15b");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    install_empty_lane(&mut chain);
    let _ = seed_fx_observables(&mut chain);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    {
        let state = chain.frame_walk_state();
        state.root.boundary_rect = Some(bound);
        state.block.rect_a = orig;
        state.clip_time.clip_base_6c = 0.1;
        state.clip_time.clip_offset_70 = 0.2;
        state.clip_time.fps_track_1c = 25.0;
    }
    chain.frame(&mut host, 30).expect("帧 1");
    let (u, v) = chain
        .frame_walk_journal()
        .iter()
        .find_map(|e| match e {
            FrameWalkEvent::ClipPushed { u, v, .. } => Some((*u, *v)),
            _ => None,
        })
        .expect("ClipPushed");
    assert_eq!(u, 0.2f32 * 25.0, "u=[+0x70]*fps");
    assert_eq!(v, (0.1f32 + 0.2f32) * 25.0, "v=([+0x6c]+[+0x70])*fps");
}

/// 面十六：退化矩形弹栈抑制——推栈照常，复原矩形不满足非退化门
/// `y0<=y1 ∧ y1≠y0 ∧ x0<=x1 ∧ x1≠x0`（伪码行 156-157）＝不弹。
#[test]
fn walk_degenerate_rect_suppresses_clip_pop() {
    let mut chain = mk_chain("walk16");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    install_empty_lane(&mut chain);
    let _ = seed_fx_observables(&mut chain);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    {
        let state = chain.frame_walk_state();
        state.root.boundary_rect = Some([1.0f32, 1.0, 2.0, 2.0]);
        // 复原矩形零宽零高＝退化门不满足。
        state.block.rect_a = [0.0; 4];
    }
    chain.frame(&mut host, 30).expect("帧 1");
    let journal = chain.frame_walk_journal();
    assert!(
        journal
            .iter()
            .any(|e| matches!(e, FrameWalkEvent::ClipPushed { .. })),
        "推栈照常（A 支换入非退化）"
    );
    assert!(
        !journal
            .iter()
            .any(|e| matches!(e, FrameWalkEvent::ClipPopped { .. })),
        "退化矩形＝不弹"
    );
    assert!(
        journal.iter().any(|e| matches!(
            e,
            FrameWalkEvent::ClipPopSuppressedDegenerate { rect } if *rect == [0.0; 4]
        )),
        "抑制事件带复原矩形"
    );
}

/// 面十七：帧宿主 FUN_6f0a2300 尾段落账——根槽 11 派发时 p2→`[+0x13c]`、
/// p3（B 支换入后四值）→`[+0x12c]`、遍历实参 p1＝dt23c（帧头取出清零链式
/// 承载，FHDRV-EV5 §A/C-EV5-1——**非槽 11 p1**）；子实例派发不覆写
/// （臂只挂根，类槽 11 覆写未入档）。
#[test]
fn walk_frame_host_lands_p2_p3_and_traversal_p1() {
    let mut chain = mk_chain("walk17");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    install_empty_lane(&mut chain);
    let _ = seed_fx_observables(&mut chain);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    let inner = [5.0f32, 6.0, 7.0, 8.0];
    {
        let state = chain.frame_walk_state();
        state.root.inner_rect = Some(inner);
        state.root.children = vec![FrameWalkNode::default()];
        state.block.dt_p1 = 0.033;
        state.block.fraction_p2 = 0.02;
        state.block.rect_b = [1.0f32, 2.0, 3.0, 4.0];
        state.dt_consumed_6fbb9e18 = 0.005;
    }
    chain.frame(&mut host, 30).expect("帧 1");
    let state = chain.frame_walk_state();
    assert_eq!(
        state.frame_host.fraction_13c.to_bits(),
        0.02f32.to_bits(),
        "p2→[+0x13c]"
    );
    assert_eq!(
        state.frame_host.inner_rect_12c, inner,
        "p3（B 支换入后）→[+0x12c]"
    );
    assert_eq!(
        state.frame_host.traversal_p1.to_bits(),
        (30.0f32 * PAYLOAD_SCALE).to_bits(),
        "子件遍历实参 p1＝dt23c（帧头取出清零链式承载，C-EV5-1）"
    );
    assert_ne!(
        state.frame_host.traversal_p1.to_bits(),
        0.033f32.to_bits(),
        "遍历实参非槽 11 p1（block.dt_p1 显式值只作派发实参快照）"
    );
    assert_eq!(
        state.block.rect_b,
        [1.0f32, 2.0, 3.0, 4.0],
        "帧末矩形 B 复原（落账用换入值，不污染块）"
    );
}

/// 面十八：写方链链式承载逐帧取走（FHDRV-EV5 §A/C-EV5-1）——每帧 AsyncIdleTick
/// 载荷（墙钟 delta）在帧宿主帧头取出清零（0x6f3684af/0x6f3684ce），取走值落
/// `frame_host.traversal_p1`＝施加体 p1；逐帧不重不漏（帧 1 取走 0.03 后归零，
/// 帧 2 只取本帧 0.06 而非累计 0.09）；槽 11 p1（block.dt_p1 显式值）与本链分立。
#[test]
fn chain_borne_dt23c_taken_per_frame_no_double_count() {
    let mut chain = mk_chain("chain18");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    // 槽 11 p1 显式值＝区分面（遍历实参与其分立，FHDRV-EV5 §A）。
    chain.frame_walk_state().block.dt_p1 = 0.111;

    chain.frame(&mut host, 30).expect("帧 1");
    assert_eq!(
        chain.frame_walk_state().frame_host.traversal_p1.to_bits(),
        (30.0f32 * PAYLOAD_SCALE).to_bits(),
        "帧 1 取走＝本帧 AsyncIdleTick 载荷（0.03）"
    );
    assert_eq!(
        chain.hud_face().idle.async_secs_23c.to_bits(),
        0.0f32.to_bits(),
        "帧头取出清零"
    );

    chain.frame(&mut host, 90).expect("帧 2");
    assert_eq!(
        chain.frame_walk_state().frame_host.traversal_p1.to_bits(),
        (60.0f32 * PAYLOAD_SCALE).to_bits(),
        "帧 2 只取本帧 delta（0.06）——帧 1 已取走＝不重不漏"
    );
    assert_eq!(
        chain.hud_face().idle.async_secs_23c.to_bits(),
        0.0f32.to_bits()
    );
}

/// 面十九：门关帧累加器保留＋恢复派发追溯取走（FHDRV-EV5 §A「帧头取出清零随
/// 帧宿主体走」）——入口门关帧 `[+0x23c]` 逐帧留存（与 [+0x238] 帧尾清零随臂
/// 走同族口径）；恢复缺省约定旗域后派发帧一次取走全量（门关帧留存＋本帧载荷）。
#[test]
fn walk_gate_closed_frames_retain_async_and_resume_take() {
    let mut chain = mk_chain("chain19");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    chain.frame_walk_state().root.flags_b0 = WALK_FLAG_STATE_MASK | WALK_FLAG_LATCH;

    chain.frame(&mut host, 30).expect("门关帧 1");
    chain.frame(&mut host, 60).expect("门关帧 2");
    assert_eq!(
        chain.hud_face().idle.async_secs_23c.to_bits(),
        (60.0f32 * PAYLOAD_SCALE).to_bits(),
        "门关帧累加器保留（0.03+0.03＝帧宿主体不达不清零）"
    );

    // 恢复缺省约定旗域→派发帧取走全量（0.06 留存＋本帧 0.03＝0.09）。
    chain.frame_walk_state().root.flags_b0 = WALKER_ROOT_FLAGS_CONVENTION;
    chain.frame(&mut host, 90).expect("派发帧 3");
    assert_eq!(
        chain.hud_face().idle.async_secs_23c.to_bits(),
        0.0f32.to_bits(),
        "派发帧帧头取出清零"
    );
    assert_eq!(
        chain.frame_walk_state().frame_host.traversal_p1.to_bits(),
        (90.0f32 * PAYLOAD_SCALE).to_bits(),
        "追溯取走＝门关帧留存＋本帧载荷（0.09）"
    );
}

/// 面二十：deposit 侧 3 秒溢出臂（FHDRV-EV5 §A/C-EV5-1——FUN_6f3617d0 形：
/// `[wf+0x384]>3.0f`→溢出臂＋复位）链路验收——`on_async_idle` 既有模型面
/// （tick_consumers 单一源）经帧链驱动：8 帧×400ms 累计 3.2>3.0→回调+复位；
/// 再 8 帧第二次回调；[+0x23c] 主链与 [+0x384] 周期域分立（帧头只取前者）。
///
/// 前置（2026-12-09 FHHOST-W 随证据闭合补）：wf 装配初态旗 `[+0x388]=1`
/// （FHDRV-EV6 §B）使**首派发帧** ⑱ 复位三连清 deposit 累加器——本面隔离 deposit
/// 侧独立溢出，故显式清旗（＝装配旗帧之后的稳态投影；装配旗首帧行为见
/// `world_entry_frame_host_gate_e0313.rs`）。清旗后两侧同帧过阈（deposit 先溢出复位、帧
/// 宿主 ⑥→⑱ 后复位），断言与原面一致。
#[test]
fn async_deposit_three_sec_overflow_arm_fires() {
    let mut chain = mk_chain("chain20");
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    chain.frame_host_gate().wf_388_flag = 0;

    // 首帧 delta=0（first_frame 门）；此后每帧 +400ms→载荷 0.4s。
    for i in 1..=8u32 {
        chain.frame(&mut host, (i * 400) as i32).expect("累计帧");
    }
    assert_eq!(
        chain.hud_face().idle.three_sec_callbacks,
        1,
        "8×0.4=3.2>3.0→溢出臂回调一次"
    );
    assert_eq!(
        chain.hud_face().idle.period_accum_384.to_bits(),
        0.0f32.to_bits(),
        "溢出臂复位（[wf+0x384]=0）"
    );
    for i in 9..=16u32 {
        chain.frame(&mut host, (i * 400) as i32).expect("累计帧");
    }
    assert_eq!(chain.hud_face().idle.three_sec_callbacks, 2, "第二次溢出");
    assert_eq!(
        chain.hud_face().idle.period_accum_384.to_bits(),
        0.0f32.to_bits()
    );
    assert_eq!(
        chain.hud_face().idle.async_secs_23c.to_bits(),
        0.0f32.to_bits(),
        "[+0x23c] 主链与 [+0x384] 周期域分立（帧头逐帧取走前者）"
    );
}

/// 面二十一：FHDRV-EV5 摘要机械锚（§1 写方链/§3c 缩放核/§4 槽体/§5 施加体）＋
/// C-EV5-3 对拍——`scale_os_to_ui` 常数位型（game_input 既有建模零触碰，纯读
/// 公开面）对 e0313k §3a/§3c .rdata 钉；零指针双门＝ABI 面（Rust 元组签名无
/// null-out 概念，调用方恒传非空出参＝行为等价）。
#[test]
fn fhdrv_ev5_evidence_anchors_and_scale_os_to_ui() {
    let summary = read_ev("evidence/summaries/e0313k-fhdrv-ev4-static.txt");
    assert_eq!(
        hex(&common::sha256(&summary)),
        EV5_SUMMARY_SHA,
        "EV5 摘要 sha"
    );
    let s = String::from_utf8(summary).expect("摘要 utf-8");
    for (frag, why) in [
        (
            "[pin] 0x6f3684af = f30f108e3c020000",
            "§1a 帧头取出站（movss xmm1,[esi+0x23c]）",
        ),
        (
            "[pin] 0x6f3684ce = c7863c02000000000000",
            "§1a 帧头清零站（mov dword [esi+0x23c],0）",
        ),
        (
            "0x6f3617f5  f30f11863c020000",
            "§1c [wf+0x23c] 存入站（FUN_6f3617d0 累加存入体）",
        ),
        (
            "[pin] 0x6f3617ee = 0f2f0d7cfe956f",
            "§1c 溢出门 comiss 3.0f（[0x6f95fe7c]）",
        ),
        (
            "0x6f361840  f30f118138020000",
            "§1d 姊妹 [+0x238] 存入站（FUN_6f361830）",
        ),
        (
            "0x6f3551d3  b994000940",
            "§1d 注册三连装 AsyncIdleTick 0x40090094→FUN_6f34d3d0",
        ),
        (
            "体界 [0x6f78a2d0, 0x6f78a301) 体长=49 B",
            "§3c OS→UI 缩放核全体",
        ),
        (
            "0x6f78a2dc  f30f59059cb4976f",
            "§3c x 乘站 mulss [0x6f97b49c]（0.8f）",
        ),
        (
            "0x6f78a2f1  f30f590598b4976f",
            "§3c y 乘站 mulss [0x6f97b498]（0.6f）",
        ),
        ("E8 callers 恰 14：", "§3c 乘向 caller 计数"),
        (
            "体界 [0x6f0a2300, 0x6f0a23b9) 体长=185 B",
            "§5 施加体全体（零析构触点）",
        ),
        ("E8 callers 恰 16：", "§5 共享施加体 caller 计数"),
        (
            "体界 [0x6f0a20f0, 0x6f0a2266) 体长=374 B",
            "§4 slot46 全体（合成形三支）",
        ),
        (
            "体界 [0x6f0a1f80, 0x6f0a2040) 体长=192 B",
            "§4 slot47 全体（尺寸形转换）",
        ),
        (
            "[pin] slot48 0x6f09b940 = 33c0c20400",
            "§4a slot48 空桩复钉",
        ),
    ] {
        assert!(s.contains(frag), "{why}: {frag}");
    }
    // C-EV5-3 对拍（game_input 既有建模；本套件只读公开面）。
    use war3::game_input::mouse_event::{anchors, scale_os_to_ui};
    assert_eq!(
        anchors::SCALE_X_BITS,
        0x3f4c_cccd,
        "§3a 0.8f 字面量（[0x6f97b49c]）"
    );
    assert_eq!(
        anchors::SCALE_Y_BITS,
        0x3f19_999a,
        "§3a 0.6f 字面量（[0x6f97b498]）"
    );
    let (ux, uy) = scale_os_to_ui(1.0, 1.0);
    assert_eq!(ux.to_bits(), anchors::SCALE_X_BITS, "1.0×0.8f 位精确");
    assert_eq!(uy.to_bits(), anchors::SCALE_Y_BITS, "1.0×0.6f 位精确");
}

/// 面十二：证据机械锚（EV6 摘要 §1/§7＋e94a raw items 伪码——预期值全机械解析
/// 自在库证据，不手抄）。
#[test]
fn walk_container_evidence_anchors_parse_from_library() {
    // EV6 摘要身份钉＋§1 槽 11 派发站行。
    let summary = read_ev("evidence/summaries/e0313f-fxenv-ev6-static.txt");
    assert_eq!(
        hex(&common::sha256(&summary)),
        EV6_SUMMARY_SHA,
        "EV6 摘要 sha"
    );
    let s = String::from_utf8(summary).expect("摘要 utf-8");
    assert!(
        s.contains("0x6f099446  call [edx+0x2c]  bytes=ff522c"),
        "§1 槽 11 派发站行（mov ecx,edi 后 ff 52 2c）"
    );
    // §7 家族计数行——数字机械解析后与产品常量对拍。
    let parse_ref_count = |marker: &str| -> u64 {
        let line = s
            .lines()
            .find(|l| l.contains(marker))
            .unwrap_or_else(|| panic!("§7 行缺：{marker}"));
        let idx = line.find("恰 ").expect("恰 ") + "恰 ".len();
        let digits: String = line[idx..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        digits.parse().expect("计数数字")
    };
    assert_eq!(
        parse_ref_count("FUN_6f099210（槽 9 基类逐帧走查）"),
        WALKER_VT_SHARED_INSTALL_COUNT as u64,
        "§7 走查体共享 vt 数"
    );
    assert_eq!(
        parse_ref_count("FUN_6f368480（槽 11＝帧宿主）"),
        1,
        "槽 11 独占"
    );
    assert_eq!(
        parse_ref_count("FUN_6f3681c0（槽 12）"),
        1,
        "槽 12 独占（CGameUI 独占覆写）"
    );
    assert_eq!(
        parse_ref_count("FUN_6f0a2270（槽 13）"),
        156,
        "槽 13 基类共享"
    );
    assert!(
        s.contains("[OK] CGameUI vt 槽 9＝0x6f98dcf4 在 FUN_6f099210 引用集内"),
        "§7 CGameUI 槽 9 在 157 集内行"
    );

    // e94a raw：items[7]（FUN_6f099210）伪码体切片内锚行逐字在档（契约 F1–F4）。
    let raw = read_ev("evidence/raw/out-20261111025442-e94a-event-up1m.json");
    assert_eq!(hex(&common::sha256(&raw)), E94A_RAW_SHA, "e94a raw sha");
    let raw_s = String::from_utf8(raw).expect("raw utf-8");
    let marker = "\"address\": \"0x6f099210\"";
    let item = raw_s.find(marker).expect("items 走查容器 address 标记") + marker.len();
    // procedure 内层也有 "address" 字段——切片从 pseudocode 标记起、到下一 item
    // 的 address 止（转义安全：锚行均为单行无引号/反斜杠片段，直查原文即可）。
    let pmarker = "\"pseudocode\": \"";
    let start = raw_s[item..]
        .find(pmarker)
        .map(|off| item + off + pmarker.len())
        .expect("items 走查容器 pseudocode 标记");
    let end = raw_s[start..]
        .find("\"address\"")
        .map_or(raw_s.len(), |off| start + off);
    let body = &raw_s[start..end];
    for (frag, why) in [
        (
            "if (((in_ECX[0x2c] & 3U) == 0) || ((in_ECX[0x2c] & 0x20U) == 0))",
            "F1 入口门（体运行条件；跳过=反德摩根）",
        ),
        (
            "if (((in_ECX[0x2c] & 4U) != 0) && ((in_ECX[0x2c] & 8U) != 0))",
            "F1 主门 &4∧&8",
        ),
        (
            "if ((*(byte *)(in_ECX + 0x2c) & 3) == 0)",
            "F1 派发复门（&3 复读）",
        ),
        (
            "(**(code **)(*in_ECX + 0x2c))(*param_1,param_1[1],param_1 + 6);",
            "F2 槽 11 三实参自派发",
        ),
        ("(**(code **)(*in_ECX + 0x30))();", "F2 槽 12 自派发"),
        ("(**(code **)(*in_ECX + 0x34))();", "F2 槽 13 自派发"),
        (
            "for (iVar5 = in_ECX[7]; 0 < iVar5; iVar5 = *(int *)(iVar5 + 8))",
            "F3 子链 [this+0x1c] 环（节点 +8 next）",
        ),
        (
            "(**(code **)(**(int **)(iVar5 + 0xc) + 0x24))(param_1);",
            "F3 子链槽 9 递归（节点 +0xc 子对象）",
        ),
        (
            "param_1[1] = (float)param_1[1] - DAT_6fbb9e18;",
            "F4 块 dt 递减（自派发后、子链前）",
        ),
        (
            "in_ECX[0x2c] = in_ECX[0x2c] | 0x20;",
            "F4 首走 latch |=0x20",
        ),
        (
            "(**(code **)(*in_ECX + 0x78))();",
            "F4 槽 30 注册（vt+0x78）",
        ),
        (
            "(**(code **)(*in_ECX + 0xb8))(&local_58,param_1);",
            "F5 取值链槽 46",
        ),
        (
            "(**(code **)(*in_ECX + 0xbc))(&local_48,&local_58,param_1);",
            "F5 取值链槽 47",
        ),
        (
            "(**(code **)(*in_ECX + 0xc0))(&local_20);",
            "F5 取值链槽 48（位通则）",
        ),
        (
            "local_24 = (**(code **)(*in_ECX + 0xb8))(&local_58,param_1);",
            "F7 槽 46 返回 flag 与出参矩形（主门前）",
        ),
        (
            "local_38 = (uint)in_ECX[3] >> 3 & 1;",
            "F7 翻转位 [this+0xc] bit3",
        ),
        (
            "local_2c = param_1[0xb];",
            "F7 翻转支保存原值",
        ),
        (
            "param_1[0xb] = local_38;",
            "F7 翻转支换入",
        ),
        (
            "local_20 = DAT_6fbb9dfc;",
            "F7 基 A 全局换出对合",
        ),
        (
            "FUN_6f098690(&local_28,&local_30);",
            "F8 剪裁带时基（u=local_28,v=local_30）",
        ),
        (
            "local_18 = param_1[3];",
            "F8 staging 列 [a3,a2,a5,a4]（行 81-84）",
        ),
        ("FUN_6f78a1d0();", "F8 视口换算（0.8/0.6 列主序）"),
        (
            "FUN_6f0e3980(DAT_6fbb9e28,DAT_6fbb9e30,DAT_6fbb9e2c,DAT_6fbb9e34,1.0 - local_30,",
            "F8 推栈六实参 (vp0,vp2,vp1,vp3,1−v,1−u)",
        ),
        (
            "FUN_6f0e3980(DAT_6fbb9e28,DAT_6fbb9e30,DAT_6fbb9e2c,DAT_6fbb9e34,0,0x3f800000);",
            "F8 弹栈（…,0,1.0）",
        ),
        (
            "if (((float)param_1[2] <= (float)param_1[4] && (float)param_1[4] != (float)param_1[2]) &&",
            "F8 弹栈非退化门（y0<=y1 ∧ y1≠y0）",
        ),
    ] {
        assert!(body.contains(frag), "e94a 伪码锚缺失（{why}）：{frag}");
    }

    // EV3 摘要（剪裁/视口体站窗＋FUN_6f098c20 逐节点计数勘误）身份钉与锚。
    let ev3 = read_ev("evidence/summaries/e0313h-fhdrv-ev3-static.txt");
    assert_eq!(hex(&common::sha256(&ev3)), EV3_SUMMARY_SHA, "EV3 摘要 sha");
    let s3 = String::from_utf8(ev3).expect("EV3 摘要 utf-8");
    for (frag, why) in [
        (
            "ucomiss xmm1, dword ptr [0x6f950d84]",
            "§5 FPS 轨对门零比较",
        ),
        ("jnp 0x6f0986cd", "§5 等值早退保留预置"),
        (
            "divss xmm0, dword ptr [0x6f97b49c]",
            "§5 x/0.8（0x3F4CCCCD）",
        ),
        (
            "divss xmm0, dword ptr [0x6f97b498]",
            "§5 y/0.6（0x3F19999A）",
        ),
        ("0x6f098c2b  ff07", "§8 FUN_6f098c20 逐节点 inc（非帧时差）"),
        ("call 0x6f098c20", "§8 全树递归（勘误：计数体）"),
    ] {
        assert!(s3.contains(frag), "EV3 摘要锚缺失（{why}）：{frag}");
    }

    // EV2 摘要（交换块/推弹站窗）身份钉与站锚。
    let ev2 = read_ev("evidence/summaries/e0313g-fhdrv-ev2-static.txt");
    assert_eq!(hex(&common::sha256(&ev2)), EV2_SUMMARY_SHA, "EV2 摘要 sha");
    let s2 = String::from_utf8(ev2).expect("EV2 摘要 utf-8");
    for (frag, why) in [
        ("0x6f0993d7", "§2 推栈 FUN_6f0e3980 站"),
        ("0x6f0995a6", "§2 弹栈 FUN_6f0e3980 站"),
        ("0x6f0992d5(mov)", "§2 基 A 全局换出站"),
        ("0x6f0995ca(mov)", "§2 基 A 全局换回站"),
        ("0x6f099460", "§2 分数递减站（subss [0x6fbb9e18]）"),
    ] {
        assert!(s2.contains(frag), "EV2 摘要锚缺失（{why}）：{frag}");
    }
}

// ─────────────────────────
// 面十八~廿二（E-0313 增补（INPUT-FHDRV-EV2）C-EV2-1..C-EV2-5 帧宿主面消费；
// 2026-12-09 INPUT-FHDRV-W 窗）：e0313j 摘要机械锚钉＋批同步/hover/帧树分发/
// 帧尾接管者四契约行为与接线。验收向量=e0313j 摘要 95/95（纯核与常量单一源=
// game_input，本套件只对拍帧宿主承载与站序）。
// ─────────────────────────

/// EV2j（INPUT-FHDRV-EV2）静态摘要身份钉（纯 LF；2026-12-08 双跑同哈希，
/// 开工盘面实测全 LF 同值）。
const EV2J_SUMMARY_SHA: &str = "c992dfde4b417db87e1254ad4800ec96f59f1c5b870716c16e8ddd8dbc070804";

/// 面十八：e0313j 摘要机械锚（§1 slot104 站分拣/4CC getter/体界/圈槽域；
/// §2 FUN_6f210b30 与四事件类；§3 slot46/48 普查与 0.5f 勘正；§4 镜像域
/// 13 字段；§5 尾段值域——预期值全机械解析自在库证据，不手抄）。
#[test]
fn ev2j_evidence_anchors_parse_from_library() {
    let raw = read_ev("evidence/summaries/e0313j-fhdrv-ev2-static.txt");
    assert_eq!(
        hex(&common::sha256(&raw)),
        EV2J_SUMMARY_SHA,
        "EV2j 摘要 sha（LF）"
    );
    let s = String::from_utf8(raw).expect("EV2j 摘要 utf-8");

    // §1 slot104 全 .text 恰 10 站分拣行（计数机械解析）。
    let line = s
        .lines()
        .find(|l| l.contains("（slot104）恰 10 站"))
        .expect("§1 slot104 分拣头行");
    assert!(
        line.contains("全 .text call/jmp [reg+0x1a0]"),
        "分拣谓词行：{line}"
    );
    // slot96 恰 41 站行。
    let line96 = s
        .lines()
        .find(|l| l.contains("（slot96）恰 41 站"))
        .expect("§1 slot96 分拣头行");
    assert!(
        line96.contains("39 站为 10 栈参"),
        "SetPosition 主面：{line96}"
    );
    // 主链站行（slot11 臂内唯一 E8 → FUN_6f368e90 → 三队列迭代 → slot104）。
    for (frag, why) in [
        (
            "CWorldFrameWar3::slot11 FUN_6f368480 (vt 0x6f98dcd0[11]@0x6f98dcfc)",
            "slot11 身份行",
        ),
        ("0x6f36884c", "slot11 臂内唯一 E8 站"),
        (
            "0x6f3691db 0x6f36f2c0 -> @0x6f36f2c3 FUN_6f370920 -> @0x6f370a65",
            "Unit 队迭代站链",
        ),
        (
            "0x6f3691fe 0x6f362900 -> @0x6f362903 FUN_6f36f950 -> @0x6f36fc69",
            "Destr 队迭代站链",
        ),
        (
            "0x6f36924e 0x6f366d60 -> @0x6f366d63 FUN_6f370160 -> @0x6f37026b",
            "Item 队迭代站链",
        ),
        ("0x6f358580 -> 0x6f361590", "Unit 事件/位置旁路链"),
        ("0x6f3584e0 -> 0x6f3613d0", "Destr 旁路链"),
        ("0x6f358520 -> 0x6f361510", "Item 旁路链"),
    ] {
        assert!(s.contains(frag), "§1 主链锚缺失（{why}）：{frag}");
    }
    // 五路 4CC getter 五行——产品三已证类型锚与摘要对拍（残沿两 getter
    // PIE+/hgw+ 只核行在，不配对队列）。
    for (getter, fourcc, label) in [
        (0x6f6a4440u32, 0x2b773364u32, "CDestructable"),
        (0x6f667470, 0x2b773375, "CUnit"),
        (0x6f63a8d0, 0x6974656d, "CItem"),
        (0x6f6bb1a0, 0x2b454950, "PIE+"),
        (0x6f6bd090, 0x2b776768, "CGhostImage"),
    ] {
        let needle = format!("4CC getter 0x{getter:x} -> 0x{fourcc:x}");
        assert!(s.contains(&needle), "§1 getter 行缺失（{label}）：{needle}");
    }
    assert_eq!(SceneSyncKind::Unit.getter(), 0x6f667470);
    assert_eq!(SceneSyncKind::Unit.fourcc(), 0x2b773375);
    assert_eq!(SceneSyncKind::Destructable.getter(), 0x6f6a4440);
    assert_eq!(SceneSyncKind::Destructable.fourcc(), 0x2b773364);
    assert_eq!(SceneSyncKind::Item.getter(), 0x6f63a8d0);
    assert_eq!(SceneSyncKind::Item.fourcc(), 0x6974656d);
    // 体界四行（字节数机械在档）与圈槽域行。
    for (frag, why) in [
        (
            "FUN_6f637630 = [0x6f637630, 0x6f63766a) 58 B",
            "CSelectable::slot96 体界",
        ),
        (
            "FUN_6f637730 = [0x6f637730, 0x6f6377fd) 205 B",
            "共享 slot104 体界",
        ),
        (
            "FUN_6f67a920 = [0x6f67a920, 0x6f67ab54) 564 B",
            "CUnit::slot96 体界",
        ),
        (
            "FUN_6f680050 = [0x6f680050, 0x6f680219) 457 B",
            "CUnit::slot104 体界",
        ),
        ("+0x44/+0x278/+0x48 三圈槽", "CUnit::slot104 圈槽域"),
        ("+0x44/+0x48 双圈槽", "共享 slot104 圈槽域"),
    ] {
        assert!(s.contains(frag), "§1 体界/圈槽锚缺失（{why}）：{frag}");
    }
    assert_eq!(SceneSyncKind::Unit.slot104_body(), 0x6f68_0050);
    assert_eq!(SceneSyncKind::Item.slot104_body(), 0x6f63_7730);
    assert_eq!(SceneSyncKind::Destructable.slot104_body(), 0x6f63_7730);

    // §2 FUN_6f210b30 体级与四事件类 RTTI。
    for (frag, why) in [
        ("FUN_6f210b30（127 B）体级定谳", "OnTrack 勘正行"),
        ("0x6f222712 (CTrackable::slot3", "接收侧唯一二站"),
        ("0x80208", "EVENT_GAME_TRACKABLE_TRACK"),
        (".?AVCGhostSpriteClickEvent@@", "0x1a0065 类"),
        (".?AVCSpriteTrackEvent@@", "0x1a0066 类"),
        (".?AVCGhostSpriteTrackEvent@@", "0x1a0067 类"),
        (".?AVCTrackableTrackEvent@@", "0x1a006a 类"),
        (
            "CSelectMode@@ (vt=0x6f98e0ec, 11 槽) slot9 (+0x24)",
            "读取方定谳",
        ),
    ] {
        assert!(s.contains(frag), "§2 锚缺失（{why}）：{frag}");
    }

    // §3 slot46/48 普查与 0.5f 勘正行。
    for (frag, why) in [
        ("slot46 (+0xb8) 恰 4 种实现", "slot46 普查行"),
        ("slot48 (+0xc0) 恰 2 种实现", "slot48 普查行"),
        ("＝ IEEE f32 0.5f", "CMouseEvent 初值勘正（推翻 R188 1.0f）"),
        (
            "[0x6f0a3d00, 0x6f0a3d20) 无 int3",
            "CScrollFrame::slot48 体界",
        ),
    ] {
        assert!(s.contains(frag), "§3 锚缺失（{why}）：{frag}");
    }

    // §4 镜像域 13 字段与全 .text 恰 8 处引用。
    for (frag, why) in [
        ("恰 8 处引用", "镜像域引用总数行"),
        ("+0x24 (0x6fb6632c) init=0x3f000000  ui_x", "ui_x 字段行"),
        ("+0x28 (0x6fb66330) init=0x3f000000  ui_y", "ui_y 字段行"),
        (
            "+0x08 (0x6fb66310) init=0xffffffff  event_id",
            "event_id 初值行",
        ),
        ("唯一写方＝FUN_6f09bc10", "ca 臂唯一写方行"),
        ("唯一读传址＝FUN_6f09be30 @0x6f09bf36", "尾窗唯一读传址行"),
    ] {
        assert!(s.contains(frag), "§4 锚缺失（{why}）：{frag}");
    }

    // §5 尾段值域与四路径。
    for (frag, why) in [
        ("值域严格 {0, 1, 2}，无 3", "尾段字节钉定谳行"),
        ("0x6f366805 ecx==0 时 `lea eax,[ecx+1]` 返 1", "路径③行"),
        ("0x6f366812 ecx!=0 时 `cmovne eax,2` 返 2", "路径④行"),
        ("result == 1 (@0x6f36f07d) ＝ SpriteHit", "三分支业务名行"),
        ("result == 2 (@0x6f36f06a) ＝ TerrainHit", "三分支业务名行"),
        ("else / 0    (@0x6f36ef20) ＝ NoHit", "三分支业务名行"),
    ] {
        assert!(s.contains(frag), "§5 锚缺失（{why}）：{frag}");
    }
}

/// 帧宿主域三契约公共装配（Booty Bay 会话＋开跑门＋空车道＋信用供给）。
fn mk_live_chain(tag: &str) -> (WorldEntryChain, FullHost) {
    let mut chain = mk_chain(tag);
    let mut host = FullHost {
        consumer_gates: true,
    };
    chain.begin_world(&mut host, true, 0xaa, 0xbb).unwrap();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    install_empty_lane(&mut chain);
    chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    (chain, host)
}

/// 面十九：C-EV2-1 批量同步——收集（getter 锚日志）→帧驱动→队列迭代序
/// （Unit→Destr→Item，e0313j §1 站链逐项入日志）→清零→残沿三路只计数；
/// 旁路即时派发不排队。
#[test]
fn scene_batch_sync_order_clear_and_bypass() {
    let (mut chain, mut host) = mk_live_chain("ssync");

    // 显式收集（引擎侧填充面）：Unit×2/Destr×1/Item×1＋残沿×1＋旁路×1。
    {
        let ss = chain.scene_sync_state();
        ss.queue_push(SceneSyncKind::Unit, 11);
        ss.queue_push(SceneSyncKind::Unit, 12);
        ss.queue_push(SceneSyncKind::Destructable, 21);
        ss.queue_push(SceneSyncKind::Item, 31);
        ss.queue_residual(0, 41);
        ss.bypass_sync(SceneSyncKind::Unit, 99);
    }
    // 收集期日志（入队 getter 锚逐条）。
    let col = chain.scene_sync_state().take_collection_log();
    assert_eq!(col.len(), 6, "收集期＝4 入队+1 残沿+1 旁路");
    assert!(
        matches!(
            &col[0],
            SceneSyncEvent::Collected {
                getter: 0x6f667470,
                fourcc: 0x2b773375,
                queue_data_off: 0x5a4,
                handle: 11,
            }
        ),
        "Unit 收集行 getter/4CC/队列域：{:?}",
        col[0]
    );
    assert!(matches!(
        &col[4],
        SceneSyncEvent::ResidualCollected {
            queue_data_off: 0x5d4,
            handle: 41,
        }
    ));
    assert!(matches!(
        &col[5],
        SceneSyncEvent::BypassDispatch {
            kind: SceneSyncKind::Unit,
            handle: 99,
            bypass_chain: [0x6f358580, 0x6f361590],
            bypass_call_site: 0x6f361649,
            ..
        }
    ));

    // 帧驱动：臂内 run_batch（站 @0x6f36884c；与 fx 推进同臂——fx 环境推进
    // 亦发生＝臂序结构面）。
    chain.frame(&mut host, 30).expect("帧 1");
    let j = chain.scene_sync_journal();
    assert!(
        matches!(j[0], SceneSyncEvent::BatchStarted),
        "批同步首行：{:?}",
        j[0]
    );
    // 引擎迭代序 Unit→Destr→Item（已证三队列站链逐项对拍）。
    let expect: [(&SceneSyncKind, u32); 4] = [
        (&SceneSyncKind::Unit, 11),
        (&SceneSyncKind::Unit, 12),
        (&SceneSyncKind::Destructable, 21),
        (&SceneSyncKind::Item, 31),
    ];
    for (i, (kind, handle)) in expect.iter().enumerate() {
        let e = &j[1 + i];
        match e {
            SceneSyncEvent::Slot104Dispatch {
                kind: k,
                handle: h,
                iter_site,
                iter_wrapper,
                sync_body,
                slot104_site,
                slot104_body,
            } => {
                assert_eq!(k, *kind, "迭代序[{i}]");
                assert_eq!(h, handle);
                assert_eq!(*iter_site, kind.iter_site(), "迭代站[{i}]");
                assert_eq!(*iter_wrapper, kind.iter_wrapper());
                assert_eq!(*sync_body, kind.sync_body());
                assert_eq!(*slot104_site, kind.slot104_site(), "slot104 调用站[{i}]");
                assert_eq!(*slot104_body, kind.slot104_body());
            }
            other => panic!("日志[{i}] 应为 slot104 派发，得 {other:?}"),
        }
    }
    // 残沿三路计数申报（0x5d4=1、0x5e4/0x5f4=0；消费体锚随行）。
    assert!(
        matches!(
            &j[5],
            SceneSyncEvent::ResidualQueueSkipped {
                queue_data_off: 0x5d4,
                count: 1,
                consumer: 0x6f361f80,
            }
        ),
        "残沿[0]：{:?}",
        j[5]
    );
    assert!(matches!(
        &j[6],
        SceneSyncEvent::ResidualQueueSkipped {
            queue_data_off: 0x5e4,
            count: 0,
            ..
        }
    ));
    assert!(matches!(
        &j[7],
        SceneSyncEvent::ResidualQueueSkipped {
            queue_data_off: 0x5f4,
            count: 0,
            ..
        }
    ));
    assert!(
        matches!(j[8], SceneSyncEvent::QueuesCleared),
        "清零收尾：{:?}",
        j[8]
    );
    assert_eq!(j.len(), 9);

    // 帧 2：队列已清零（循环完毕清零语义）——空批只余骨架行。
    chain.frame(&mut host, 60).expect("帧 2");
    let j2 = chain.scene_sync_journal();
    assert_eq!(j2.len(), 5, "空批＝BatchStarted+残沿×3+QueuesCleared");
    assert!(matches!(j2[0], SceneSyncEvent::BatchStarted));
    assert!(matches!(j2[4], SceneSyncEvent::QueuesCleared));
}

/// 面二十：C-EV2-2/3 hover 状态承载——CGameUI ctor 初始注册（CSelectMode）→
/// 步进发射/投递序（先离场后入场=纯核保证）→CTargetMode 兼置静默门→门翻转
/// 后 NoHit 静默清旧→Trackable OnTrack 门序→退栈对称注销。
#[test]
fn hover_state_machine_and_mode_symmetry() {
    let (mut chain, _host) = mk_live_chain("hover");

    // CGameUI ctor 站转录（0x6f34b6af/ca）：为 CSelectMode 注册对称对
    // （wf_f1c0=0 → 清旧支+尾部重拾取，e0313j §2 全序）。
    chain.hover_install_default_select_mode(0);
    // CSelectMode slot9 激活序（e0313j §2 全序，wf_f1c0=0 门）：注册对称对→
    // FUN_6f36c240 清旧（空 hover=仅 HoverCleared 行）→尾部 FUN_6f36f210 重拾取。
    let j = chain.hover_journal();
    assert!(
        matches!(
            &j[0],
            HoverJournalEvent::ModeRegistered {
                mode: "CSelectMode",
                activate: true
            }
        ),
        "初始注册行：{:?}",
        j.first()
    );
    assert_eq!(&j[1], &HoverJournalEvent::HoverCleared, "门零支清旧行");
    assert_eq!(
        &j[2],
        &HoverJournalEvent::RepickRequested,
        "激活尾部重拾取行"
    );
    assert_eq!(j.len(), 3);

    // 步进①：SpriteHit 普通实体 → 0x1a0066 入场，投递 CSelectMode handler。
    let u1 = HoveredEntity {
        handle: 7,
        kind: PickEntityKind::Sprite,
    };
    let out = chain
        .hover_state()
        .pick_step(WorldPickInput::SpriteHit(u1), false);
    assert_eq!(out.ret, 1);
    assert_eq!(out.emits.len(), 1, "首入=单入场");
    let j = chain.hover_journal();
    assert!(
        matches!(
            j.last(),
            Some(HoverJournalEvent::Delivered {
                tag: 0x1a_0066,
                handler: 0x6f37_75c0,
            })
        ),
        "投递锚=CSelectMode slot3 跳表 sprite handler：{:?}",
        j.last()
    );

    // 步进②：切 ghost 实体（0x1a0067）→先离场（0x1a0066）后入场（0x1a0067）。
    let g1 = HoveredEntity {
        handle: 8,
        kind: PickEntityKind::GhostImage,
    };
    let out2 = chain
        .hover_state()
        .pick_step(WorldPickInput::SpriteHit(g1), false);
    assert_eq!(out2.emits.len(), 2);
    // 步进②日志：Emitted 尾序＝先离场（0x1a0066，u1）→后入场（0x1a0067，
    // g1）；Delivered 逐 emit 追加（最后=ghost handler 0x6f375a60）。
    let emitted_tail: Vec<&HoverJournalEvent> = chain
        .hover_journal()
        .iter()
        .filter(|e| matches!(e, HoverJournalEvent::Emitted(_)))
        .collect();
    let m = emitted_tail.len();
    assert!(m >= 2, "发射行不足：{m}");
    assert!(
        matches!(
            emitted_tail[m - 2],
            HoverJournalEvent::Emitted(war3::game_input::world_pick::HoverEmit::WorldFrameFire {
                tag: 0x1a_0066,
                entity,
                enter: false,
            }) if *entity == u1
        ),
        "先离场：{:?}",
        emitted_tail[m - 2]
    );
    assert!(
        matches!(
            emitted_tail[m - 1],
            HoverJournalEvent::Emitted(war3::game_input::world_pick::HoverEmit::WorldFrameFire {
                tag: 0x1a_0067,
                enter: true,
                ..
            })
        ),
        "后入场：{:?}",
        emitted_tail[m - 1]
    );
    assert!(
        matches!(
            chain.hover_journal().last(),
            Some(HoverJournalEvent::Delivered {
                tag: 0x1a_0067,
                handler: 0x6f37_5a60,
            })
        ),
        "投递锚=ghost handler：{:?}",
        chain.hover_journal().last()
    );

    // CTargetMode 激活（对称注册＋兼置 [wf+0x1c4]=1 → 静默门同址投影）。
    chain.hover_state().mode_deactivate(0);
    chain.hover_state().mode_activate(1, 0);
    assert!(
        chain
            .hover_journal()
            .contains(&HoverJournalEvent::SilentGateSet),
        "CTargetMode 兼置静默门行缺失"
    );
    // 门翻转后 NoHit：静默清旧（无离场发射）且门复位。
    let out3 = chain.hover_state().pick_step(WorldPickInput::NoHit, false);
    assert_eq!(out3.ret, 0);
    assert!(out3.emits.is_empty(), "门翻转后首次 NoHit 不重发离场");

    // Trackable 命中＋已订阅 → 0x1a006a → OnTrack fired 0x80208（先重入门）。
    let t1 = HoveredEntity {
        handle: 9,
        kind: PickEntityKind::Trackable,
    };
    let out4 = chain
        .hover_state()
        .pick_step(WorldPickInput::SpriteHit(t1), true);
    assert_eq!(out4.emits.len(), 1);
    assert!(matches!(
        &out4.emits[0],
        war3::game_input::world_pick::HoverEmit::TrackableOnTrack {
            tag: 0x1a_006a,
            entity: t1,
            enter: true,
            fired: Some(war3::game_input::world_pick::TrackableFireEvent {
                event_id: 0x0008_0208,
                ..
            }),
        }
    ));
    // 投递锚=CTrackable::slot3 接收侧（vt 0x6f971318）。
    assert!(matches!(
        chain.hover_journal().last(),
        Some(HoverJournalEvent::Delivered {
            tag: 0x1a_006a,
            handler: 0x6f97_1318,
        })
    ));

    // 退栈对称注销。
    chain.hover_state().mode_deactivate(1);
    assert!(
        matches!(
            chain.hover_journal().last(),
            Some(HoverJournalEvent::ModeRegistered {
                mode: "CTargetMode",
                activate: false,
            })
        ),
        "注销行：{:?}",
        chain.hover_journal().last()
    );
}

/// 面廿一：C-EV2-4 帧树 hit-test 分发体（FUN_6f0996e0 站级转录）——门 &3、
/// 翻转支 slot48/slot46 坐标归一（0.5f 初值→变换对象）、子链 cmove 实参、
/// 尾自测 bit1/翻转跳过、命中路径与早退。
#[test]
fn mouse_hit_walk_transform_and_selftest() {
    // 事件=镜像域位形（event_id=-1 初值＋显式坐标 13/28）。
    let mut ev = CMouseEvent::new_default();
    assert_eq!(ev.event_id, 0xffff_ffff, "镜像初值位型");
    assert_eq!(ev.ui_x.to_bits(), 0x3f00_0000, "0.5f 勘正位型");
    ev.ui_x = 13.0;
    ev.ui_y = 28.0;

    // 树：根（缺省旗=0x2C，&3==0 门开）→子 A（翻转支：slot48=(10,20)、
    // slot46 帧数据序 [y0=5, x0=1, ·, ·]）→孙 B（尾自测命中点）。
    fn hit_tree() -> FrameWalkNode {
        let mut root = FrameWalkNode::default();
        let mut child_a = FrameWalkNode::default();
        child_a.flip_bit_c = true;
        child_a.scroll_offset = Some((10.0, 20.0));
        child_a.boundary_rect = Some([5.0, 1.0, 0.0, 0.0]);
        child_a.children = vec![FrameWalkNode::default()];
        root.children = vec![child_a];
        root
    }

    // 跑 A（站① miss 面）：谓词首判（站①）未命中、次判（孙尾自测）命中。
    let mut calls = 0usize;
    let mut seen: Vec<(f32, f32)> = Vec::new();
    let (hit, events) = mouse_hit_walk(&hit_tree(), &ev, &mut |_node, e| {
        calls += 1;
        seen.push((e.ui_x, e.ui_y));
        calls >= 2
    });
    assert_eq!(
        hit.as_deref(),
        Some(&[0usize, 0usize][..]),
        "命中路径=根→A→B"
    );
    // 谓词事件序：站①=原事件（13,28）；孙尾自测=变换对象（cmove 字面——
    // 站① miss 时未归一＝默认 0.5f 坐标，EV4 §D 字面沿留注记）。
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0], (13.0, 28.0), "站①恒原事件");
    assert_eq!(
        seen[1].0.to_bits(),
        0x3f00_0000,
        "站① miss→变换对象默认 x=0.5f"
    );
    assert_eq!(
        seen[1].1.to_bits(),
        0x3f00_0000,
        "站① miss→变换对象默认 y=0.5f"
    );
    // 站序：子链派发→翻转自测块（slot48 出参＋站① miss）→孙派发（cmove
    // 翻转≠0 传变换对象）→孙尾自测命中＝早退（根尾自测未达）。
    assert_eq!(events.len(), 5);
    assert!(matches!(
        &events[0],
        MouseHitEvent::ChildDispatched {
            depth: 1,
            index: 0,
            used_transform: false
        }
    ));
    assert!(matches!(
        &events[1],
        MouseHitEvent::FlipSelfTestEntered {
            scroll: Some((10.0, 20.0)),
            self_test_hit: false,
        }
    ));
    assert!(matches!(&events[2], MouseHitEvent::FlipSelfTestMissed));
    assert!(matches!(
        &events[3],
        MouseHitEvent::ChildDispatched {
            depth: 2,
            index: 0,
            used_transform: true
        }
    ));
    assert!(matches!(events[4], MouseHitEvent::Hit));

    // 跑 B（站①命中面）：谓词恒真——站①收原事件、变换归一落账、孙收变换
    // 事件；孙命中即整树早退（根尾自测未达）。
    let mut seen2: Vec<(f32, f32)> = Vec::new();
    let (hit2, events2) = mouse_hit_walk(&hit_tree(), &ev, &mut |_node, e| {
        seen2.push((e.ui_x, e.ui_y));
        true
    });
    assert_eq!(hit2.as_deref(), Some(&[0usize, 0usize][..]), "孙命中早退");
    assert_eq!(seen2.len(), 2);
    assert_eq!(seen2[0], (13.0, 28.0), "站①原事件");
    assert_eq!(
        seen2[1],
        (2.0, 3.0),
        "变换事件 x'=max(13−1,0)−10=2 y'=max(28−5,0)−20=3"
    );
    let pos = events2
        .iter()
        .position(|e| matches!(e, MouseHitEvent::LocalTransformBuilt))
        .expect("变换构建行在");
    assert!(matches!(
        &events2[pos - 1],
        MouseHitEvent::FlipSelfTestEntered {
            self_test_hit: true,
            ..
        }
    ));
    assert!(
        matches!(
            &events2[pos + 1],
            MouseHitEvent::CoordNormalized { x, y }
                if x.to_bits() == 2.0f32.to_bits() && y.to_bits() == 3.0f32.to_bits()
        ),
        "归一落账 x'=2 y'=3：{:?}",
        events2[pos + 1]
    );
    assert!(matches!(events2.last(), Some(MouseHitEvent::Hit)));

    // 跑 C（根自身命中）：单节点树、谓词恒真——无子链→根尾自测（恒原
    // 事件）命中＝空路径。
    let mut solo = FrameWalkNode::default();
    solo.children = Vec::new();
    let mut seen3: Vec<(f32, f32)> = Vec::new();
    let (hit3, events3) = mouse_hit_walk(&solo, &ev, &mut |_node, e| {
        seen3.push((e.ui_x, e.ui_y));
        true
    });
    assert_eq!(hit3, Some(Vec::new()), "根命中=空路径");
    assert_eq!(seen3, vec![(13.0, 28.0)], "尾自测恒原事件（[ebp-0x50]）");
    assert_eq!(events3, vec![MouseHitEvent::Hit]);

    // 门关：&3≠0 → WalkGateClosed 未命中。
    let mut gated = FrameWalkNode::default();
    gated.flags_b0 = WALK_FLAG_STATE_MASK; // bit0 置位＝&3≠0。
    let (hit4, events4) = mouse_hit_walk(&gated, &ev, &mut |_, _| true);
    assert_eq!(hit4, None);
    assert_eq!(events4, vec![MouseHitEvent::WalkGateClosed]);

    // bit1 尾自测跳过（e0334 执行台对照：置位→0、清位→返帧）。
    let mut nobit = FrameWalkNode::default();
    nobit.no_self_hit = true;
    let (hit5, events5) = mouse_hit_walk(&nobit, &ev, &mut |_, _| true);
    assert_eq!(hit5, None);
    assert!(
        matches!(
            events5.last(),
            Some(MouseHitEvent::TailSelfTestSkipped {
                bit1: true,
                flip: false
            })
        ),
        "bit1 跳过行：{:?}",
        events5.last()
    );

    // 翻转帧自身不出尾自测（ebx≠0 跳过；站① miss→出块→无子链→尾跳过）。
    let mut flipped = FrameWalkNode::default();
    flipped.flip_bit_c = true;
    let (hit6, events6) = mouse_hit_walk(&flipped, &ev, &mut |_, _| false);
    assert_eq!(hit6, None);
    assert!(
        matches!(
            events6.last(),
            Some(MouseHitEvent::TailSelfTestSkipped {
                bit1: false,
                flip: true
            })
        ),
        "翻转跳过行：{:?}",
        events6.last()
    );
}

/// 面廿二：C-EV2-5 帧尾分发接线——镜像域 ca 臂写入/c8 臂零写（MouseEventMirror
/// 单一源接线核）＋链级帧驱动尾窗（FUN_6f09be30 0x6f09bf36/3b）接管者切换
/// （TakeoverSet→TailHitSame→TakerCleared；通知=日志记录零伪造调用）。
#[test]
fn frame_tail_dispatch_taker_switch_and_mirror_arms() {
    // 镜像域路由器臂语义（game_input::mouse_event 单一源，接线核）。
    let mut st = FrameTailMouseState::default();
    let mut incoming = CMouseEvent::new_default();
    incoming.event_id = 0x4005_00ca;
    incoming.ui_x = 0.25;
    incoming.ui_y = 0.75;
    assert!(
        st.mirror.apply_router_arm(0x4005_00ca, &incoming),
        "ca 臂写镜像"
    );
    assert_eq!(st.mirror.frame_tail_event().event_id, 0x4005_00ca);
    assert_eq!(st.mirror.frame_tail_event().ui_x, 0.25);
    let mut other = CMouseEvent::new_default();
    other.event_id = 0x4005_00c8;
    assert!(
        !st.mirror.apply_router_arm(0x4005_00c8, &other),
        "c8 臂零写镜像"
    );
    assert_eq!(
        st.mirror.frame_tail_event().event_id,
        0x4005_00ca,
        "未被 c8 覆写"
    );
    // atexit 复位面（0x6f943b00：仅 +0x00 vt→TRefCnt）。
    let mut mirror_only = st.mirror;
    mirror_only.event.atexit_reset_vt();
    assert_eq!(mirror_only.event.vtable, 0x6f95_214c);

    // 链级帧尾接线：镜像 ca 写入→点测谓词命中根（路径 []）。
    let (mut chain, mut host) = mk_live_chain("ftail");
    {
        let ft = chain.frame_tail_state();
        ft.mirror.apply_router_arm(0x4005_00ca, &incoming);
        ft.set_point_test(Box::new(|_node, _e| true));
    }
    chain.frame(&mut host, 30).expect("帧 1");
    assert_eq!(
        chain.frame_tail_state().taker,
        Some(vec![]),
        "根命中=空路径接管"
    );
    let j = chain.frame_tail_journal();
    assert!(
        matches!(j[0], FrameTailEvent::DispatchCalled),
        "尾窗首行：{:?}",
        j[0]
    );
    assert!(
        matches!(
            &j[1],
            FrameTailEvent::TakeoverSet {
                old_slot35_notify: false,
                new_slot34_notify: true,
            }
        ),
        "接管者切换行（slot34 激活通知）：{:?}",
        j[1]
    );
    // 走查站日志：门开无 WalkGateClosed；尾自测命中行。
    let wj = chain.frame_tail_walk_journal();
    assert!(!wj.is_empty());
    assert!(matches!(wj.last(), Some(MouseHitEvent::Hit)));

    // 帧 2 同命中 → TailHitSame（零通知）。
    chain.frame(&mut host, 60).expect("帧 2");
    assert!(
        chain
            .frame_tail_journal()
            .contains(&FrameTailEvent::TailHitSame),
        "同接管者行缺失"
    );

    // 帧 3 谓词撤除 → 未命中 → 旧接管者≠0 → TakerCleared（slot35 通知）。
    chain.frame_tail_state().clear_point_test();
    chain.frame(&mut host, 90).expect("帧 3");
    assert_eq!(chain.frame_tail_state().taker, None, "接管者清零");
    assert!(
        matches!(
            chain.frame_tail_journal().last(),
            Some(FrameTailEvent::TakerCleared {
                old_slot35_notify: true,
            })
        ),
        "清零行：{:?}",
        chain.frame_tail_journal().last()
    );
}
