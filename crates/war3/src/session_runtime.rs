//! 会话运行时——CNetSession 玩家记录表的正式持有者（E-0231 事实F 运行时化，
//! 2026-11-14 运行时班；站体语义单一源=`crate::netsession`，本模块只做槽位选址）。
//!
//! 证据与别名关系（raw e0231j/e0231k 汇编级逐站核实）：
//! - 九转移站（FUN_6f312740 的全部 caller）均以 `base = *(*(FUN_6f04efb0()+0x10)+8)`
//!   （=env/状态对象，E-0231 事实C 同链）为表基址，`记录 = base + slot*0x304`——
//!   **记录表基址与 env 是同一对象**，slot 0 记录即 env 前 0x304 字节：世界时钟泵
//!   的走时门 `[env+0x278]` 与命令缓冲 `[env+0x284]` 就是 slot 0 记录的
//!   +0x278/+0x284（[`crate::world_runtime`] 按此在 advance 前后同步别名域）。
//! - 本机槽 `[env+0x610]`（「在局模式==1」vs「本机玩家槽」两读法张力=E-0231
//!   未决⑧）由本运行时承载；时钟泵三处消费它：自适应速度门（==0，asm
//!   0x6f30ffa6）、PAUSED 回充门（==1，asm 0x6f31015b）、终局冲刷门输入
//!   （`[env+[env+0x610]*0x304+0x278]`，asm 0x6f30ff3a——[`SessionRuntime::local_state`]）。
//!
//! 边界（勿越）：玩家表长度静态未证——由构造方显式给定，不内置上限；回调四站
//! （加入×2/状态 3/开跑）触发源已证=记录流 0x1c GameReady（类键 0x4009007f·
//! E-0231 沿留闭环）——由调用方按事件接线，本模块不自驱；env 缺席支
//! （站体 `base==0` 返 0）=运行时对象不在场，不在本
//! 对象建模；`[env+0x610]` 写方未证——`local_slot_0610` 为公开域由持有方/测试
//! 显式给值，不设暗示写方的 setter。

use std::num::NonZeroUsize;

use crate::netsession::{self, SessionHost, SessionRecord, DESCRIPTOR_DWORDS};

/// 槽位不在表内（站体选址失败；原版按 `slot*0x304` 裸寻址，表长未证=调用方给定）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotAccessError {
    /// 请求槽位。
    pub slot: usize,
    /// 表长。
    pub slots: usize,
}

/// CNetSession 玩家记录表 + 本机槽（[env+0x610]）。
#[derive(Debug, Clone, PartialEq)]
pub struct SessionRuntime {
    /// 记录表（index=slot；slot 0 与 env 前 0x304 字节同体，见档头）。
    pub records: Vec<SessionRecord>,
    /// [env+0x610]（本机槽/在局模式两读法，E-0231 未决⑧；写方未证）。
    pub local_slot_0610: i32,
}

impl SessionRuntime {
    /// 建表（`slots`≥1——slot 0 恒在，env 同体记录）；初值=CRT 零初值
    /// （GAME_STATE_NONE 等）。
    pub fn new(slots: NonZeroUsize, local_slot_0610: i32) -> Self {
        SessionRuntime {
            records: vec![SessionRecord::default(); slots.get()],
            local_slot_0610,
        }
    }

    /// 表长。
    pub fn slots(&self) -> usize {
        self.records.len()
    }

    /// 槽位记录（只读）。
    pub fn record(&self, slot: usize) -> Result<&SessionRecord, SlotAccessError> {
        self.records.get(slot).ok_or(SlotAccessError {
            slot,
            slots: self.records.len(),
        })
    }

    /// 槽位记录（可写）。
    pub fn record_mut(&mut self, slot: usize) -> Result<&mut SessionRecord, SlotAccessError> {
        let slots = self.records.len();
        self.records
            .get_mut(slot)
            .ok_or(SlotAccessError { slot, slots })
    }

    /// 走时门输入 `[env+0x278]`＝slot 0 记录 GAME_STATE（时钟泵 asm 0x6f30ff55）。
    pub fn gate_state(&self) -> i32 {
        self.records[0].state_0278
    }

    /// 本机槽（[env+0x610] 在表内的映射；负值/越界→None）。
    pub fn local_slot(&self) -> Option<usize> {
        usize::try_from(self.local_slot_0610)
            .ok()
            .filter(|&s| s < self.records.len())
    }

    /// 终局冲刷门输入 `[env+[env+0x610]*0x304+0x278]`＝本机槽记录 GAME_STATE
    /// （asm 0x6f30ff3a）；槽不在表内→None（调用方回退自身钩）。
    pub fn local_state(&self) -> Option<i32> {
        self.local_slot().map(|s| self.records[s].state_0278)
    }

    // ===== 九转移站的槽位选址包装（站体=crate::netsession 单一源） =====

    /// `CNetSession::SetGameState`（FUN_6f312740）。
    pub fn set_game_state(
        &mut self,
        host: &mut dyn SessionHost,
        slot: usize,
        target: i32,
    ) -> Result<bool, SlotAccessError> {
        let rec = self.record_mut(slot)?;
        Ok(netsession::set_game_state(rec, host, target))
    }

    /// 加入站（FUN_6f3107d0 `full`/FUN_6f310870 `!full`）。
    #[allow(clippy::too_many_arguments)]
    pub fn join(
        &mut self,
        host: &mut dyn SessionHost,
        slot: usize,
        event_kind: i32,
        full: bool,
        descriptor: &[u32; DESCRIPTOR_DWORDS],
        net_a: u8,
        net_b: u32,
    ) -> Result<bool, SlotAccessError> {
        let rec = self.record_mut(slot)?;
        Ok(netsession::join(
            rec, host, event_kind, full, descriptor, net_a, net_b,
        ))
    }

    /// 伪玩家站（FUN_6f30d7a0，→FAKED）。
    pub fn fake(
        &mut self,
        host: &mut dyn SessionHost,
        slot: usize,
        descriptor: &[u32; DESCRIPTOR_DWORDS],
        net_b: u32,
    ) -> Result<bool, SlotAccessError> {
        let rec = self.record_mut(slot)?;
        Ok(netsession::fake(rec, host, descriptor, net_b))
    }

    /// 状态 3 站（FUN_6f310990）。
    pub fn on_event_state3(
        &mut self,
        host: &mut dyn SessionHost,
        slot: usize,
        event_kind: i32,
    ) -> Result<bool, SlotAccessError> {
        let rec = self.record_mut(slot)?;
        Ok(netsession::on_event_state3(rec, host, event_kind))
    }

    /// **开跑站**（FUN_6f310900，回调 kind==1 直置 PLAYING——走时门由此打开）。
    pub fn on_event_playing(
        &mut self,
        host: &mut dyn SessionHost,
        slot: usize,
        event_kind: i32,
    ) -> Result<bool, SlotAccessError> {
        let rec = self.record_mut(slot)?;
        Ok(netsession::on_event_playing(rec, host, event_kind))
    }

    /// 暂停站（FUN_6f30d880，→PAUSING）。
    pub fn pause_request(
        &mut self,
        host: &mut dyn SessionHost,
        slot: usize,
        who: u8,
        count: bool,
    ) -> Result<bool, SlotAccessError> {
        let rec = self.record_mut(slot)?;
        Ok(netsession::pause_request(rec, host, who, count))
    }

    /// 恢复站（FUN_6f30d910，存档预算非零挡恢复）。
    pub fn unpause(
        &mut self,
        host: &mut dyn SessionHost,
        slot: usize,
    ) -> Result<bool, SlotAccessError> {
        let rec = self.record_mut(slot)?;
        Ok(netsession::unpause(rec, host))
    }

    /// 存档暂停站（FUN_6f30ef30，预算 8000ms+恢复旗）。
    pub fn save_pause(
        &mut self,
        host: &mut dyn SessionHost,
        slot: usize,
        who: u8,
    ) -> Result<i32, SlotAccessError> {
        let rec = self.record_mut(slot)?;
        Ok(netsession::save_pause(rec, host, who))
    }

    /// 存档完成站（FUN_6f30b460，派发 CNetEventSaveComplete；`param`=事件第二参）。
    pub fn save_complete(
        &mut self,
        host: &mut dyn SessionHost,
        slot: usize,
        param: u32,
    ) -> Result<(), SlotAccessError> {
        let rec = self.record_mut(slot)?;
        Ok(netsession::save_complete(rec, host, slot as i32, param))
    }

    /// 记录复位站（FUN_6f311d30，→NONE；复位≠世界拆除）。
    pub fn reset(
        &mut self,
        host: &mut dyn SessionHost,
        slot: usize,
    ) -> Result<(), SlotAccessError> {
        let rec = self.record_mut(slot)?;
        Ok(netsession::reset(rec, host))
    }
}
