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
use war3::netcmd::{DispatchEvent, GateEnv, SendGateReadings, SuppressReason};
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
}

impl Default for FullHost {
    fn default() -> Self {
        FullHost {
            game_ticks: 0,
            pauser_02dd: -1,
            save_gate: false,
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
