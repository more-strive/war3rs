//! E-0231 CNetSession 游戏状态机场景向量（FUN_6f312740+九转移站转录验收）。
//!
//! 消费证据：docs/evidence/e0231.md 事实F+认领块（刀3）；raw e0231j/e0231k。
//! 模块 `#[path]` 双编译（刀1/2 同配方）。

#[path = "../src/netsession.rs"]
mod netsession;

use netsession::{
    fake, join, on_event_playing, on_event_state3, pause_request, reset, save_complete, save_pause,
    set_game_state, state, state_name, transition_allowed, unpause, SessionHost, SessionRecord,
    DESCRIPTOR_DWORDS,
};

#[derive(Default)]
struct RecHost {
    rejects: Vec<(i32, i32)>,
    can_pause: bool,
    bumps: Vec<u8>,
    net_slots: Vec<(u8, u32)>,
    state3_preludes: usize,
    array_clears: usize,
    save_completes: Vec<(i32, u32, i32)>,
    else_branches: usize,
    reset_tails: usize,
}

impl SessionHost for RecHost {
    fn reject_log(&mut self, from: i32, to: i32) {
        self.rejects.push((from, to));
    }
    fn can_pause(&mut self, _who: u8) -> bool {
        self.can_pause
    }
    fn bump_pause_counter(&mut self, who: u8) {
        self.bumps.push(who);
    }
    fn net_slot(&mut self, a: u8, b: u32) -> u8 {
        self.net_slots.push((a, b));
        7
    }
    fn state3_prelude(&mut self) {
        self.state3_preludes += 1;
    }
    fn clear_pending_arrays(&mut self) {
        self.array_clears += 1;
    }
    fn dispatch_save_complete(&mut self, slot: i32, param: u32, resumed: i32) {
        self.save_completes.push((slot, param, resumed));
    }
    fn event_else(&mut self) {
        self.else_branches += 1;
    }
    fn reset_tail(&mut self) {
        self.reset_tails += 1;
    }
}

fn rec_in(s: i32) -> SessionRecord {
    SessionRecord {
        state_0278: s,
        ..Default::default()
    }
}

fn desc() -> [u32; DESCRIPTOR_DWORDS] {
    let mut d = [0u32; DESCRIPTOR_DWORDS];
    d[0] = 0xaabb_ccdd;
    d
}

/// T1 转移真值表（7×7+外域值）：FUN_6f312740 switch 全表。
#[test]
fn t1_transition_truth_table() {
    // target 0←任意
    for cur in 0..=7 {
        assert!(transition_allowed(cur, 0), "0<-{}", cur);
    }
    // 1/2←0（或自身）
    for t in [1, 2] {
        for cur in 0..=7 {
            assert_eq!(
                transition_allowed(cur, t),
                cur == 0 || cur == t,
                "{}<-{}",
                t,
                cur
            );
        }
    }
    // 3←1
    for cur in 0..=7 {
        assert_eq!(transition_allowed(cur, 3), cur == 1 || cur == 3);
    }
    // 4←{3,5,6}
    for cur in 0..=7 {
        assert_eq!(
            transition_allowed(cur, 4),
            matches!(cur, 3 | 4 | 5 | 6),
            "4<-{}",
            cur
        );
    }
    // 5←{4,6}
    for cur in 0..=7 {
        assert_eq!(transition_allowed(cur, 5), matches!(cur, 4 | 5 | 6));
    }
    // 6←5
    for cur in 0..=7 {
        assert_eq!(transition_allowed(cur, 6), cur == 5 || cur == 6);
    }
    // ≥7 仅自身
    for cur in 0..=7 {
        assert_eq!(transition_allowed(cur, 7), cur == 7);
    }
    assert!(!transition_allowed(4, -1));
    assert!(transition_allowed(-1, -1), "相等恒接受");
}

/// T2 set_game_state：接受写入/拒绝记日志不动。
#[test]
fn t2_set_game_state() {
    let mut r = rec_in(state::STATE_3);
    let mut h = RecHost::default();
    assert!(set_game_state(&mut r, &mut h, state::PLAYING));
    assert_eq!(r.state_0278, state::PLAYING);
    assert!(h.rejects.is_empty());

    assert!(!set_game_state(&mut r, &mut h, state::JOINED));
    assert_eq!(r.state_0278, state::PLAYING, "拒绝不动");
    assert_eq!(h.rejects, vec![(4, 1)]);
}

/// T3 加入站两形与 else 支。
#[test]
fn t3_join_sites() {
    let mut r = SessionRecord::default();
    let mut h = RecHost::default();
    assert!(join(&mut r, &mut h, 1, true, &desc(), 3, 0x42));
    assert_eq!(r.state_0278, state::JOINED);
    assert_eq!(r.joined_0288, 1);
    assert_eq!(r.flag_028c, 1);
    assert_eq!(r.descriptor_013c[0], 0xaabb_ccdd);
    assert_eq!(r.net_slot_02dc, 7);
    assert_eq!(h.net_slots, vec![(3, 0x42)]);

    // 简形：不写 joined 两旗。
    let mut r2 = SessionRecord::default();
    let mut h2 = RecHost::default();
    assert!(join(&mut r2, &mut h2, 1, false, &desc(), 0, 0));
    assert_eq!(r2.joined_0288, 0);
    assert_eq!(r2.flag_028c, 0);
    assert_eq!(r2.state_0278, state::JOINED);

    // kind!=1 → else 支，零状态变更。
    let mut r3 = SessionRecord::default();
    let mut h3 = RecHost::default();
    assert!(join(&mut r3, &mut h3, 2, true, &desc(), 0, 0));
    assert_eq!(r3.state_0278, state::NONE);
    assert_eq!(h3.else_branches, 1);
}

/// T4 伪玩家站：NONE 门。
#[test]
fn t4_fake_site() {
    let mut r = SessionRecord::default();
    let mut h = RecHost::default();
    assert!(fake(&mut r, &mut h, &desc(), 0x99));
    assert_eq!(r.state_0278, state::FAKED);
    assert_eq!(h.net_slots, vec![(1, 0x99)]);

    let mut r2 = rec_in(state::JOINED);
    let mut h2 = RecHost::default();
    assert!(!fake(&mut r2, &mut h2, &desc(), 0));
    assert_eq!(r2.state_0278, state::JOINED);
}

/// T5 状态 3 站与开跑站（3→PLAYING=时钟走时门打开）。
#[test]
fn t5_state3_and_playing_sites() {
    let mut r = rec_in(state::JOINED);
    let mut h = RecHost::default();
    assert!(on_event_state3(&mut r, &mut h, 1));
    assert_eq!(r.state_0278, state::STATE_3);
    assert_eq!(h.state3_preludes, 1);

    assert!(on_event_playing(&mut r, &mut h, 1));
    assert_eq!(r.state_0278, state::PLAYING, "开跑站");

    // kind!=1 零动作。
    let mut r2 = rec_in(state::STATE_3);
    let mut h2 = RecHost::default();
    assert!(on_event_playing(&mut r2, &mut h2, 2));
    assert_eq!(r2.state_0278, state::STATE_3);
    assert_eq!(h2.state3_preludes, 0);
}

/// T6 暂停站：门三面+发起者字节+计数。
#[test]
fn t6_pause_site() {
    let mut r = rec_in(state::PLAYING);
    let mut h = RecHost {
        can_pause: true,
        ..Default::default()
    };
    assert!(pause_request(&mut r, &mut h, 3, true));
    assert_eq!(r.state_0278, state::PAUSING);
    assert_eq!(r.pauser_02dd, 3);
    assert_eq!(h.bumps, vec![3]);

    // 已 PAUSED 拒。
    let mut r2 = rec_in(state::PAUSED);
    let mut h2 = RecHost {
        can_pause: true,
        ..Default::default()
    };
    assert!(!pause_request(&mut r2, &mut h2, 1, false));
    // 不可暂停拒。
    let mut r3 = rec_in(state::PLAYING);
    let mut h3 = RecHost::default();
    assert!(!pause_request(&mut r3, &mut h3, 1, false));
}

/// T7 恢复站：存档预算挡恢复；PAUSING/PAUSED→PLAYING+发起者清。
#[test]
fn t7_unpause_site() {
    let mut r = SessionRecord {
        state_0278: state::PAUSED,
        pauser_02dd: 2,
        ..Default::default()
    };
    let mut h = RecHost::default();
    assert!(unpause(&mut r, &mut h));
    assert_eq!(r.state_0278, state::PLAYING);
    assert_eq!(r.pauser_02dd, 0xff);

    let mut r2 = SessionRecord {
        state_0278: state::PAUSING,
        save_budget_02e0: 8000,
        ..Default::default()
    };
    let mut h2 = RecHost::default();
    assert!(!unpause(&mut r2, &mut h2), "存档挂起挡恢复");
    assert_eq!(r2.state_0278, state::PAUSING);

    // 非 5/6：真值且零动作。
    let mut r3 = rec_in(state::PLAYING);
    let mut h3 = RecHost::default();
    assert!(unpause(&mut r3, &mut h3));
    assert_eq!(r3.state_0278, state::PLAYING);
}

/// T8 存档暂停站：was_paused 返回值/预算/恢复旗/数组清钩。
#[test]
fn t8_save_pause_site() {
    let mut r = rec_in(state::PLAYING);
    let mut h = RecHost {
        can_pause: true,
        ..Default::default()
    };
    assert_eq!(save_pause(&mut r, &mut h, 5), 0, "原未暂停");
    assert_eq!(r.state_0278, state::PAUSING);
    assert_eq!(r.pauser_02dd, 5);
    assert_eq!(r.save_budget_02e0, 8000);
    assert_eq!(r.resume_after_save_02e4, 1);
    assert_eq!(h.array_clears, 1);

    // 已暂停再存档：返回 1、恢复旗 0。
    let mut r2 = rec_in(state::PAUSED);
    let mut h2 = RecHost {
        can_pause: true,
        ..Default::default()
    };
    assert_eq!(save_pause(&mut r2, &mut h2, 1), 1);
    assert_eq!(r2.resume_after_save_02e4, 0);

    // 不可暂停返 0 零动作。
    let mut r3 = rec_in(state::PLAYING);
    let mut h3 = RecHost::default();
    assert_eq!(save_pause(&mut r3, &mut h3, 1), 0);
    assert_eq!(r3.state_0278, state::PLAYING);
}

/// T9 存档完成站：恢复旗两形+事件派发（键 0x40090096 族）。
#[test]
fn t9_save_complete_site() {
    let mut r = SessionRecord {
        state_0278: state::PAUSING,
        save_budget_02e0: 8000,
        resume_after_save_02e4: 1,
        ..Default::default()
    };
    let mut h = RecHost::default();
    save_complete(&mut r, &mut h, 2, 0xab);
    assert_eq!(r.state_0278, state::PLAYING);
    assert_eq!(r.pauser_02dd, 0xff);
    assert_eq!(r.save_budget_02e0, 0);
    assert_eq!(r.resume_after_save_02e4, 0);
    assert_eq!(h.save_completes, vec![(2, 0xab, 1)]);

    // 恢复旗 0：状态不动，仅清域+派发。
    let mut r2 = SessionRecord {
        state_0278: state::PAUSED,
        save_budget_02e0: 100,
        ..Default::default()
    };
    let mut h2 = RecHost::default();
    save_complete(&mut r2, &mut h2, 0, 0);
    assert_eq!(r2.state_0278, state::PAUSED);
    assert_eq!(h2.save_completes, vec![(0, 0, 0)]);
    assert_eq!(netsession::va::KEY_SAVE_COMPLETE, 0x40090096);
}

/// T10 复位站：存原状态+清域+槽/发起者 0xff。
#[test]
fn t10_reset_site() {
    let mut r = SessionRecord {
        state_0278: state::PLAYING,
        cmd_buffer_0284: 75,
        joined_0288: 1,
        flag_028c: 1,
        net_slot_02dc: 3,
        pauser_02dd: 2,
        save_budget_02e0: 8000,
        resume_after_save_02e4: 1,
        descriptor_013c: desc(),
        ..Default::default()
    };
    let mut h = RecHost::default();
    reset(&mut r, &mut h);
    assert_eq!(r.prev_state_027c, state::PLAYING);
    assert_eq!(r.state_0278, state::NONE);
    assert_eq!(r.cmd_buffer_0284, 0);
    assert_eq!(r.joined_0288, 0);
    assert_eq!(r.flag_028c, 0);
    assert_eq!(r.descriptor_013c, [0; DESCRIPTOR_DWORDS]);
    assert_eq!(r.net_slot_02dc, 0xff);
    assert_eq!(r.pauser_02dd, 0xff);
    assert_eq!(r.save_budget_02e0, 0);
    assert_eq!(r.resume_after_save_02e4, 0);
    assert_eq!(h.reset_tails, 1);
}

/// T11 状态名表（PDB 串；3 与外域=default）。
#[test]
fn t11_state_names() {
    assert_eq!(state_name(0), "GAME_STATE_NONE");
    assert_eq!(state_name(1), "GAME_STATE_JOINED");
    assert_eq!(state_name(2), "GAME_STATE_FAKED");
    assert_eq!(state_name(3), "GAME_STATE_UNKNOWN?");
    assert_eq!(state_name(4), "GAME_STATE_PLAYING");
    assert_eq!(state_name(5), "GAME_STATE_PAUSING");
    assert_eq!(state_name(6), "GAME_STATE_PAUSED");
    assert_eq!(state_name(7), "GAME_STATE_UNKNOWN?");
    assert_eq!(netsession::RECORD_STRIDE, 0x304);
    assert_eq!(netsession::va::FN_SET_GAME_STATE, 0x6f312740);
    assert_eq!(netsession::va::FN_EVENT_PLAYING, 0x6f310900);
    assert_eq!(netsession::va::FN_PAUSE, 0x6f30d880);
    assert_eq!(netsession::va::FN_UNPAUSE, 0x6f30d910);
}
