//! E-0327 契约 P3：JASS 协程休眠与联机同步帧原语（`TriggerSleepAction` / `TriggerSyncStart` /
//! `TriggerSyncReady`），与 `E-0324` D4 `SoundWaitFrame` 共享 TLS 槽 5 栈顶帧布局
//! `{+0x34 state, +0x38 wait_obj, +0x3c syncing, +0x40 duration}`。
//!
//! 严守未决边界 U4：headless 记录 `CNetCommand 0xa0063` 同步屏障并提供显式单步推进接口，
//! 不引入真实网络栈，不猜测多人包体载荷。

use crate::world_runtime::doodad_audio::SoundWaitFrame;

/// `TriggerSyncReady` 发射的网络同步命令码（`0x6f253590: mov dword ptr [ebp-0x24], 0xa0063`）。
pub const CMD_SYNC_READY: u32 = 0x000a_0063;

/// TLS 槽 5 活跃 JASS 线程栈顶帧挂起状态（`0x6f7e3b90` / `0x6f7e3c00`）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct JassCoroutineFrame {
    /// `[frame+0x34]`：`0` = 运行中，`1` = 挂起等待。
    pub state_34: u32,
    /// `[frame+0x38]`：等待对象句柄（`TriggerSleepAction` = `0`，`TriggerSyncReady` = 屏障 ID，
    /// `TriggerWaitForSound` = 声音句柄）。
    pub wait_obj_38: i32,
    /// `[frame+0x3c]`：`TriggerSyncStart` 置 `1`（同步区段开启标志）。
    pub syncing_3c: u32,
    /// `[frame+0x40]`：休眠/提前唤醒时长（秒，`f32`；`TriggerSyncReady` = `0.0f`）。
    pub duration_40: f32,
}

impl JassCoroutineFrame {
    /// 与 `E-0324` D4 `SoundWaitFrame` 双向投影（共用 `+0x34/+0x38/+0x40` 偏移）。
    pub fn from_sound_wait(sf: SoundWaitFrame, syncing_3c: u32) -> Self {
        Self {
            state_34: sf.state,
            wait_obj_38: sf.sound,
            syncing_3c,
            duration_40: sf.offset,
        }
    }

    pub fn as_sound_wait(&self) -> SoundWaitFrame {
        SoundWaitFrame {
            state: self.state_34,
            sound: self.wait_obj_38,
            offset: self.duration_40,
        }
    }
}

/// `TriggerSyncReady` 记录的一条 `CNetCommand 0xa0063` 同步屏障。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncBarrierRecord {
    pub cmd_id: u32,
    pub barrier_id: i32,
    pub acknowledged: bool,
}

/// P3 协程挂起与同步屏障状态机。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CoroutineFrameState {
    pub active_frame: JassCoroutineFrame,
    pub next_sync_barrier_id: i32,
    pub sync_barriers: Vec<SyncBarrierRecord>,
}

impl CoroutineFrameState {
    /// `TriggerSleepAction(duration)`（`0x6f1fa480 -> 0x6f7e3b90(duration, 0)`，B11.1）。
    pub fn sleep_action(&mut self, duration: f32) {
        self.active_frame.state_34 = 1;
        self.active_frame.wait_obj_38 = 0;
        self.active_frame.duration_40 = duration;
    }

    /// `TriggerSyncStart()`（`0x6f1fa4c0 -> 0x6f7e3c00`，B11.1）。
    pub fn sync_start(&mut self) {
        self.active_frame.syncing_3c = 1;
    }

    /// `TriggerSyncReady()`（`0x6f1fa490 -> 0x6f253560(0xa0063) -> 0x6f7e3b90(0.0f, syncObj)`）。
    pub fn sync_ready(&mut self) -> i32 {
        self.next_sync_barrier_id = self.next_sync_barrier_id.wrapping_add(1);
        let barrier_id = 0x2F70_0000_i32.wrapping_add(self.next_sync_barrier_id);
        self.sync_barriers.push(SyncBarrierRecord {
            cmd_id: CMD_SYNC_READY,
            barrier_id,
            acknowledged: false,
        });
        self.active_frame.state_34 = 1;
        self.active_frame.wait_obj_38 = barrier_id;
        self.active_frame.duration_40 = 0.0;
        barrier_id
    }

    /// 单步时间推进（供 headless 推进纯休眠帧；不触碰同步屏障等待帧）。
    pub fn advance_sleep(&mut self, dt: f32) -> bool {
        if self.active_frame.state_34 != 1 || self.active_frame.wait_obj_38 != 0 {
            return false;
        }
        let rem = self.active_frame.duration_40 - dt.max(0.0);
        if rem <= 0.0 {
            self.active_frame.state_34 = 0;
            self.active_frame.duration_40 = 0.0;
            true
        } else {
            self.active_frame.duration_40 = rem;
            false
        }
    }

    /// 显式确认指定同步屏障（解除挂起，清同步标志）。
    pub fn acknowledge_sync_barrier(&mut self, barrier_id: i32) -> bool {
        let Some(rec) = self
            .sync_barriers
            .iter_mut()
            .find(|r| r.barrier_id == barrier_id && !r.acknowledged)
        else {
            return false;
        };
        rec.acknowledged = true;
        if self.active_frame.state_34 == 1 && self.active_frame.wait_obj_38 == barrier_id {
            self.active_frame.state_34 = 0;
            self.active_frame.wait_obj_38 = 0;
            self.active_frame.syncing_3c = 0;
        }
        true
    }
}
