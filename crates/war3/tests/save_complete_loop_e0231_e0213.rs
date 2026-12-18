//! 保存→完成→恢复→退出 纵向 headless 闭环（2026-11-16 命令泵窗口刀；纯消费
//! 零新取证）。真实地图 Booty Bay headless 全链：
//!
//! ```text
//! 开门（F3 三站显式）→ Return 激活链（press→release→click）→ 出站 0xa0001
//!   → 泵 fire 0x01 → 观察者 → 暂停站 PAUSING → turn 尾 PAUSED
//!   → Return 恢复（切换钮反向）→ 0xa0002 → 恢复站 PLAYING
//!   → Save 命令 0x06 直装供给 → Save 观察者臂 FUN_6f251820 → 存档暂停站
//!   FUN_6f30ef30（PAUSING+预算 8000+恢复旗）
//!   → 预算帧倒计数（FUN_6f310c80 预算支 budget'=max(c,b)−c）
//!   → 归零 → FUN_6f30b460 SaveComplete 站（恢复旗→PLAYING+
//!   CNetEventSaveComplete 0x40090096 派发）
//!   → ExitToMenu 离场三段 → Exited
//! ```
//!
//! 证据（全部在库）：E-0231 事实 raw e2219f（信用写入站预算支逐行）+事实F
//! （站体/状态名）+事实D（turn/信用）+事实L（观察者→站解禁）；E-0213 面②
//! （暂停命令对/切换钮翻转/+0x2e0 预算域）；E-0210（70 码表/泵门/e460 惰门
//! 带）；E-0174（输入激活链）；E-0177/E-0126/E-0213②（ExitToMenu 离场三段）；
//! E-0219 定谳①②（帧/批文法——直装供给路）。
//!
//! 边界（勿越）：世界模拟本体/JASS tick=Pending 不空转；预算支的预算目标=
//! 产品站约定 slot 0（引擎 [env+0x610] 槽位记录对合注记在 chain.rs）；Save
//! 命令供给=直装路（E-0231 事实H 供给三路通用化面——UI Save 按钮的入站路
//! 面归 glue 域）；真机对拍=TR-HARNESS（K4）。

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use war3::frame_driver::{FrameDriver, FrameInput, OutboxFlushSpec};
use war3::game_input::source::SourcedInput;
use war3::game_input::{KeyKind, Outcome, ACTIVATE_GATE_OPEN};
use war3::game_session::{CommandResult, LoadPolicy, SessionCommand, StartOutcome};
use war3::netcmd::{ChainRecord, DispatchEvent, SendGateReadings};
use war3::netsession::{state, DESCRIPTOR_DWORDS};
use war3::tick_runtime::{JournalOp, WorldTickHost};
use war3::world_entry::{ChainPhase, WorldEntryChain};
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// war3.mpq 档内 (2)BootyBay.w3m 提取到临时盘（entry_cmdqueue 同法；序号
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
    let tmp = std::env::temp_dir().join(format!("save_loop_booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

/// 循环宿主：worldstart 全门放行 + 有限信用（枯竭=断环——tick_runtime 档头
/// 纪律）+ Save 臂门读数开 + SaveComplete 派发记账（CNetEventSaveComplete
/// 0x40090096 的宿主侧审计锚）。
struct LoopHost {
    credit_grants: u32,
    game_ticks: usize,
    save_completes: Vec<(i32, u32, i32)>,
    /// 观察槽发起者字节读数（FUN_6f30df40=[slot+0x2dd]——暂停站写入域的
    /// 宿主侧镜像；默认 -1=无发起者。恢复支要求非 -1，FullHost 同口径）。
    pauser_02dd: i8,
}

impl LoopHost {
    fn new(credit_grants: u32) -> Self {
        LoopHost {
            credit_grants,
            game_ticks: 0,
            save_completes: Vec::new(),
            pauser_02dd: -1,
        }
    }
}

impl WorldStartHost for LoopHost {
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

impl WorldTickHost for LoopHost {
    fn command_chain_step(&mut self) -> Option<i32> {
        // 有限信用：每步 25ms；枯竭=缓冲断环（PAUSED/存档期不无限回充）。
        if self.credit_grants == 0 {
            return None;
        }
        self.credit_grants -= 1;
        Some(25)
    }
    fn can_pause(&mut self, _who: u8) -> bool {
        true
    }
    fn observer_pauser_02dd(&mut self) -> i8 {
        self.pauser_02dd
    }
    fn cgameui_present(&mut self) -> bool {
        true
    }
    fn command_pump(&mut self, _event: war3::worldclock::ClockEvent) {
        self.game_ticks += 1;
    }
    fn save_arm_gate(&mut self) -> bool {
        true
    }
    fn dispatch_save_complete(&mut self, slot: i32, param: u32, resumed: i32) {
        self.save_completes.push((slot, param, resumed));
    }
}

fn mk_driver(tag: &str, credit: u32) -> FrameDriver<LoopHost> {
    let tmp = booty_path(tag);
    let out = war3::game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    let session = match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    };
    FrameDriver::new(
        WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1),
        LoopHost::new(credit),
    )
}

/// 开门链（entry_cmdqueue 同形）：begin_world 全门放行 → F3 合法序（站体
/// 显式注入——触发源已闭合=记录流 0x1c GameReady（类键 0x4009007f·E-0231 沿留闭环））。
fn open_gate(driver: &mut FrameDriver<LoopHost>) {
    driver
        .act(|chain, host| chain.begin_world(host, true, 0xaa, 0xbb))
        .expect("全门放行过终门");
    let ok = driver.act(|chain, host| {
        let desc = [0u32; DESCRIPTOR_DWORDS];
        chain
            .net_join(host, 0, 1, true, &desc, 1, 7)
            .is_ok_and(|_| {
                chain
                    .net_event_state3(host, 0, 1)
                    .is_ok_and(|_| chain.net_event_playing(host, 0, 1).is_ok())
            })
    });
    assert!(ok, "F3 三站拒绝");
    assert_eq!(driver.chain().world().session_gate_state(), state::PLAYING);
    // 批头键→发送者注册（FUN_6f30c590 机制未证=调用方解析——flush 前注册）。
    driver.act(|chain, _| chain.set_command_sender(0x42, 0));
}

/// Return 键 tap 一帧（press+release 同帧采集；激活门开）。
fn return_tap(driver: &mut FrameDriver<LoopHost>, ts: i32) {
    let input = FrameInput::tick(ts).with_inputs(vec![
        SourcedInput::win32_key(0x0d, KeyKind::Press, ACTIVATE_GATE_OPEN),
        SourcedInput::win32_key(0x0d, KeyKind::Release, ACTIVATE_GATE_OPEN),
    ]);
    driver.push_frame(input);
}

/// 泵最近一条命令记录的 outcome（激活链产物读数）。
fn last_pump_outcome(driver: &FrameDriver<LoopHost>) -> Outcome {
    driver
        .chain()
        .input_bus()
        .records()
        .last()
        .expect("泵记录非空")
        .outcome
        .clone()
}

/// flush 装配帧（0x1f 帧文法；pump_flag=false=泵槽 0——直装路同形）。
fn flush_frame(driver: &mut FrameDriver<LoopHost>, ts: i32) {
    let input = FrameInput::tick(ts).with_outbox_flush(OutboxFlushSpec {
        frame: 0x1f,
        sender_key: 0x42,
        sender: 0,
        pump_flag: false,
    });
    driver.push_frame(input);
}

/// 空帧（仅时间戳；信用=宿主钩有限档）。
fn idle_frame(driver: &mut FrameDriver<LoopHost>, ts: i32) {
    driver.push_frame(FrameInput::tick(ts));
}

/// 预算倒计数供给记录（E-0219 定谳①②直装路）：0x1f 帧单批，命令流=
/// `events×[0x6b][dword 0]`（SyncStoreInt=WhenIdle 惰门带、观察者收集族
/// {0x01,0x02,0x06} 外——fire 即消化零站噪声）；每事件消费 1+4=5 字节。
fn bulk_record(sender_key: u8, events: usize) -> ChainRecord {
    let mut cmds = Vec::with_capacity(events * 5);
    for _ in 0..events {
        cmds.push(0x6b);
        cmds.extend_from_slice(&0u32.to_le_bytes());
    }
    let mut payload = vec![sender_key];
    payload.extend_from_slice(&(cmds.len() as u16).to_le_bytes());
    payload.extend_from_slice(&cmds);
    ChainRecord::new(0x1f, payload, 0, false)
}

/// 每消费字节数→预算余值（引擎式 max 对减的测试面镜像：max(c,b)−c）。
fn budget_after(budget: i32, consumed: usize) -> i32 {
    if consumed as i32 >= budget {
        0
    } else {
        budget - consumed as i32
    }
}

/// 全链主线（真图 Booty Bay）：返回确定性审计摘要行 + 终态 driver。
fn run_full_loop(tag: &str) -> (Vec<String>, FrameDriver<LoopHost>) {
    let mut driver = mk_driver(tag, 10_000);
    open_gate(&mut driver);

    // ── ①输入→命令→世界帧：Return 激活 → Pause 出站 → 暂停站 ──────────
    return_tap(&mut driver, 0);
    assert!(
        matches!(last_pump_outcome(&driver), Outcome::ToggleSubmitted { .. }),
        "Return 激活应 ToggleSubmitted，得 {:?}",
        last_pump_outcome(&driver)
    );
    // 出站镜像：0xa0001（E-0213 面②命令对；零载荷族）。
    let entries = driver
        .chain_mut()
        .input_bus_mut()
        .outbox()
        .entries()
        .to_vec();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].code, 0x000a_0001);
    // 装配环回帧：flush 0x1f → 泵 fire → 暂停站 PAUSING（帧尾路由）。
    flush_frame(&mut driver, 25);
    assert!(matches!(
        driver
            .chain()
            .command_chain()
            .journal()
            .last()
            .expect("步进报告")
            .events
            .first(),
        Some(DispatchEvent::Fired(d)) if d.subcode == 0x01
    ));
    assert_eq!(
        driver.chain().world().session_gate_state(),
        state::PAUSING,
        "fire 0x01→观察者→暂停站（事实L 解禁）"
    );
    // turn 尾：PAUSING→PAUSED（继续供帧；信用=宿主钩有限档）。
    let mut reached_paused = driver.chain().world().session_gate_state() == state::PAUSED;
    let mut ts = 50i32;
    while !reached_paused && ts <= 150 {
        idle_frame(&mut driver, ts);
        reached_paused = driver.chain().world().session_gate_state() == state::PAUSED;
        ts += 25;
    }
    assert!(
        reached_paused,
        "turn 尾未到 PAUSED（GAME_STATE={:?}）",
        driver.chain().world().session_gate_state()
    );

    // ── ②恢复腿：Return 反向 → Unpause → PLAYING ─────────────────────
    // 发起者字节读数=暂停站写入域镜像（恢复支要求非 -1——FullHost 同口径）。
    assert_eq!(driver.chain().world().session.records[0].pauser_02dd, 0);
    driver.host_mut().pauser_02dd = 0;
    return_tap(&mut driver, ts);
    let entries = driver
        .chain_mut()
        .input_bus_mut()
        .outbox()
        .entries()
        .to_vec();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].code, 0x000a_0002, "切换钮反向=Unpause");
    flush_frame(&mut driver, ts + 25);
    ts += 50;
    driver.host_mut().pauser_02dd = -1;
    assert_eq!(
        driver.chain().world().session_gate_state(),
        state::PLAYING,
        "恢复站 6→4"
    );

    // ── ③保存腿：Save 命令 0x06 直装 → Save 臂 → 存档暂停站+预算 8000 ──
    driver.act(|chain, _| {
        let mut payload = vec![0x42u8, 1, 0];
        payload.push(0x06);
        chain.push_command_record(ChainRecord::new(0x1f, payload, 0, false));
    });
    idle_frame(&mut driver, ts);
    ts += 25;
    let rec = driver.chain().world().session.records[0].clone();
    assert_eq!(rec.state_0278, state::PAUSING, "存档暂停站→PAUSING");
    assert_eq!(
        rec.save_budget_02e0, 8000,
        "存档超时预算 8000（E-0231 事实F）"
    );
    assert_eq!(rec.resume_after_save_02e4, 1, "原未暂停→恢复旗=1");
    assert_eq!(
        driver.chain().world().game.timer_03e8,
        0,
        "FUN_6f266b00 [game+0x3e8]=0 真写"
    );

    // ── ④预算支倒计数：部分倒计数帧（每帧 -500）→ 归零帧 → SaveComplete ──
    // 每帧一条 0x1f 记录消费 500 字节（100 事件×5B）；预算草稿逐帧写回
    // 持久源（帧内草稿跨帧保持=world_entry 帧尾写回面）。布防帧预算支未跑
    // （帧头草稿同步先于臂布防）——倒计数自下一帧起。
    let mut budget = 8000i32;
    let mut exhausted = false;
    for k in 0..24 {
        driver.act(|chain, _| chain.push_command_record(bulk_record(0x42, 100)));
        idle_frame(&mut driver, ts);
        ts += 25;
        let step = driver
            .chain()
            .command_chain()
            .journal()
            .last()
            .expect("步进报告")
            .clone();
        let new_budget = budget_after(budget, 500);
        assert_eq!(step.save_budget_after, new_budget, "第{k}帧预算支倒计数");
        assert_eq!(
            step.save_complete_fired,
            new_budget == 0,
            "归零当帧才触发站请求"
        );
        assert_eq!(
            driver.chain().world().session.records[0].save_budget_02e0,
            new_budget,
            "草稿写回持久源（跨帧保持）"
        );
        if new_budget == 0 {
            // 归零帧：站已在同帧帧尾路由（恢复旗非零→PLAYING）。
            assert_eq!(
                driver.chain().world().session_gate_state(),
                state::PLAYING,
                "SaveComplete 站：恢复旗非零→PLAYING"
            );
            exhausted = true;
            break;
        }
        let gs = driver.chain().world().session_gate_state();
        assert!(
            gs == state::PAUSING || gs == state::PAUSED,
            "预算期内保持暂停带，得 {gs}"
        );
        budget = new_budget;
    }
    assert!(exhausted, "预算未在供给窗内归零");
    assert_eq!(
        driver.chain().world().session_gate_state(),
        state::PLAYING,
        "SaveComplete 站：恢复旗非零→PLAYING"
    );
    assert_eq!(
        driver.chain().world().session.records[0].save_budget_02e0,
        0,
        "站清预算"
    );
    assert_eq!(
        driver.chain().world().session.records[0].resume_after_save_02e4,
        0,
        "站清恢复旗"
    );
    // CNetEventSaveComplete 派发（宿主钩记账；E-0231 事实F 键 0x40090096）。
    assert_eq!(
        driver.host().save_completes,
        vec![(0, 0, 1)],
        "派发 (slot,param,原恢复旗)"
    );
    // journal：SaveCompleteStation 边（恰一条；状态域投影到 PLAYING=4）。
    let station: Vec<&war3::tick_runtime::JournalEntry> = driver
        .chain()
        .ticks()
        .journal()
        .iter()
        .filter(|e| matches!(e.op, JournalOp::SaveCompleteStation { .. }))
        .collect();
    assert_eq!(station.len(), 1, "恰一条 SaveCompleteStation 落档");

    // ── ⑤恢复后继续走帧（世界帧不重复不丢失——暂停/存档两段后照常） ──
    let frames_before = driver.frames();
    idle_frame(&mut driver, ts);
    assert_eq!(driver.frames(), frames_before + 1);
    assert_eq!(
        driver.chain().world().session_gate_state(),
        state::PLAYING,
        "恢复后照常走帧"
    );
    ts += 25;

    // ── ⑥退出腿：ExitToMenu → 离场三段 → Exited ─────────────────────
    match driver
        .chain_mut()
        .session_mut()
        .submit(SessionCommand::ExitToMenu)
    {
        CommandResult::Exited(steps) => assert_eq!(steps.len(), 3, "离场三段"),
        other => panic!("ExitToMenu 应 Exited，得 {other:?}"),
    }
    idle_frame(&mut driver, ts);
    assert_eq!(
        driver.chain().chain_phase(),
        ChainPhase::Exited,
        "退出后世界帧拒绝（SessionExited 落档）"
    );
    assert!(
        driver.reports().last().expect("尾帧报告").blocked.is_some(),
        "退出帧照常落档（blocked 面）"
    );

    // ── 审计摘要行（确定性输出；双跑对比锚） ─────────────────────────
    let mut lines = Vec::new();
    for r in driver.reports() {
        lines.push(format!(
            "frame={} ts={} phase={:?}->{:?} gs={} ms={} blocked={:?}",
            r.frame,
            r.ts_ms,
            r.chain_phase_before,
            r.chain_phase_after,
            r.game_state,
            r.game_ms,
            r.blocked.is_some()
        ));
    }
    for s in driver.chain().command_chain().journal() {
        lines.push(format!(
            "chain frame={:#x} consumed={} budget_after={} fired={}",
            s.frame, s.consumed, s.save_budget_after, s.save_complete_fired
        ));
    }
    for e in driver.chain().ticks().journal() {
        lines.push(format!("{e:?}"));
    }
    for (slot, param, resumed) in &driver.host().save_completes {
        lines.push(format!(
            "save_complete slot={slot} param={param} resumed={resumed}"
        ));
    }
    (lines, driver)
}

/// 全链纵向：输入→命令→世界帧→暂停→恢复→存档→完成→退出（真图 headless）。
#[test]
fn save_complete_loop_full_chain() {
    let (lines, driver) = run_full_loop("full");
    // 关键审计行存在性（机械锚；逐值断言已在上文各腿）。
    assert!(lines.iter().any(|l| l.contains("fired=true")));
    assert!(lines
        .iter()
        .any(|l| l.contains("SaveCompleteStation") && l.contains("state_after: 4")));
    assert!(driver.frames() > 0);
    // 全链终局：Exited（世界域拒绝+会话离场簿记两域分立）。
    assert_eq!(driver.chain().chain_phase(), ChainPhase::Exited);
}

/// 双跑同摘要（确定性闭环）：同参两跑逐行等值——无墙钟/无宿主随机源。
#[test]
fn save_complete_loop_double_run_same_digest() {
    let (a, _) = run_full_loop("runA");
    let (b, _) = run_full_loop("runB");
    assert_eq!(a, b, "双跑摘要逐行等值（确定性闭环）");
}

/// 输入面回归读数（SendGateReadings 开门对合——环路面单一源）。
#[test]
fn send_gate_readings_open_matches_playing() {
    assert_eq!(SendGateReadings::OPEN.state_record, state::PLAYING as u32);
}
