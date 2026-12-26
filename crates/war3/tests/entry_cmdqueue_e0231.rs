//! E-0231 刀6 消费验收（lib 面）：命令队列环回接缝（出站缓冲→记录链→
//! 时钟泵信用直供→E-0210 门面 fire）+ HUD 面（两域并列投影）+ **观察者→
//! 暂停站链未证红线**（fire 出的 0x01 不自动驱动暂停站）。
//!
//! 证据（在库，零新取证）：E-0231 事实D（时钟泵 turn/信用）+事实F（站体）+
//! 事实G（下游消费者/信用闭环）+事实H（供给三路/写入站）；E-0210（命令码/
//! 载荷/失败门——单一源=netcmd）；E-0219 定谳①②（批/帧文法）；E-0213 面②
//! （暂停命令对）；E-0209/E-0177/E-0193（HUD 快照消费侧语境=game_hud 既有）。
//!
//! 语料门：war3.mpq（Booty Bay 真档链）缺失即 panic（基准必在）。

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use war3::game_input::source::SourcedInput;
use war3::game_input::{KeyKind, ACTIVATE_GATE_OPEN};
use war3::game_session::{self, LoadPolicy, StartOutcome};
use war3::netcmd::{
    ChainRecord, CommandPump, CommandRecordChain, DispatchEvent, GateEnv, PumpMode,
    SendGateReadings, StreamStop, SuppressReason,
};
use war3::netsession::{state, DESCRIPTOR_DWORDS};
use war3::tick_runtime::{JournalOp, WorldTickHost};
use war3::world_entry::WorldEntryChain;
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// war3.mpq 档内 (2)BootyBay.w3m 提取到临时盘（world_entry_e0231 同法；序号
/// 唯一路径防并行互踩）。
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
    let tmp = std::env::temp_dir().join(format!("entry_cmdq_booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

fn loaded_session(tag: &str) -> game_session::GameSession {
    let tmp = booty_path(tag);
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    }
}

fn mk_chain(tag: &str) -> WorldEntryChain {
    WorldEntryChain::new(loaded_session(tag), NonZeroUsize::new(2).unwrap(), 1)
}

/// 合并 host：worldstart 全门放行 + 下游门读数全开（事实G 消费者面）+
/// 观察者分发体发起者读数（默认 -1=暂停支放行位形；恢复支需测试改非 -1）。
struct FullHost {
    game_ticks: usize,
    pauser_02dd: i8,
    save_gate: bool,
    /// 诊断信用钩（ClientHost 同形 `Some(25)`；`None`=记录链唯一信用源）。
    diag_credit: Option<i32>,
}

impl Default for FullHost {
    fn default() -> Self {
        FullHost {
            game_ticks: 0,
            pauser_02dd: -1,
            save_gate: false,
            diag_credit: None,
        }
    }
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
    fn cgameui_present(&mut self) -> bool {
        true
    }
    fn timer_gate_38(&mut self) -> bool {
        true
    }
    fn observer_pauser_02dd(&mut self) -> i8 {
        self.pauser_02dd
    }
    fn save_arm_gate(&mut self) -> bool {
        self.save_gate
    }
    fn command_pump(&mut self, _event: war3::worldclock::ClockEvent) {
        self.game_ticks += 1;
    }
    fn command_chain_step(&mut self) -> Option<i32> {
        self.diag_credit
    }
}

/// 开门链（接缝①+②：begin_world 过终门 → F3 合法序；站体=显式注入——
/// 触发源已闭合=记录流 0x1c GameReady（类键 0x4009007f·E-0231 沿留闭环）。
/// 投影按「初始化优先」——Playing 需两接缝都过）。
fn open_gate(chain: &mut WorldEntryChain, host: &mut (impl WorldStartHost + WorldTickHost)) {
    chain
        .begin_world(host, true, 0xaa, 0xbb)
        .expect("全门放行过终门");
    let desc = [0u32; DESCRIPTOR_DWORDS];
    assert!(chain.net_join(host, 0, 1, true, &desc, 1, 7).unwrap());
    assert!(chain.net_event_state3(host, 0, 1).unwrap());
    assert!(chain.net_event_playing(host, 0, 1).unwrap());
    assert_eq!(chain.world().session_gate_state(), state::PLAYING);
}

/// 喂一次 Space 激活（press→release；激活门开）。
fn space_tap(chain: &mut WorldEntryChain) -> war3::game_input::CommandRecord {
    let r1 = chain.feed_input(
        SourcedInput::win32_key(0x20, KeyKind::Press, ACTIVATE_GATE_OPEN),
        &SendGateReadings::OPEN,
    );
    let _ = r1;
    chain.feed_input(
        SourcedInput::win32_key(0x20, KeyKind::Release, ACTIVATE_GATE_OPEN),
        &SendGateReadings::OPEN,
    )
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

// ===== 命令队列环回：输入 → 出站 → 记录链 → 信用 → E-0210 fire =====

/// 环回主链（刀9 解禁，事实L）：Space 激活 → submit(Pause)+出站 0xa0001 →
/// flush 装配 → frame 内泵 fire 0x01 → 观察者成员（FUN_6f30ada0 产品面同步
/// 收集）→帧尾分发体 FUN_6f354240（远程发送者支：观战判定门放行，判定写
/// [CGameUI+0x258]=1）→**暂停站自动驱动** PAUSING——刀7「fire 不驱动站」
/// 红线按 v..ad 证据翻案 → 直接注信用过 turn：turn 尾 PAUSED → Unpause
/// fire 0x02（观战者读数位形 specA=0）→恢复站 6→4 回 PLAYING。
#[test]
fn cmdqueue_observer_dispatch_drives_pause_station() {
    let mut chain = mk_chain("loop");
    let mut host = FullHost::default();
    open_gate(&mut chain, &mut host);

    // 激活链：press→release→click → 切换钮 → submit(Pause)。
    let rec = space_tap(&mut chain);
    assert!(matches!(
        rec.outcome,
        war3::game_input::Outcome::ToggleSubmitted { .. }
    ));
    // 出站镜像：恰一条 0xa0001（子码 0x01；零载荷族）。
    let entries = chain.input_bus_mut().outbox().entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].code, 0x000a_0001);
    assert!(entries[0].payload.is_empty(), "Pause=零载荷族");

    // 装配环回（宿主显式；帧文法 0x1f）。
    let record = chain.flush_outbox(0x1f, 0x42, 0, false).expect("非空缓冲");
    assert_eq!(record.frame, 0x1f);
    assert_eq!(chain.command_chain().len(), 1);

    chain.register_tick_handlers();
    let rep = chain.frame(&mut host, 25).expect("走时门开");
    assert_eq!(rep.cause.game_ticks, 0);
    assert_eq!(chain.ticks().record.cmd_buffer_0284, 1);

    // E-0210 fire 面：载荷字段/命令码/发送者 canon 对合（单一源=netcmd）。
    let fired = fired_events(&chain);
    assert_eq!(fired.len(), 1);
    match fired[0] {
        DispatchEvent::Fired(d) => {
            assert_eq!(d.subcode, 0x01);
            assert_eq!(d.code, 0x000a_0001);
            assert_eq!(d.name, "Pause");
            assert_eq!(d.sender, 0);
            assert!(d.values.is_empty());
        }
        other => panic!("应 Fired，得 {other:?}"),
    }
    assert_eq!(chain.command_chain().len(), 0, "记录链排空");

    // **解禁断言**：fire 经观察者→分发体自动驱动暂停站（远程发送者支）——
    // GAME_STATE=PAUSING（原「不驱动站」红线按事实L 翻案）。
    assert_eq!(chain.world().session_gate_state(), state::PAUSING);
    assert_eq!(
        chain.chain_phase(),
        war3::world_entry::ChainPhase::Playing,
        "PAUSING 归 Playing 投影"
    );
    // journal：ObserverDispatch 边（判定 1/站调/站收/前后状态）。
    let obs: Vec<&war3::tick_runtime::JournalEntry> = chain
        .ticks()
        .journal()
        .iter()
        .filter(|e| matches!(e.op, JournalOp::ObserverDispatch { .. }))
        .collect();
    assert_eq!(obs.len(), 1);
    match &obs[0].op {
        JournalOp::ObserverDispatch {
            subcode,
            sender,
            body_ran,
            proceed,
            judgment,
            station_called,
            station_accepted,
            state_before,
            state_after,
        } => {
            assert_eq!((*subcode, *sender), (0x01, 0));
            assert!(*body_ran && *proceed, "CGameUI 在场+判定放行");
            assert_eq!(*judgment, 1, "[CGameUI+0x258]=1");
            assert!(*station_called && *station_accepted);
            assert_eq!(
                (*state_before, *state_after),
                (state::PLAYING, state::PAUSING)
            );
        }
        other => panic!("应 ObserverDispatch，得 {other:?}"),
    }

    // PAUSING→PAUSED：直接注入信用过一 turn（避免混合命令批的观察者序列
    // 干扰——帧内 PAUSING 臂照派，turn 尾 5→6）。
    chain.world_mut().session.records[0].cmd_buffer_0284 = 30;
    let rep = chain.frame(&mut host, 50).expect("走时门开");
    assert!(rep.cause.game_ticks > 0, "30 字节信用 ≥25 → turn 消耗");
    assert_eq!(chain.world().session_gate_state(), state::PAUSED);
    assert_eq!(chain.chain_phase(), war3::world_entry::ChainPhase::Paused);

    // 解禁恢复路：再 tap=Unpause 提交（0xa0002）→ fire 0x02 → 帧尾分发体
    // 恢复支（发起者读数位形=0：恢复支要求 ≠-1）→恢复站 6→4。
    host.pauser_02dd = 0;
    let _ = space_tap(&mut chain);
    let entries = chain.input_bus_mut().outbox().entries();
    assert_eq!(entries[0].code, 0x000a_0002, "切换钮：Pause→Unpause");
    assert!(chain.flush_outbox(0x1f, 0x42, 0, false).is_some());
    let _ = chain.frame(&mut host, 75).expect("走时门开");
    assert_eq!(
        chain.world().session_gate_state(),
        state::PLAYING,
        "fire 0x02 经分发体驱动恢复站（6→4）"
    );
    let obs: Vec<&war3::tick_runtime::JournalEntry> = chain
        .ticks()
        .journal()
        .iter()
        .filter(|e| matches!(e.op, JournalOp::ObserverDispatch { .. }))
        .collect();
    assert_eq!(obs.len(), 2);
    match &obs[1].op {
        JournalOp::ObserverDispatch {
            subcode,
            station_accepted,
            state_after,
            ..
        } => {
            assert_eq!(*subcode, 0x02);
            assert!(*station_accepted);
            assert_eq!(*state_after, state::PLAYING);
        }
        other => panic!("应 ObserverDispatch，得 {other:?}"),
    }

    // 未装观察者位形（CGameUI 缺席）：fire 照发（E-0210 面）但分发体不执行
    // ——站不调、GAME_STATE 不动（body_ran=false 落档）。
    let mut chain2 = mk_chain("noobs");
    struct NoUiHost;
    impl WorldStartHost for NoUiHost {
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
    }
    impl WorldTickHost for NoUiHost {}
    open_gate(&mut chain2, &mut NoUiHost);
    let _ = space_tap(&mut chain2);
    assert!(chain2.flush_outbox(0x1f, 0x42, 0, false).is_some());
    let _ = chain2.frame(&mut NoUiHost, 25).expect("帧");
    assert_eq!(fired_events(&chain2).len(), 1, "fire 面不依赖 CGameUI");
    assert_eq!(
        chain2.world().session_gate_state(),
        state::PLAYING,
        "分发体=CGameUI 方法——缺席位形站不调"
    );
    match &chain2
        .ticks()
        .journal()
        .iter()
        .find(|e| matches!(e.op, JournalOp::ObserverDispatch { .. }))
        .expect("落档")
        .op
    {
        JournalOp::ObserverDispatch {
            body_ran,
            station_called,
            state_before,
            state_after,
            ..
        } => {
            assert!(!*body_ran && !*station_called);
            assert_eq!(state_before, state_after);
        }
        other => panic!("应 ObserverDispatch，得 {other:?}"),
    }
}

/// E-0210 失败门语义保持：封锁位（[env+0x2a8]≠0 → idle=false）时 0x01 被
/// 实时门抑制（Suppressed(RealtimeGate)——{0x01,0x02,0x06}=WhenIdle 惰门）；
/// 发送者未映射位形（0xff=SENDER_UNSET）被 fire 尾门拒。
#[test]
fn cmdqueue_failure_gates_preserved() {
    // 实时门：封锁位非零。
    let mut chain = mk_chain("gate");
    let mut host = FullHost::default();
    open_gate(&mut chain, &mut host);
    chain.set_pump_gate_env(GateEnv {
        idle: false, // [env+0x2a8]≠0：封锁许可位
        ..GateEnv::default()
    });
    let _ = space_tap(&mut chain);
    chain.flush_outbox(0x1f, 0x42, 0, false).expect("装配");
    chain.frame(&mut host, 25).expect("帧");
    let j = chain.command_chain().journal();
    assert!(j.iter().any(|r| r.events.iter().any(|e| matches!(
        e,
        DispatchEvent::Suppressed {
            subcode: 0x01,
            reason: SuppressReason::RealtimeGate,
            ..
        }
    ))));
    assert!(fired_events(&chain).is_empty());

    // 发送者门：SENDER_UNSET（未解析发送者——fire 尾 [obj+0x15]!=-1 门）。
    let mut chain2 = mk_chain("sender");
    let mut host2 = FullHost::default();
    open_gate(&mut chain2, &mut host2);
    let _ = space_tap(&mut chain2);
    chain2.flush_outbox(0x1f, 0x99, 0xff, false).expect("装配");
    chain2.frame(&mut host2, 25).expect("帧");
    let j2 = chain2.command_chain().journal();
    assert!(j2.iter().any(|r| r.events.iter().any(|e| matches!(
        e,
        DispatchEvent::Suppressed {
            subcode: 0x01,
            reason: SuppressReason::SenderUnset,
            ..
        }
    ))));
    assert!(fired_events(&chain2).is_empty());
}

// ===== HUD 面（两域并列投影） =====

/// hud_face：会话域（snapshot——E-0209/E-0177/E-0193 消费侧单一源）与世界域
/// （GAME_STATE/game_ms/闲置累加器=事实D/G）并列；submit(Pause) 只翻会话
/// paused 镜像，GAME_STATE 不动；frame 后 drive 缓存+闲置累加器在档。
#[test]
fn hud_face_two_domain_projection() {
    let mut chain = mk_chain("hud");
    let mut host = FullHost::default();
    open_gate(&mut chain, &mut host);

    // 未驱动：drive=None。
    assert!(chain.hud_face().drive.is_none());

    // submit(Pause)：会话域 paused=true；世界域 GAME_STATE=PLAYING——两域
    // 分立在一个投影结构里同时可见（互不改写）。
    let _ = space_tap(&mut chain);
    let face = chain.hud_face();
    assert!(face.snapshot.paused, "会话域：命令对镜像");
    assert_eq!(face.game_state, state::PLAYING, "世界域：状态机不动");
    assert_eq!(face.snapshot.phase, war3::glue::ingame::Phase::WaitWorld);

    // frame 后：drive 缓存+game_ms 推进+闲置累加器（事实G——CGameUI 域）。
    chain.register_tick_handlers();
    let _ = chain.flush_outbox(0x1f, 0x42, 0, false);
    let rep = chain.frame(&mut host, 25).expect("帧");
    let face = chain.hud_face();
    assert_eq!(face.drive, Some(rep));
    assert_eq!(face.game_ms, chain.ticks().clock.game_ms_1c70);
    // AsyncIdle 累计＝链式承载（FHDRV-EV5 §A/C-EV5-1）：本帧载荷在帧宿主帧头
    // 取出清零（0x6f3684af/0x6f3684ce）——帧后 hud 读数归零（取走值落
    // frame_host.traversal_p1＝施加体 p1，专测在 world_entry_fxhost 面十八）。
    assert_eq!(
        face.idle.async_secs_23c.to_bits(),
        0.0f32.to_bits(),
        "AsyncIdle 25ms→0.025s 帧头取出清零（链式承载）"
    );
    assert!(face.idle.idle_secs_238 >= 0.0);
    // last_drive 访问面。
    assert_eq!(chain.last_drive(), Some(rep));
}

/// 不可玩红线：命令队列+消费者接线后 playability 恒假（world-simulation-
/// body Pending 在册；MISSING_INPUTS 非空）；驱动多帧不翻真。
#[test]
fn playability_stays_false_after_cmdqueue_wiring() {
    let mut chain = mk_chain("play");
    let mut host = FullHost::default();
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();
    let _ = space_tap(&mut chain);
    let _ = chain.flush_outbox(0x1f, 0x42, 0, false);
    for ts in [25, 50, 75, 100] {
        let _ = chain.frame(&mut host, ts).expect("帧");
    }
    let audit = chain.playability();
    assert!(!audit.playable(), "缺口在册即不可玩");
    assert_eq!(
        audit.status_of("world-simulation-body"),
        Some(war3::world_events::ConsumerStatus::Pending)
    );
    assert!(!audit.missing_inputs.is_empty());
    assert!(chain.chain_phase() == war3::world_entry::ChainPhase::Playing);
}

// ===== 刀10：Save 观察者臂（0xa0006→存档暂停站+UI 回退+计时域发射） =====

/// Save 臂主链：直装供给面推 0x06 记录 → frame 泵 fire → 帧尾臂执行：
/// 可存档门开 → save_pause 站（PLAYING→PAUSING+预算 8000+恢复旗；
/// ret=was_paused=0 ∧ CGameUI → UI 本地回退形状）→game∧001c→
/// timer_03e8 真写清零+0x80303 发射形状 → journal 九字段逐项。
/// 门关位形=臂整体不动作（GAME_STATE/计时域不动）。
#[test]
fn save_arm_routes_save_pause_station_with_ui_fallback() {
    let mut chain = mk_chain("save");
    let mut host = FullHost {
        save_gate: true,
        ..FullHost::default()
    };
    open_gate(&mut chain, &mut host);
    // 计时域预置非零（发射段真写断言锚——FUN_6f266b00 [game+0x3e8]=0）。
    chain.world_mut().game.timer_03e8 = 5;

    // 直装记录（供给三路之直装路；wire=[sender_key][len u16 LE][0x06]）。
    let mut payload = vec![0x42u8, 1, 0];
    payload.push(0x06);
    chain.push_command_record(war3::netcmd::ChainRecord::new(0x1f, payload, 0, false));
    chain.set_command_sender(0x42, 0);
    assert_eq!(chain.command_chain().len(), 1);

    let _ = chain.frame(&mut host, 25).expect("走时门开");
    // fire 0x06 照发（E-0210 面：Save 零载荷）。
    assert_eq!(fired_events(&chain).len(), 1);
    match &fired_events(&chain)[0] {
        DispatchEvent::Fired(d) => assert_eq!((d.subcode, d.name, d.sender), (0x06, "Save", 0)),
        other => panic!("应 Fired，得 {other:?}"),
    }
    // 站体驱动：PLAYING→PAUSING+预算 8000+恢复旗（netsession 单一源）。
    assert_eq!(chain.world().session_gate_state(), state::PAUSING);
    let rec = &chain.world().session.records[0];
    assert_eq!(rec.save_budget_02e0, 8000);
    assert_eq!(rec.resume_after_save_02e4, 1, "原未暂停 → 恢复旗");
    // 计时域发射段：真写清零。
    assert_eq!(
        chain.world().game.timer_03e8,
        0,
        "FUN_6f266b00 [game+0x3e8]=0"
    );
    // journal：ObserverSaveArm 九字段（ret=0 ∧ CGameUI → UI 回退形状在档）。
    let arm: Vec<&war3::tick_runtime::JournalEntry> = chain
        .ticks()
        .journal()
        .iter()
        .filter(|e| matches!(e.op, JournalOp::ObserverSaveArm { .. }))
        .collect();
    assert_eq!(arm.len(), 1);
    match &arm[0].op {
        JournalOp::ObserverSaveArm {
            sender,
            proceed,
            save_pause_ret,
            fallback_ui_pause,
            timer_emission,
            session_gate_104,
            sender_bookkeeping,
            state_before,
            state_after,
        } => {
            assert_eq!(*sender, 0);
            assert!(*proceed);
            assert_eq!(*save_pause_ret, 0, "was_paused=0（原未暂停）");
            assert!(fallback_ui_pause, "ret==0 ∧ CGameUI → (1,0xff,1,0,0) 回退");
            assert!(timer_emission, "game∧001c 缺省在 → 发射段走");
            assert!(sender_bookkeeping);
            assert!(
                session_gate_104,
                "在局门缺省 false（[env+0x610]≠1）→ 0x104 面走"
            );
            assert_eq!(
                (*state_before, *state_after),
                (state::PLAYING, state::PAUSING)
            );
        }
        other => panic!("应 ObserverSaveArm，得 {other:?}"),
    }

    // 门关位形：可存档门关 → 臂整体不动作（站不调、计时域不动）。
    let mut chain2 = mk_chain("saveoff");
    let mut host2 = FullHost::default(); // save_gate=false
    open_gate(&mut chain2, &mut host2);
    chain2.world_mut().game.timer_03e8 = 5;
    let mut payload = vec![0x42u8, 1, 0];
    payload.push(0x06);
    chain2.push_command_record(war3::netcmd::ChainRecord::new(0x1f, payload, 0, false));
    chain2.set_command_sender(0x42, 0);
    let _ = chain2.frame(&mut host2, 25).expect("帧");
    assert_eq!(fired_events(&chain2).len(), 1, "fire 面不依赖臂门");
    assert_eq!(
        chain2.world().session_gate_state(),
        state::PLAYING,
        "臂不动作"
    );
    assert_eq!(chain2.world().game.timer_03e8, 5, "计时域不动");
    match &chain2
        .ticks()
        .journal()
        .iter()
        .find(|e| matches!(e.op, JournalOp::ObserverSaveArm { .. }))
        .expect("落档")
        .op
    {
        JournalOp::ObserverSaveArm {
            proceed,
            fallback_ui_pause,
            state_before,
            state_after,
            ..
        } => {
            assert!(!proceed && !fallback_ui_pause);
            assert_eq!(state_before, state_after);
        }
        other => panic!("应 ObserverSaveArm，得 {other:?}"),
    }
}

// ===== 本地 0x1f 信用补给的记录合同（E-0342 B5 / E-0231 事实D / E-0219） =====
//
// 两条信用车道分开标示：
// - 记录车道：信用=CommandRecordChain 单步 `consumed`（FUN_6f3086a0 返回值，
//   经 FUN_6f310c80 入 `[pump_slot*0x304+0x284]`，仅 pump_slot==0 进
//   `env+0x284` 命令缓冲）；GameTick 由此信用经 turn 环驱动。
// - 诊断车道：宿主 `command_chain_step` 钩显式给常量（ClientHost/测试
//   FullHost 的 25ms）——非原版本地 0x1f 补给，仅空记录链时回落。

fn local_0x1f_batch(stream: &[u8]) -> Vec<u8> {
    let len = u16::try_from(stream.len()).unwrap();
    let mut v = vec![0x42u8, (len & 0xff) as u8, (len >> 8) as u8];
    v.extend_from_slice(stream);
    v
}

fn local_0x1f_idle_pump() -> CommandPump {
    CommandPump::new(PumpMode::Gated).with_gate_env(GateEnv {
        idle: true,
        ..GateEnv::default()
    })
}

fn local_0x1f_sender(key: u8) -> u8 {
    if key == 0x42 {
        0
    } else {
        0xff
    }
}

/// 记录车道直测：最短有效载荷、零流有效批、真档截断批、声明长截断批、
/// 缺席子码 DefaultExit；并钉 `consumed==0 → mode 置 0`（折叠哈希/回合
/// 收尾带/预算支均不触发）。
#[test]
fn local_0x1f_payload_boundaries_and_zero_consumption_mode() {
    // 1) 最短带命令载荷：4B `[42 01 00 01]`（批头 3B + 单字节 Pause）。
    let mut pump = local_0x1f_idle_pump();
    let mut chain = CommandRecordChain::new();
    chain.sync_save_budget(10);
    chain.push(ChainRecord::new(
        0x1f,
        local_0x1f_batch(&[0x01]),
        0,
        false,
    ));
    let r = chain
        .step(&mut pump, 0, &local_0x1f_sender)
        .unwrap()
        .expect("步进");
    assert_eq!(r.frame, 0x1f);
    assert_eq!(r.pump_slot, 0);
    assert_eq!(r.consumed, 1);
    assert_eq!(r.local_credit, 1, "槽 0 记录消费=命令缓冲信用");
    assert!(r.round_bumped, "泵槽 0 回合计数照推");
    assert_eq!(r.events.len(), 1);
    assert!(matches!(r.events[0], DispatchEvent::Fired(_)));
    assert_eq!(r.stop, Some(StreamStop::Exhausted));
    assert_eq!(r.save_budget_after, 9, "预算 10−1");
    assert!(!r.save_complete_fired);
    assert_eq!(chain.metering().round_count, 1);
    assert_eq!(chain.metering().credit_of(0), 1);
    assert_eq!(chain.metering().local_turn_tail_fires, 1, "mode=1 且消费>0");
    assert_eq!(
        chain.metering().fold_hash,
        0,
        "首步 (0*7+1)>>3 = 0（手算表；prev=0 两式同值）"
    );

    // 2) 3B 有效批 `[42 00 00]`（len=0）：批头可解析，泵 len==0 门跳过，
    //    消费 0 → mode 置 0：只有回合计数推进。
    let mut pump = local_0x1f_idle_pump();
    let mut chain = CommandRecordChain::new();
    chain.sync_save_budget(10);
    chain.push(ChainRecord::new(0x1f, vec![0x42, 0x00, 0x00], 0, false));
    let r = chain
        .step(&mut pump, 0, &local_0x1f_sender)
        .unwrap()
        .expect("步进");
    assert_eq!(r.consumed, 0);
    assert!(r.events.is_empty());
    assert_eq!(r.stop, Some(StreamStop::Exhausted));
    assert_eq!(r.local_credit, 0);
    assert!(r.round_bumped);
    assert_eq!(chain.metering().round_count, 1);
    assert_eq!(chain.metering().fold_hash, 0, "consumed=0 不动折叠哈希");
    assert_eq!(
        chain.metering().local_turn_tail_fires,
        0,
        "consumed=0 回合收尾带不触发"
    );
    assert_eq!(r.save_budget_after, 10, "consumed=0 预算支不进");
    assert!(!r.save_complete_fired);
    assert_eq!(chain.metering().credit_of(0), 0);

    // 3) 真档样本 0x1f len=2 payload `6d 00`（批头不齐）+ 声明长截断批
    //    `[42 05 00 01]`：均静默容忍，无事件、无信用、mode 置 0。
    for payload in [vec![0x6d, 0x00], vec![0x42, 0x05, 0x00, 0x01]] {
        let mut pump = local_0x1f_idle_pump();
        let mut chain = CommandRecordChain::new();
        chain.sync_save_budget(10);
        chain.push(ChainRecord::new(0x1f, payload, 0, false));
        let r = chain
            .step(&mut pump, 0, &local_0x1f_sender)
            .unwrap()
            .expect("截断批不报错");
        assert_eq!(r.consumed, 0);
        assert!(r.events.is_empty());
        assert_eq!(r.stop, None, "next_batch 未产批 → 泵未跑");
        assert_eq!(r.local_credit, 0);
        assert_eq!(chain.metering().round_count, 1, "回合计数仍推进");
        assert_eq!(chain.metering().fold_hash, 0);
        assert_eq!(chain.metering().local_turn_tail_fires, 0);
        assert_eq!(r.save_budget_after, 10);
    }

    // 4) 缺席子码 0x55：DefaultExit 计 1 字节消费（>0→mode 有效）。
    let mut pump = local_0x1f_idle_pump();
    let mut chain = CommandRecordChain::new();
    chain.sync_save_budget(10);
    chain.push(ChainRecord::new(
        0x1f,
        local_0x1f_batch(&[0x55]),
        0,
        false,
    ));
    let r = chain
        .step(&mut pump, 0, &local_0x1f_sender)
        .unwrap()
        .expect("步进");
    assert!(r.events.is_empty());
    assert_eq!(r.stop, Some(StreamStop::DefaultExit(0x55)));
    assert_eq!(r.consumed, 1, "缺席子码字节计入消费");
    assert_eq!(r.local_credit, 1);
    assert_eq!(chain.metering().local_turn_tail_fires, 1);
    assert_eq!(r.save_budget_after, 9);

    // 5) 首步消费 8B：fold 首步 = (0*7+8)>>3 = 1（多步递推式差异见任务记录）。
    let mut pump = local_0x1f_idle_pump();
    let mut chain = CommandRecordChain::new();
    chain.push(ChainRecord::new(
        0x1f,
        local_0x1f_batch(&[0x01, 0x02, 0x01, 0x02, 0x01, 0x02, 0x01, 0x02]),
        0,
        false,
    ));
    let r = chain
        .step(&mut pump, 0, &local_0x1f_sender)
        .unwrap()
        .expect("步进");
    assert_eq!(r.consumed, 8);
    assert_eq!(r.local_credit, 8);
    assert_eq!(chain.metering().fold_hash, 1);
    assert_eq!(chain.metering().local_turn_tail_fires, 1);
}

/// 预算耗尽（`[slot+0x2e0]` 归零→SaveComplete 站请求，参数=泵槽）与
/// 非本地槽域（信用不入 env+0x284、不推回合计数、不误扣 slot 0 预算草稿）。
#[test]
fn local_0x1f_budget_exhaustion_and_nonlocal_slot() {
    let mut pump = local_0x1f_idle_pump();
    let mut chain = CommandRecordChain::new();
    let stream2 = [0x01u8, 0x02];

    // 3→1 部分倒计数（消费 2B），不触发。
    chain.sync_save_budget(3);
    chain.push(ChainRecord::new(
        0x1f,
        local_0x1f_batch(&stream2),
        0,
        false,
    ));
    let r = chain
        .step(&mut pump, 0, &local_0x1f_sender)
        .unwrap()
        .expect("步进");
    assert_eq!(r.save_budget_after, 1);
    assert!(!r.save_complete_fired);
    assert!(chain.take_save_completions().is_empty());

    // 2→0 归零触发：FUN_6f30b460(pump_slot=0, 0)。
    chain.sync_save_budget(2);
    chain.push(ChainRecord::new(
        0x1f,
        local_0x1f_batch(&stream2),
        0,
        false,
    ));
    let r = chain
        .step(&mut pump, 0, &local_0x1f_sender)
        .unwrap()
        .expect("步进");
    assert_eq!(r.save_budget_after, 0);
    assert!(r.save_complete_fired);
    assert_eq!(chain.take_save_completions(), vec![0]);

    // 1→0 超冲：max(consumed,budget)−consumed = 0，不为负；站请求仍 slot 0。
    chain.sync_save_budget(1);
    chain.push(ChainRecord::new(
        0x1f,
        local_0x1f_batch(&stream2),
        0,
        false,
    ));
    let r = chain
        .step(&mut pump, 0, &local_0x1f_sender)
        .unwrap()
        .expect("步进");
    assert_eq!(r.save_budget_after, 0);
    assert!(r.save_complete_fired);
    assert_eq!(chain.take_save_completions(), vec![0]);

    // 本机槽 3 + 泵旗标 → 泵槽 3（非本地记录域）：消费只入槽 3 记录域，
    // 本机命令缓冲信用=0、回合数不动、本机回合收尾带照触发（3==本机槽）、
    // slot 0 预算草稿不被非零泵槽的预算字段误扣。
    chain.sync_save_budget(5);
    let before_credit0 = chain.metering().credit_of(0);
    let before_round = chain.metering().round_count;
    let stream8 = [0x01u8, 0x02, 0x01, 0x02, 0x01, 0x02, 0x01, 0x02];
    chain.push(ChainRecord::new(
        0x1f,
        local_0x1f_batch(&stream8),
        3,
        true,
    ));
    let r = chain
        .step(&mut pump, 3, &local_0x1f_sender)
        .unwrap()
        .expect("步进");
    assert_eq!(r.pump_slot, 3);
    assert_eq!(r.consumed, 8);
    assert!(!r.round_bumped);
    assert_eq!(r.local_credit, 0);
    assert_eq!(chain.metering().round_count, before_round);
    assert_eq!(chain.metering().credit_of(0), before_credit0);
    assert_eq!(chain.metering().credit_of(3), 8);
    assert_eq!(
        chain.metering().local_turn_tail_fires,
        4,
        "此前 3 步各 1 次 + 本步 1 次（槽 3==本机槽 3 且 mode 有效）"
    );
    assert_eq!(r.save_budget_after, 5, "非零泵槽预算域未建模，不扣 slot 0 草稿");
    assert!(!r.save_complete_fired);

    // 本机槽 1 + 泵旗标关（录像/装载形）→ 泵槽仍 0：信用入 env+0x284，
    // 回合推、折叠步进，但本机回合收尾带不触发（0!=1）。
    let mut pump = local_0x1f_idle_pump();
    let mut chain = CommandRecordChain::new();
    chain.push(ChainRecord::new(
        0x1f,
        local_0x1f_batch(&stream8),
        0,
        false,
    ));
    let r = chain
        .step(&mut pump, 1, &local_0x1f_sender)
        .unwrap()
        .expect("步进");
    assert_eq!(r.pump_slot, 0);
    assert!(r.round_bumped);
    assert_eq!(r.local_credit, 8);
    assert_eq!(chain.metering().round_count, 1);
    assert_eq!(chain.metering().credit_of(0), 8);
    assert_eq!(chain.metering().fold_hash, 1);
    assert_eq!(chain.metering().local_turn_tail_fires, 0, "泵槽 0 != 本机槽 1");
}

/// 记录车道端到端：信用来自 0x1f 记录消费字节（宿主无 `diag_credit`），
/// turn 预算累积/枯竭/续链恢复与 GameTick 的实测关系。
///
/// 夹具 `mk_chain` 的 `local_slot_0610=1`；本测用 `pump_flag=false` 的
/// 0x1f 记录（泵槽 0）——信用入 `env+0x284` 命令缓冲，泵槽 0 != 本机槽 1
/// 故回合收尾带不触发（逐槽域直测见 `local_0x1f_budget_exhaustion_and_nonlocal_slot`）。
#[test]
fn local_0x1f_record_credit_drives_turn_and_continuation() {
    let mut chain = mk_chain("credit_record_lane");
    let mut host = FullHost::default();
    assert!(host.diag_credit.is_none(), "无诊断信用钩");
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();

    // 帧1：1 条 0x1f 记录，命令流 32B（16×Pause/Unpause，发送者未映射→
    // Suppressed 但照计消费）→ 信用 32 ≥ 25：1 次补给、1 turn、3 GameTick。
    let stream32 = [0x01u8, 0x02].repeat(16);
    chain.push_command_record(ChainRecord::new(
        0x1f,
        local_0x1f_batch(&stream32),
        0,
        false,
    ));
    let rep = chain.frame(&mut host, 25).expect("帧1");
    assert!(rep.gate_open);
    assert_eq!(rep.top_up_grants, 1, "单记录 32B 一次补足");
    assert_eq!(rep.cause.game_ticks, 3, "1 turn × RATE_TABLE[0]=3");
    assert_eq!(host.game_ticks, 3);
    assert_eq!(chain.ticks().clock.game_ms_1c70, 15);
    assert_eq!(chain.ticks().clock.cmd_buffer_0284, 7, "32−25");
    assert_eq!(chain.ticks().record.cmd_buffer_0284, 7);
    assert_eq!(chain.ticks().clock.budget_2250, 0);
    assert_eq!(chain.command_chain().len(), 0);
    assert_eq!(chain.command_chain().metering().round_count, 1);
    assert_eq!(chain.command_chain().metering().credit_of(0), 32);
    assert_eq!(
        chain.command_chain().metering().local_turn_tail_fires,
        0,
        "mk_chain 本机槽=1，泵槽 0 != 本机槽 → 回合收尾带不触发"
    );
    assert_eq!(
        chain.command_chain().metering().fold_hash,
        4,
        "首步 (0*7+32)>>3 = 4"
    );

    // 帧2：无新记录（链空且无宿主钩）→ 预算 25 累积保留、缓冲 7<25 断环，
    // 无 GameTick；BufferDepleted 留痕。
    let rep = chain.frame(&mut host, 50).expect("帧2");
    assert_eq!(rep.top_up_grants, 0);
    assert_eq!(rep.cause.game_ticks, 0);
    assert_eq!(host.game_ticks, 3);
    assert_eq!(chain.ticks().clock.cmd_buffer_0284, 7);
    assert_eq!(chain.ticks().clock.budget_2250, 25, "预算不被无信用的 turn 消耗");
    assert_eq!(chain.ticks().clock.game_ms_1c70, 15);
    assert_eq!(
        chain
            .ticks()
            .journal()
            .iter()
            .filter(|e| matches!(e.op, JournalOp::BufferDepleted))
            .count(),
        1
    );
    assert_eq!(
        chain.command_chain().metering().fold_hash,
        4,
        "中间空帧：调用方跳过 fold_step 更新，仍为 (0*7+32)>>3=4"
    );

    // 帧3：续链恢复——迟到 0x1f 记录 43B 信用：缓冲 7+43=50，预算 25+25=50
    // → 两 turn 连跑（6 GameTick）；单次补给供两 turn。
    let mut stream43 = [0x01u8, 0x02].repeat(21);
    stream43.push(0x01);
    chain.push_command_record(ChainRecord::new(
        0x1f,
        local_0x1f_batch(&stream43),
        0,
        false,
    ));
    let rep = chain.frame(&mut host, 75).expect("帧3");
    assert_eq!(rep.top_up_grants, 1);
    assert_eq!(rep.cause.game_ticks, 6, "2 turn × 3");
    assert_eq!(host.game_ticks, 9);
    assert_eq!(chain.ticks().clock.game_ms_1c70, 45);
    assert_eq!(chain.ticks().clock.cmd_buffer_0284, 0, "50−2×25");
    assert_eq!(chain.ticks().clock.budget_2250, 0, "50−2×25");
    assert_eq!(chain.command_chain().len(), 0);
    assert_eq!(
        chain.command_chain().metering().round_count,
        2,
        "仅 0x1f 记录推回合计数"
    );
    assert_eq!(chain.command_chain().metering().credit_of(0), 75);
    assert_eq!(chain.command_chain().metering().local_turn_tail_fires, 0);
    assert_eq!(
        chain.command_chain().metering().fold_hash,
        8,
        "第二次消费 43B：(4*7+43)>>3=71>>3=8（旧式 28+(43>>3)=33）"
    );
}

/// 诊断车道与记录车道分离：空的记录链可回落宿主钩（ClientHost 形 25ms），
/// 链非空时先步记录、链空后才回落；诊断信用不写 0x1f 计量。
#[test]
fn diagnostic_host_credit_lane_is_distinct_from_record_credit() {
    let mut chain = mk_chain("credit_diag_lane");
    let mut host = FullHost {
        diag_credit: Some(25),
        ..FullHost::default()
    };
    open_gate(&mut chain, &mut host);
    chain.register_tick_handlers();

    // 空链：诊断钩 25ms 信用过 1 turn。
    let rep = chain.frame(&mut host, 25).expect("帧1");
    assert_eq!(rep.top_up_grants, 1);
    assert_eq!(rep.cause.game_ticks, 3);
    assert_eq!(chain.ticks().clock.cmd_buffer_0284, 0, "25−25");
    assert_eq!(chain.ticks().clock.budget_2250, 0);
    assert_eq!(chain.command_chain().metering().round_count, 0, "无记录过泵");
    assert_eq!(chain.command_chain().metering().credit_of(0), 0);
    assert_eq!(chain.command_chain().metering().fold_hash, 0);

    // 链非空：先消费记录 2B，再因链空回落诊断钩 25B；同一 turn。
    chain.push_command_record(ChainRecord::new(
        0x1f,
        local_0x1f_batch(&[0x01, 0x02]),
        0,
        false,
    ));
    let rep = chain.frame(&mut host, 50).expect("帧2");
    assert_eq!(rep.top_up_grants, 2, "记录 1 步 + 回落诊断 1 步");
    assert_eq!(rep.cause.game_ticks, 3);
    assert_eq!(chain.ticks().clock.cmd_buffer_0284, 2, "2+25−25");
    assert_eq!(chain.ticks().clock.budget_2250, 0);
    assert_eq!(chain.command_chain().metering().round_count, 1);
    assert_eq!(chain.command_chain().metering().credit_of(0), 2);
    assert_eq!(chain.command_chain().metering().local_turn_tail_fires, 0);
    let topups: Vec<(i32, i32)> = chain
        .ticks()
        .journal()
        .iter()
        .filter_map(|e| match e.op {
            JournalOp::BufferTopUp {
                credit,
                buffer_after,
            } => Some((credit, buffer_after)),
            _ => None,
        })
        .collect();
    assert_eq!(
        topups,
        vec![(25, 25), (2, 2), (25, 27)],
        "帧1=诊断 25；帧2=记录 2 → 链空回落诊断 25"
    );
}
