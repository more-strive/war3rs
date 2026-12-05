//! 控件状态位写方与四态背板切换（E-0333 ⑥／落码契约 H7；HUD-W 纯消费写码，
//! 2026-12-05；收口 E-0255「位→面帧映射未证」）。
//!
//! - 置位体 `FUN_6f0be2d0`：`state=[+0x1d4]`，new=(old|粘滞 `[+0x1d8]`|mask)；
//!   清位体 `FUN_6f0bf2f0`：new=(~mask&old)|粘滞；仅变化时尾调 vt+0xf0(变化位)。
//! - vt+0xf0 `FUN_6f0befd0`：变化位含 1 ∧ `[0x6fbb9d98]`==this ∧ 非 enabled 位
//!   ⇒ 先 `FUN_6f09cca0(this,0,0,0)`（悬停臂，体未投＝不透明步）→
//!   `FUN_6f0be4f0`：观察者查询 `0x40090068`（回 1 ⇒ `[0x6fb664c4]`=同键，回 0
//!   保持）→ vt+0x10(`&0x6fb664bc`) → vt+0x108。
//! - 使能槽 vt+0x10c `FUN_6f0a95f0`：实参≠0 ⇒ 置位 1、=0 ⇒ 清位 1。
//! - 位→面板帧映射 `FUN_6f0bf4f0`（CControl 槽 vt+0x108；三段按地址序）：
//!   能力位 0x10 ⇒ 子帧 vt+0x104(this,0) 随 state 位 2 显／隐；能力位 0x40 ⇒
//!   子帧 vt+0x104(this,1) 当 enabled ∧ 位 0x10 显否则隐；能力位 0x20 ⇒ 四态
//!   选板（`[+0x1bc]`==0 先 `FUN_6f0be5a0(this,1,0)` 预建）——enabled(位1)∧
//!   ¬pushed(位4)⇒`[+0x1bc]`／enabled∧pushed⇒`[+0x1c0]`／¬enabled∧¬pushed⇒
//!   `[+0x1c4]`／¬enabled∧pushed⇒`[+0x1c8]`；与当前 `[+0x1b8]` 不同 ⇒ 隐旧
//!   (vt+0xd0)／显新(vt+0xd4)／引用计数一加一减／写 `[+0x1b8]`；相同不动；
//!   无能力位 0x20 ⇒ 四槽背板逐个 vt+0xd8(1)＋引用计数减（归零 ⇒ 析构
//!   vt+0）＋槽清零。
//!
//! **有意口径**：选板时旧帧 `[+0x1b8]` 为 0 的例不在验收集——按字节序照录
//! （隐旧调用照发、旧帧引用计数不动）；预建体 `FUN_6f0be5a0` 只以回调 op 表达
//! （其回填首槽的值取自 [`ControlEnv::prebuilt_first`]）。
//!
//! 验收＝`tests/battle_hud_e0333.rs`（hudres-emu §11；hudres-static §3h）。
//! 既有 [`super::ControlButtonState`]（E-0255 旗标带模型）保留——本模块为其
//! 完整写方面（含变化位、悬停臂与四态选板）。

use std::collections::BTreeMap;

/// 状态位字段 `[this+0x1d4]`。
pub const STATE_OFF: usize = 0x1d4;
/// 粘滞域字段 `[this+0x1d8]`。
pub const STICKY_OFF: usize = 0x1d8;
/// 能力位字段 `[this+0x1cc]`。
pub const CAPS_OFF: usize = 0x1cc;
/// 当前面板帧字段 `[this+0x1b8]`。
pub const CURRENT_OFF: usize = 0x1b8;
/// 四态背板槽字段（`[+0x1bc]`／`[+0x1c0]`／`[+0x1c4]`／`[+0x1c8]`）。
pub const BACKDROP_OFF: [usize; 4] = [0x1bc, 0x1c0, 0x1c4, 0x1c8];
/// 状态位：enabled（位 1）。
pub const FLAG_ENABLED: u32 = 1;
/// 状态位：高亮（位 2）。
pub const FLAG_HIGHLIGHT: u32 = 2;
/// 状态位：pushed（位 4）。
pub const FLAG_PUSHED: u32 = 4;
/// 能力位 0x10（高亮子帧随状态位 2）。
pub const CAP_HIGHLIGHT: u32 = 0x10;
/// 能力位 0x20（四态选板）。
pub const CAP_FOUR_STATE: u32 = 0x20;
/// 能力位 0x40（按下子帧随 enabled ∧ 状态位 0x10）。
pub const CAP_PUSHED: u32 = 0x40;
/// 置位体 `FUN_6f0be2d0`。
pub const STATE_SET_VA: u32 = 0x6f0b_e2d0;
/// 清位体 `FUN_6f0bf2f0`。
pub const STATE_CLEAR_VA: u32 = 0x6f0b_f2f0;
/// 变化槽体 vt+0xf0 `FUN_6f0befd0`。
pub const STATE_CHANGED_VA: u32 = 0x6f0b_efd0;
/// 四态切换体 vt+0x108 `FUN_6f0bf4f0`。
pub const FOUR_STATE_VA: u32 = 0x6f0b_f4f0;
/// 四态预建体 `FUN_6f0be5a0`。
pub const PREBUILD_PRIMITIVE_VA: u32 = 0x6f0b_e5a0;
/// 使能槽 vt+0x10c `FUN_6f0a95f0`。
pub const SET_ENABLED_VA: u32 = 0x6f0a_95f0;
/// 悬停臂 `FUN_6f09cca0`（体未投＝不透明步）。
pub const HOVER_ARM_VA: u32 = 0x6f09_cca0;
/// 观察者查询体 `FUN_6f0566d0`。
pub const OBSERVER_QUERY_VA: u32 = 0x6f05_66d0;
/// FUN_6f0befd0 与 this 比较的全局（悬停对象）。
pub const HOVERED_GLOBAL_VA: u32 = 0x6fbb_9d98;
/// 事件键全局 `[0x6fb664c4]`。
pub const EVT_KEY_GLOBAL_VA: u32 = 0x6fb6_64c4;
/// 鼠标事件对象 `&0x6fb664bc`。
pub const MOUSE_EVENT_OBJECT: u32 = 0x6fb6_64bc;
/// 观察者查询键（状态分发）。
pub const OBSERVER_KEY_STATE_DISPATCH: u32 = 0x4009_0068;

/// 控件状态域（旗标带／粘滞域／能力位／四态槽／当前面板帧）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ControlState {
    /// 状态位 `[+0x1d4]`。
    pub state: u32,
    /// 粘滞域 `[+0x1d8]`。
    pub sticky: u32,
    /// 能力位 `[+0x1cc]`。
    pub caps: u32,
    /// 四态背板槽 `[+0x1bc..+0x1c8]`。
    pub backdrops: [u32; 4],
    /// 当前面板帧 `[+0x1b8]`。
    pub current: u32,
}

impl ControlState {
    /// 位测试 `FUN_6f0be360`：`state & mask == mask`。
    pub const fn has(&self, mask: u32) -> bool {
        self.state & mask == mask
    }
}

/// 控件环境（宿主侧输入：悬停对象／观察者查询回值／事件键全局／子帧取值／预建回填）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlEnv {
    /// `[0x6fbb9d98]`==this（悬停对象为本控件）。
    pub hovered_is_this: bool,
    /// 观察者查询 `FUN_6f0566d0(0x40090068)` 回非 0。
    pub observer_query_hit: bool,
    /// 事件键全局 `[0x6fb664c4]`。
    pub evt_key: u32,
    /// 子帧取值体 vt+0x104(this, 0／1) 的返回。
    pub sub_frames: [u32; 2],
    /// 四态预建体回填首槽 `[+0x1bc]` 的帧（0＝不回填）。
    pub prebuilt_first: u32,
}

impl Default for ControlEnv {
    fn default() -> Self {
        Self {
            hovered_is_this: false,
            observer_query_hit: true,
            evt_key: 0,
            sub_frames: [0; 2],
            prebuilt_first: 0,
        }
    }
}

/// 帧调用记录面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameOp {
    /// 悬停臂 `FUN_6f09cca0(this,0,0,0)`。
    HoverArm,
    /// 观察者查询 `FUN_6f0566d0`（键）。
    ObserverQuery(u32),
    /// vt+0x10 分发（事件对象）。
    Dispatch(u32),
    /// 四态预建 `FUN_6f0be5a0(this, 实参 1, 实参 2)`。
    Prebuild(u32, u32),
    /// 子帧取值 vt+0x104(this, idx)。
    GetSub(u8),
    /// 显（vt+0xd4／vt+0x68 族）。
    Show(u32),
    /// 隐（vt+0xd0／vt+0x64 族）。
    Hide(u32),
    /// 释放 vt+0xd8(实参)。
    Release(u32, u32),
    /// 析构 vt+0。
    Destroy(u32),
}

/// 置位体 `FUN_6f0be2d0`：new=(old|粘滞|mask)；仅变化时尾调 vt+0xf0(变化位)。
pub fn set_state(
    st: &mut ControlState,
    mask: u32,
    env: &mut ControlEnv,
    refs: &mut BTreeMap<u32, u32>,
    out: &mut Vec<FrameOp>,
) {
    let old = st.state;
    st.state = old | st.sticky | mask;
    if st.state != old {
        state_changed(st, old ^ st.state, env, refs, out);
    }
}

/// 清位体 `FUN_6f0bf2f0`：new=(~mask&old)|粘滞；仅变化时尾调 vt+0xf0(变化位)。
pub fn clear_state(
    st: &mut ControlState,
    mask: u32,
    env: &mut ControlEnv,
    refs: &mut BTreeMap<u32, u32>,
    out: &mut Vec<FrameOp>,
) {
    let old = st.state;
    st.state = (!mask & old) | st.sticky;
    if st.state != old {
        state_changed(st, old ^ st.state, env, refs, out);
    }
}

/// 使能槽 vt+0x10c `FUN_6f0a95f0`：实参≠0 ⇒ 置位 1；=0 ⇒ 清位 1。
pub fn set_enabled(
    st: &mut ControlState,
    arg: i32,
    env: &mut ControlEnv,
    refs: &mut BTreeMap<u32, u32>,
    out: &mut Vec<FrameOp>,
) {
    if arg != 0 {
        set_state(st, FLAG_ENABLED, env, refs, out);
    } else {
        clear_state(st, FLAG_ENABLED, env, refs, out);
    }
}

/// vt+0xf0 `FUN_6f0befd0(变化位)`：悬停臂 → 事件 → 四态切换。
pub fn state_changed(
    st: &mut ControlState,
    changed: u32,
    env: &mut ControlEnv,
    refs: &mut BTreeMap<u32, u32>,
    out: &mut Vec<FrameOp>,
) {
    if changed & FLAG_ENABLED != 0 && env.hovered_is_this && st.state & FLAG_ENABLED == 0 {
        out.push(FrameOp::HoverArm);
    }
    // FUN_6f0be4f0：观察者查询（回非 0 ⇒ 写事件键全局；回 0 保持）→ vt+0x10。
    out.push(FrameOp::ObserverQuery(OBSERVER_KEY_STATE_DISPATCH));
    if env.observer_query_hit {
        env.evt_key = OBSERVER_KEY_STATE_DISPATCH;
    }
    out.push(FrameOp::Dispatch(MOUSE_EVENT_OBJECT));
    four_state(st, env, refs, out);
}

/// 位→面板帧映射 `FUN_6f0bf4f0`（三段按地址序：0x10 段 → 0x40 段 → 0x20 段）。
pub fn four_state(
    st: &mut ControlState,
    env: &ControlEnv,
    refs: &mut BTreeMap<u32, u32>,
    out: &mut Vec<FrameOp>,
) {
    if st.caps & CAP_HIGHLIGHT != 0 {
        let sub = env.sub_frames[0];
        out.push(FrameOp::GetSub(0));
        out.push(if st.state & FLAG_HIGHLIGHT != 0 {
            FrameOp::Show(sub)
        } else {
            FrameOp::Hide(sub)
        });
    }
    if st.caps & CAP_PUSHED != 0 {
        let sub = env.sub_frames[1];
        out.push(FrameOp::GetSub(1));
        out.push(if st.state & FLAG_ENABLED != 0 && st.state & 0x10 != 0 {
            FrameOp::Show(sub)
        } else {
            FrameOp::Hide(sub)
        });
    }
    if st.caps & CAP_FOUR_STATE != 0 {
        if st.backdrops[0] == 0 {
            out.push(FrameOp::Prebuild(1, 0));
            st.backdrops[0] = env.prebuilt_first;
        }
        let enabled = st.state & FLAG_ENABLED != 0;
        let pushed = st.state & FLAG_PUSHED != 0;
        let sel = match (enabled, pushed) {
            (true, false) => 0,
            (true, true) => 1,
            (false, false) => 2,
            (false, true) => 3,
        };
        let new = st.backdrops[sel];
        if new != st.current {
            let old = st.current;
            out.push(FrameOp::Hide(old));
            out.push(FrameOp::Show(new));
            if old != 0 {
                if let Some(r) = refs.get_mut(&old) {
                    *r = r.saturating_sub(1);
                }
            }
            *refs.entry(new).or_insert(0) += 1;
            st.current = new;
        }
    } else {
        for slot in st.backdrops.iter_mut() {
            let frame = *slot;
            if frame == 0 {
                continue;
            }
            out.push(FrameOp::Release(frame, 1));
            let r = refs.entry(frame).or_insert(0);
            *r = r.saturating_sub(1);
            if *r == 0 {
                out.push(FrameOp::Destroy(frame));
            }
            *slot = 0;
        }
    }
}
