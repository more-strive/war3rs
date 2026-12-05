//! 联盟槽：setter／钳制臂／复位／累加域清零（E-0333 ⑤／落码契约 H6；HUD-W
//! 纯消费写码，2026-12-05）。
//!
//! - setter `FUN_6f38d250`（黄金）／`6f38d400`（木材）：amt=0 ⇒ 全不做；否则
//!   点击音→槽累加→全局累加域加 amt（`[0x6fbe6574]`／`[0x6fbe6578]`）→整数写
//!   文本帧（槽帧 `+0x1a0`／`+0x1a4`）；
//! - 清零体 `0x6f38f9b0`：两累加域写 0；
//! - 钳制臂 `FUN_6f3a5820(槽帧, kind, 加减)`：键态查询 `FUN_6f0576f0(1)` 在前
//!   （≠0 取大步 `+0x16c`，否则小步 `+0x168`）；加支上限＝`cap`（本机玩家槽
//!   记录经格读取壳的读数）；先下界（不为负）后上限；kind 2 无动作返回 1；
//! - 复位 `FUN_6f38f820`＝两 setter(−槽累加)。
//!
//! 两累加域的全镜像 dword 引用各恰三处（setter 累加／清零体／钳制臂读）。
//!
//! 验收＝`tests/battle_hud_e0333.rs`（hudres-emu §6；hudres-static §3g／§4）。
//! 联盟槽显隐臂（§13）与对话框刷新（§14）未列入契约——不在本模块。

use super::read_chain;

/// setter 体（黄金／木材）。
pub const SETTER_VA: [u32; 2] = [0x6f38_d250, 0x6f38_d400];
/// 钳制臂体。
pub const CLAMP_ARM_VA: u32 = 0x6f3a_5820;
/// 复位体（两 setter(−槽累加)）。
pub const RESET_VA: u32 = 0x6f38_f820;
/// 累加域清零体。
pub const ACCUMULATOR_RESET_VA: u32 = 0x6f38_f9b0;
/// 全局累加域（黄金／木材）。
pub const GLOBAL_ACCUMULATOR_VA: [u32; 2] = [0x6fbe_6574, 0x6fbe_6578];
/// 两累加域的写站（setter 累加／清零体；hudres-static §4）。
pub const ACCUMULATOR_WRITE_SITES: [[u32; 2]; 2] =
    [[0x6f38_d26b, 0x6f38_f9b2], [0x6f38_d41b, 0x6f38_f9bc]];
/// 两累加域的钳制臂读站。
pub const CLAMP_ARM_READ_SITES: [u32; 2] = [0x6f3a_591a, 0x6f3a_58b7];
/// 槽帧累加域偏移（黄金／木材）。
pub const SLOT_ACCUM_OFF: [usize; 2] = [0x17c, 0x180];
/// 槽帧整数文本帧偏移（黄金／木材）。
pub const TEXT_FRAME_OFF: [usize; 2] = [0x1a0, 0x1a4];
/// 步长偏移（小步／大步）。
pub const STEP_OFF: [usize; 2] = [0x168, 0x16c];

/// 资源类（钳制臂 kind 值域 0／1；其余 kind 无动作）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// 黄金（kind 0；格 idx 1）。
    Gold,
    /// 木材（kind 1；格 idx 2）。
    Lumber,
}

impl Kind {
    /// 下标（累加域／帧槽序）。
    pub const fn index(self) -> usize {
        match self {
            Kind::Gold => 0,
            Kind::Lumber => 1,
        }
    }

    /// 所读的本机玩家槽记录格 idx（经格读取壳 ⇒ /10）。
    pub const fn state_idx(self) -> i32 {
        match self {
            Kind::Gold => read_chain::PS_GOLD,
            Kind::Lumber => read_chain::PS_LUMBER,
        }
    }
}

/// 调用记录面（点击音／整数写帧／键态查询——替身与格读取壳的实参照录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllianceOp {
    /// 点击音 `FUN_6f33b410`。
    Click,
    /// 整数写文本帧（`FUN_6f0aa0e0`）。
    SetIntText {
        /// 槽帧内文本帧偏移。
        frame_off: usize,
        /// 所写整数。
        value: i32,
    },
    /// 按键态查询 `FUN_6f0576f0`。
    KeyStateQuery(i32),
}

/// 槽帧状态（步长与槽累加域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Slot {
    /// 步长（小步 `+0x168`／大步 `+0x16c`）。
    pub step: [i32; 2],
    /// 槽累加域（`+0x17c`／`+0x180`）。
    pub accum: [i32; 2],
}

impl Slot {
    /// 以步长构造（累加域清零）。
    pub const fn new(step_small: i32, step_large: i32) -> Self {
        Self {
            step: [step_small, step_large],
            accum: [0, 0],
        }
    }
}

/// 两全局累加域。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Global {
    /// 累加域（黄金／木材）。
    pub accum: [i32; 2],
}

/// setter：amt=0 即返；否则点击音→槽累加→全局累加→整数写帧（帧值＝槽累加后值）。
pub fn setter(
    kind: Kind,
    slot: &mut Slot,
    global: &mut Global,
    amt: i32,
    out: &mut Vec<AllianceOp>,
) {
    if amt == 0 {
        return;
    }
    let k = kind.index();
    out.push(AllianceOp::Click);
    slot.accum[k] = slot.accum[k].wrapping_add(amt);
    global.accum[k] = global.accum[k].wrapping_add(amt);
    out.push(AllianceOp::SetIntText {
        frame_off: TEXT_FRAME_OFF[k],
        value: slot.accum[k],
    });
}

/// 钳制式：步长取正负；槽累加加 amt 为负 ⇒ amt=−槽累加；否则全局累加加 amt
/// 超 cap ⇒ amt=cap−全局累加。
pub fn clamp_amount(current: i32, accumulated: i32, cap: i32, step: i32, plus: bool) -> i32 {
    let mut amt = if plus { step } else { step.wrapping_neg() };
    if current.wrapping_add(amt) < 0 {
        amt = current.wrapping_neg();
    } else if accumulated.wrapping_add(amt) > cap {
        amt = cap.wrapping_sub(accumulated);
    }
    amt
}

/// 钳制臂 `FUN_6f3a5820(槽帧, kind, 加减)`：恒返回 1。键态查询在前；kind 非
/// 0／1 ⇒ 无动作；否则按步长与 cap 钳制后经 setter。`local_raw`＝本机玩家槽
/// 记录的黄金／木材格原值（cap＝其经格读取壳的读数）。
pub fn clamp_arm(
    kind: i32,
    plus: bool,
    key_state_nonzero: bool,
    slot: &mut Slot,
    global: &mut Global,
    local_raw: &[i32; 2],
    out: &mut Vec<AllianceOp>,
) -> i32 {
    out.push(AllianceOp::KeyStateQuery(1));
    let resource = match kind {
        0 => Kind::Gold,
        1 => Kind::Lumber,
        _ => return 1,
    };
    let k = resource.index();
    let cap = read_chain::cell_value(local_raw[k], resource.state_idx());
    let step = if key_state_nonzero {
        slot.step[1]
    } else {
        slot.step[0]
    };
    let amt = clamp_amount(slot.accum[k], global.accum[k], cap, step, plus);
    setter(resource, slot, global, amt, out);
    1
}

/// 清零体 `0x6f38f9b0`：两累加域写 0。
pub fn clear_accumulators(global: &mut Global) {
    global.accum = [0, 0];
}

/// 复位 `FUN_6f38f820`：两 setter(−槽累加) ⇒ 槽与全局同归零、两帧文本置 0。
pub fn reset(slot: &mut Slot, global: &mut Global, out: &mut Vec<AllianceOp>) {
    let neg = [slot.accum[0].wrapping_neg(), slot.accum[1].wrapping_neg()];
    setter(Kind::Gold, slot, global, neg[0], out);
    setter(Kind::Lumber, slot, global, neg[1], out);
}
