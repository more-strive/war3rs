//! CNetSession 游戏状态机——`CNetData::CNetSession::SetGameState`（FUN_6f312740）与
//! 九转移站可执行转录（E-0231 事实F；raw e0231j/k；PDB 串直名）。
//!
//! 对应原版步骤：per-player 会话记录（base+slot×0x304）的 GAME_STATE 域（记录+0x278）
//! 读写——世界时钟泵走时门（≥PLAYING）的唯一写方；暂停主通路
//! PLAYING→PAUSING→(turn 边界，时钟泵)→PAUSED；恢复/存档暂停/存档完成/加入/复位各站。
//!
//! 边界（勿越）：回调四站（加入×2/状态 3/开跑）所属 CNetEvent 类名与触发源已证
//! （E-0231 沿留闭环：跳表行四回调全名＋RTTI CNetEventGameReady·触发源=记录流
//! 0x1c GameReady 类键 0x4009007f）——0x1c 的原版唯一生产上游＝NetClient 全员
//! 装载链（E-0342 增补 D/R665：`6f859e60` 全员就绪→`6f850780`→EvtSched 槽 0x18
//! →`6f30b8c0`→`6f30b940(0x1c)`，非 `env+0x614` 流路）；本模块只转录站体，由调用方按事件接线；
//! FUN_6f30c230/FUN_6f306e60/FUN_6f3121c0 等体未消费=host 钩。不自驱。
//!
//! 落位：lib.rs 正式注册（2026-11-14 运行时班）；记录表持有/槽位选址=
//! crate::session_runtime，三者装配=crate::world_runtime。

/// 站体与数据锚。
#[allow(dead_code)] // 锚表=文档面（lib pub 域无警；保留=tests `#[path]` 双编译消费方零警）
pub mod va {
    /// `CNetData::CNetSession::SetGameState`（this=记录+8，写 [this+0x270]）。
    pub const FN_SET_GAME_STATE: u32 = 0x6f312740;
    /// 状态名表（PDB 串）。
    pub const FN_STATE_NAME: u32 = 0x6f30c390;
    /// 加入站（全写）/加入站（简）。
    pub const FN_JOIN_FULL: u32 = 0x6f3107d0;
    pub const FN_JOIN_MIN: u32 = 0x6f310870;
    /// 伪玩家站（→FAKED）。
    pub const FN_FAKE: u32 = 0x6f30d7a0;
    /// 状态 3 站（回调 kind==1：FUN_6f3121c0 后置 3）。
    pub const FN_EVENT_STATE3: u32 = 0x6f310990;
    /// **开跑站**（回调 kind==1 直置 PLAYING）。
    pub const FN_EVENT_PLAYING: u32 = 0x6f310900;
    /// 暂停站（→PAUSING）。
    pub const FN_PAUSE: u32 = 0x6f30d880;
    /// 恢复站（PAUSING/PAUSED→PLAYING）。
    pub const FN_UNPAUSE: u32 = 0x6f30d910;
    /// 存档暂停站（→PAUSING，置存档超时预算）。
    pub const FN_SAVE_PAUSE: u32 = 0x6f30ef30;
    /// 存档完成站（派发 CNetEventSaveComplete）。
    pub const FN_SAVE_COMPLETE: u32 = 0x6f30b460;
    /// 记录复位站（→NONE）。
    pub const FN_RESET: u32 = 0x6f311d30;
    /// `CNetEventSaveComplete::vftable` 事件键。
    pub const KEY_SAVE_COMPLETE: u32 = 0x40090096;
    /// 可暂停判定 FUN_6f30c230（体未消费）。
    pub const FN_CAN_PAUSE: u32 = 0x6f30c230;
    /// 网槽字节装填 FUN_6f306e60（E-0210 加入族回调装填方）。
    pub const FN_NET_SLOT: u32 = 0x6f306e60;
}

/// GAME_STATE 值（FUN_6f30c390 PDB 名；3 无专名）。
pub mod state {
    /// GAME_STATE_NONE。
    pub const NONE: i32 = 0;
    /// GAME_STATE_JOINED。
    pub const JOINED: i32 = 1;
    /// GAME_STATE_FAKED。
    pub const FAKED: i32 = 2;
    /// 状态 3（名表 default "GAME_STATE_UNKNOWN?"，无专名）。
    pub const STATE_3: i32 = 3;
    /// GAME_STATE_PLAYING（世界时钟泵走时门下界）。
    pub const PLAYING: i32 = 4;
    /// GAME_STATE_PAUSING（turn 边界由时钟泵推进为 PAUSED）。
    pub const PAUSING: i32 = 5;
    /// GAME_STATE_PAUSED。
    pub const PAUSED: i32 = 6;
}

/// 记录步长（玩家表 stride，E-0213 面三 canon）。
pub const RECORD_STRIDE: u32 = 0x304;
/// 存档暂停站写入的超时预算（ms）。
pub const SAVE_PAUSE_BUDGET_MS: i32 = 8000;
/// 暂停发起者空值。
pub const PAUSER_NONE: u8 = 0xff;
/// 加入描述符 dword 数（0x2e×4=0xb8 字节，记录+0x13c）。
pub const DESCRIPTOR_DWORDS: usize = 0x2e;

/// 状态名（FUN_6f30c390 转录）。
pub fn state_name(s: i32) -> &'static str {
    match s {
        state::NONE => "GAME_STATE_NONE",
        state::JOINED => "GAME_STATE_JOINED",
        state::FAKED => "GAME_STATE_FAKED",
        state::PLAYING => "GAME_STATE_PLAYING",
        state::PAUSING => "GAME_STATE_PAUSING",
        state::PAUSED => "GAME_STATE_PAUSED",
        _ => "GAME_STATE_UNKNOWN?",
    }
}

/// SetGameState 合法转移判定（目标←当前；FUN_6f312740 switch 转录）。
pub fn transition_allowed(cur: i32, target: i32) -> bool {
    if target == cur {
        return true;
    }
    match target {
        state::NONE => true,
        state::JOINED | state::FAKED => cur == state::NONE,
        state::STATE_3 => cur == state::JOINED,
        state::PLAYING => cur == state::STATE_3 || cur == state::PAUSING || cur == state::PAUSED,
        state::PAUSING => cur == state::PLAYING || cur == state::PAUSED,
        state::PAUSED => cur == state::PAUSING,
        _ => false,
    }
}

/// per-player 会话记录的状态机相关域（字段=语义，注=记录内偏移）。
#[derive(Debug, Clone, PartialEq)]
pub struct SessionRecord {
    /// [记录+0x278] GAME_STATE。
    pub state_0278: i32,
    /// [记录+0x27c] 复位前状态（FUN_6f311d30 保存）。
    pub prev_state_027c: i32,
    /// [记录+0x284] 本机命令缓冲（世界时钟泵消费域；复位清零）。
    pub cmd_buffer_0284: i32,
    /// [记录+0x288]（加入置 1）。
    pub joined_0288: i32,
    /// [记录+0x28c]（加入置 1）。
    pub flag_028c: i32,
    /// [记录+0x2dc] 网槽字节（FUN_6f306e60 装填；复位 0xff）。
    pub net_slot_02dc: u8,
    /// [记录+0x2dd] 暂停发起者字节（0xff=无）。
    pub pauser_02dd: u8,
    /// [记录+0x2e0] 存档超时预算（ms；非零挡恢复）。
    pub save_budget_02e0: i32,
    /// [记录+0x2e4] 存档完成后恢复旗。
    pub resume_after_save_02e4: i32,
    /// [记录+0x13c] 加入描述符（0x2e dword）。
    pub descriptor_013c: [u32; DESCRIPTOR_DWORDS],
    /// Length and bytes at +0x1f4/+0x1f6 (E-0342 K1/K2).
    pub setup_band: Vec<u8>,
}

impl Default for SessionRecord {
    fn default() -> Self {
        SessionRecord {
            state_0278: state::NONE,
            prev_state_027c: 0,
            cmd_buffer_0284: 0,
            joined_0288: 0,
            flag_028c: 0,
            net_slot_02dc: 0,
            pauser_02dd: 0,
            save_budget_02e0: 0,
            resume_after_save_02e4: 0,
            descriptor_013c: [0; DESCRIPTOR_DWORDS],
            setup_band: Vec::new(),
        }
    }
}

/// Session slot bytes can address the fill table or the plain player table.
pub fn session_player_sender(net_slot: u8) -> Option<u8> {
    let sender = crate::netcmd::decode_slot_byte(net_slot).unwrap_or(net_slot);
    (sender < crate::netcmd::SENDER_PLAYER_DOMAIN).then_some(sender)
}

impl SessionRecord {
    /// Local setup submit (6f30f280), after a successful GameCreate.
    pub fn submit_local_setup_band(&mut self, band: Vec<u8>) -> bool {
        if self.flag_028c == 0 || band.len() > 128 {
            return false;
        }
        self.setup_band = band;
        true
    }

    /// 6f30dac0: setup data is visible from the joined state onward.
    pub fn setup_band(&self) -> Option<&[u8]> {
        (self.state_0278 >= state::JOINED).then_some(self.setup_band.as_slice())
    }
}

/// 未消费体的 host 承载（默认空/常值）。
#[allow(unused_variables)]
pub trait SessionHost {
    /// FUN_6f30c230(who)!=0：发起者可暂停判定（返回对象非空）。
    fn can_pause(&mut self, who: u8) -> bool {
        false
    }
    /// 暂停计数 [发起者对象+0x38]+=1（暂停站 param_1!=0 时）。
    fn bump_pause_counter(&mut self, who: u8) {}
    /// FUN_6f306e60(a, b)：网槽字节。
    fn net_slot(&mut self, a: u8, b: u32) -> u8 {
        0
    }
    /// FUN_6f3121c0()：状态 3 站前置体。
    fn state3_prelude(&mut self) {}
    /// 存档暂停站尾：两指针数组元素 +0x40/+0x44 清零。
    fn clear_pending_arrays(&mut self) {}
    /// CNetEventSaveComplete（键 0x40090096）经 FUN_6f30ada0 派发。
    fn dispatch_save_complete(&mut self, slot: i32, param: u32, resumed: i32) {}
    /// SetGameState 拒绝支日志 FUN_6f3129f0（from/to 名）。
    fn reject_log(&mut self, from: i32, to: i32) {}
    /// 回调非 kind==1 支 FUN_6f8401c0([evt+0xec])。
    fn event_else(&mut self) {}
    /// 复位站尾 FUN_6f30c9d0(0)。
    fn reset_tail(&mut self) {}
}

/// `CNetSession::SetGameState`（FUN_6f312740）：合法则写入返 true，否则记日志返 false。
pub fn set_game_state(rec: &mut SessionRecord, host: &mut dyn SessionHost, target: i32) -> bool {
    let cur = rec.state_0278;
    if !transition_allowed(cur, target) {
        host.reject_log(cur, target);
        return false;
    }
    rec.state_0278 = target;
    true
}

/// 加入站 FUN_6f3107d0（`full`）/FUN_6f310870（`!full`）：回调 kind==1 时写描述符+网槽
/// 字节并置 JOINED；否则走 else 支。恒返 true（原版返 1）。
pub fn join(
    rec: &mut SessionRecord,
    host: &mut dyn SessionHost,
    event_kind: i32,
    full: bool,
    descriptor: &[u32; DESCRIPTOR_DWORDS],
    net_a: u8,
    net_b: u32,
) -> bool {
    join_with_net_slot(rec, host, event_kind, full, descriptor, |host| {
        host.net_slot(net_a, net_b)
    })
}

pub(crate) fn join_with_net_slot(
    rec: &mut SessionRecord,
    host: &mut dyn SessionHost,
    event_kind: i32,
    full: bool,
    descriptor: &[u32; DESCRIPTOR_DWORDS],
    net_slot: impl FnOnce(&mut dyn SessionHost) -> u8,
) -> bool {
    if event_kind == 1 {
        if full {
            rec.joined_0288 = 1;
            rec.flag_028c = 1;
        }
        rec.descriptor_013c = *descriptor;
        rec.net_slot_02dc = net_slot(host);
        set_game_state(rec, host, state::JOINED);
    } else {
        host.event_else();
    }
    true
}

/// 伪玩家站 FUN_6f30d7a0：状态==NONE 门→写域+置 FAKED 返 true；否则 false。
pub fn fake(
    rec: &mut SessionRecord,
    host: &mut dyn SessionHost,
    descriptor: &[u32; DESCRIPTOR_DWORDS],
    net_b: u32,
) -> bool {
    if rec.state_0278 != state::NONE {
        return false;
    }
    rec.joined_0288 = 1;
    rec.flag_028c = 1;
    rec.descriptor_013c = *descriptor;
    rec.net_slot_02dc = host.net_slot(1, net_b);
    set_game_state(rec, host, state::FAKED);
    true
}

/// 状态 3 站 FUN_6f310990：回调 kind==1→FUN_6f3121c0 后置 3。恒返 true。
pub fn on_event_state3(
    rec: &mut SessionRecord,
    host: &mut dyn SessionHost,
    event_kind: i32,
) -> bool {
    if event_kind == 1 {
        host.state3_prelude();
        set_game_state(rec, host, state::STATE_3);
    }
    true
}

/// **开跑站** FUN_6f310900：回调 kind==1→置 PLAYING（世界时钟泵走时门由此打开）。恒返 true。
///
/// 来源/误配契约（E-0342 增补 D）：0x1c 记录原版唯一上游＝NetClient 全员装载链
/// （`6f859e60`→`6f850780(1)`→EvtSched 槽 0x18→`6f30b8c0`→`6f30b940(0x1c)`），
/// 非 `env+0x614` 流路。kind!=1 不写状态；源态不在 {STATE_3,PAUSING,PAUSED}
/// 时 `set_game_state` 按转移表拒绝（state 不变，走时门不开）。
pub fn on_event_playing(
    rec: &mut SessionRecord,
    host: &mut dyn SessionHost,
    event_kind: i32,
) -> bool {
    if event_kind == 1 {
        set_game_state(rec, host, state::PLAYING);
    }
    true
}

/// 暂停站 FUN_6f30d880：状态∉{PAUSING,PAUSED}∧可暂停→置 PAUSING、记发起者；
/// `count`（原 param_1!=0）时暂停计数 +1。成功 true。
pub fn pause_request(
    rec: &mut SessionRecord,
    host: &mut dyn SessionHost,
    who: u8,
    count: bool,
) -> bool {
    let st = rec.state_0278;
    if st != state::PAUSING && st != state::PAUSED && host.can_pause(who) {
        set_game_state(rec, host, state::PAUSING);
        rec.pauser_02dd = who;
        if count {
            host.bump_pause_counter(who);
        }
        return true;
    }
    false
}

/// 恢复站 FUN_6f30d910：状态∈{PAUSING,PAUSED} 时——存档预算非零返 false（挡恢复）；
/// 否则置 PLAYING、发起者清 0xff。其余返 true。
pub fn unpause(rec: &mut SessionRecord, host: &mut dyn SessionHost) -> bool {
    let st = rec.state_0278;
    if st == state::PAUSING || st == state::PAUSED {
        if rec.save_budget_02e0 != 0 {
            return false;
        }
        set_game_state(rec, host, state::PLAYING);
        rec.pauser_02dd = PAUSER_NONE;
    }
    true
}

/// 存档暂停站 FUN_6f30ef30：可暂停→置 PAUSING、发起者、预算 8000ms、
/// 恢复旗=!(原已暂停)；返回「原已暂停」（1/0）。不可暂停返 0。
pub fn save_pause(rec: &mut SessionRecord, host: &mut dyn SessionHost, who: u8) -> i32 {
    if !host.can_pause(who) {
        return 0;
    }
    let st = rec.state_0278;
    let was_paused = i32::from(st == state::PAUSING || st == state::PAUSED);
    set_game_state(rec, host, state::PAUSING);
    rec.pauser_02dd = who;
    rec.save_budget_02e0 = SAVE_PAUSE_BUDGET_MS;
    rec.resume_after_save_02e4 = i32::from(was_paused == 0);
    host.clear_pending_arrays();
    was_paused
}

/// 存档完成站 FUN_6f30b460：恢复旗非零→置 PLAYING+发起者清 0xff；清预算/恢复旗；
/// 派发 CNetEventSaveComplete{slot,param,原恢复旗}。
pub fn save_complete(rec: &mut SessionRecord, host: &mut dyn SessionHost, slot: i32, param: u32) {
    let was = rec.resume_after_save_02e4;
    if was != 0 {
        set_game_state(rec, host, state::PLAYING);
        rec.pauser_02dd = PAUSER_NONE;
    }
    rec.save_budget_02e0 = 0;
    rec.resume_after_save_02e4 = 0;
    host.dispatch_save_complete(slot, param, was);
}

/// 记录复位站 FUN_6f311d30：存原状态→置 NONE→清域（描述符/缓冲/加入旗/存档域；
/// 网槽+发起者 u16=0xffff）。
pub fn reset(rec: &mut SessionRecord, host: &mut dyn SessionHost) {
    rec.descriptor_013c = [0; DESCRIPTOR_DWORDS];
    rec.setup_band.clear();
    rec.prev_state_027c = rec.state_0278;
    set_game_state(rec, host, state::NONE);
    rec.cmd_buffer_0284 = 0;
    rec.joined_0288 = 0;
    rec.flag_028c = 0;
    host.reset_tail();
    rec.net_slot_02dc = 0xff;
    rec.pauser_02dd = PAUSER_NONE;
    rec.save_budget_02e0 = 0;
    rec.resume_after_save_02e4 = 0;
}
