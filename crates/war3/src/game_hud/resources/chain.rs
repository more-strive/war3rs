//! 资源条刷新链：发射→绑定→分发→四站刷新→首 tick 布防（E-0333 ④／落码
//! 契约 H5；HUD-W 纯消费写码，2026-12-05）。
//!
//! - 广播体 `FUN_6f3b2860(资源条, 槽)`：`[条+0x150]` 同槽早返；换槽先解绑旧槽
//!   六键、再绑新槽六键（注册参数 0／1／3／4／2／2）、写 `[条+0x150]`、尾刷新
//!   四站 `FUN_6f3b9220`（读本机容器）；
//! - 发射站 `FUN_6f24a5d0`（跳转表 `0x6f24a794` 八项）：kind 0..5 各发一键，
//!   事件值＝该键所绑状态格经格读取壳的读数；kind 6（`FUN_6f241d30` 支）与
//!   kind 7（`FUN_6f24a7c0` 支）不触任何站、返回 1；
//! - 分发器 `FUN_6f3a07d0`（跳转表 `0x6f3a0854` 七项）：注册码 0 ⇒ 黄金站、
//!   1 ⇒ 木材站、2 ⇒ 食物站、3／4 ⇒ 维护站（同指）；项 5／6 的站归属未证；
//! - tick `FUN_6f3a4980`：ctor `+0x150`=0xc、`+0x154`=0 ⇒ 首 tick 置 `+0x154`
//!   并广播本机槽一次；此后 tick 不再广播（无逐帧累加驱动）；`+0x144`≠0 ⇒
//!   每 tick 追加 FPS／内存文本体。
//!
//! **有意口径**：
//! - kind→键取自探针 `EMIT_KEY`（摘要只载 kind→事件值；跳转表八项字节钉）；
//! - 解绑六调用的次序未单证（按绑定序对称记；集合语义＝旧槽六键全摘）；
//! - 观察者原语（`FUN_6f056af0`／`6f056e00` 惰建表结构）不在契约——绑定／
//!   解绑以 op 记录表达。
//!
//! 验收＝`tests/battle_hud_e0333.rs`（hudres-emu §8／§10；hudres-static §3e／§6）。

use std::collections::BTreeMap;

use super::read_chain;
use super::stations::Station;

/// 广播体 `FUN_6f3b2860`。
pub const BROADCAST_VA: u32 = 0x6f3b_2860;
/// 四站刷新 `FUN_6f3b9220`。
pub const REFRESH_VA: u32 = 0x6f3b_9220;
/// 发射站 `FUN_6f24a5d0` 与其跳转表。
pub const EMIT_VA: u32 = 0x6f24_a5d0;
/// 发射站跳转表（八项）。
pub const EMIT_JUMP_TABLE_VA: u32 = 0x6f24_a794;
/// 分发器 `FUN_6f3a07d0` 跳转表（七项）。
pub const DISPATCH_JUMP_TABLE_VA: u32 = 0x6f3a_0854;
/// tick `FUN_6f3a4980`。
pub const TICK_VA: u32 = 0x6f3a_4980;
/// ctor `FUN_6f383c30` 写入的当前广播槽初值。
pub const CTOR_SLOT: i32 = 0xc;
/// 当前广播槽字段 `[条+0x150]`。
pub const SLOT_FIELD_OFF: usize = 0x150;
/// 布防旗字段 `[条+0x154]`。
pub const ARMED_FLAG_OFF: usize = 0x154;
/// FPS／内存文本体开关字段 `[条+0x144]`。
pub const FPS_MEM_FLAG_OFF: usize = 0x144;
/// FPS 渲染对象槽 `[条+0x148]`（E-0333 增补 Q2 站 0x6f397e95——
/// [`BindOp::FpsText`] 接收者落点）。
pub const FPS_RENDER_OFF: usize = 0x148;
/// mem 渲染对象槽 `[条+0x14c]`（站 0x6f397f48——[`BindOp::MemText`]
/// 接收者落点）。
pub const MEM_RENDER_OFF: usize = 0x14c;
/// kind 6／7 支的返回值（两者不触任何站）。
pub const EMIT_KIND_RETURN: i32 = 1;

/// 六键绑定体之一（广播体绑定调用序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BindBody {
    /// 绑定体。
    pub bind_va: u32,
    /// 注册参数（＝分发器跳转表项号）。
    pub code: i32,
    /// 观察者键。
    pub key: u32,
    /// 容器内监听槽偏移。
    pub listen_off: u32,
    /// 解绑体。
    pub unbind_va: u32,
}

/// 六键绑定表（hudres-emu §8 六行；解绑体＝探针 BIND_SEQ 转录）。
pub const BINDS: [BindBody; 6] = [
    BindBody {
        bind_va: 0x6f24_baf0,
        code: 0,
        key: 0x8026b,
        listen_off: 0x280,
        unbind_va: 0x6f24_d730,
    },
    BindBody {
        bind_va: 0x6f24_bc80,
        code: 1,
        key: 0x8026c,
        listen_off: 0x284,
        unbind_va: 0x6f24_d770,
    },
    BindBody {
        bind_va: 0x6f24_bba0,
        code: 3,
        key: 0x8026d,
        listen_off: 0x288,
        unbind_va: 0x6f24_d750,
    },
    BindBody {
        bind_va: 0x6f24_bd30,
        code: 4,
        key: 0x8026e,
        listen_off: 0x28c,
        unbind_va: 0x6f24_d790,
    },
    BindBody {
        bind_va: 0x6f24_b930,
        code: 2,
        key: 0x80270,
        listen_off: 0x290,
        unbind_va: 0x6f24_d6f0,
    },
    BindBody {
        bind_va: 0x6f24_ba10,
        code: 2,
        key: 0x8026f,
        listen_off: 0x294,
        unbind_va: 0x6f24_d710,
    },
];

/// 发射站 kind→观察者键（探针 `EMIT_KEY`；跳转表 `0x6f24a794` 八项字节钉）。
pub const EMIT_KEYS: [u32; 6] = [0x8026b, 0x8026c, 0x8026d, 0x8026e, 0x8026f, 0x80270];

/// 发射项：键与事件值所读的状态格 idx。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Emit {
    /// 观察者键。
    pub key: u32,
    /// 事件值所读的状态格 idx。
    pub state_idx: i32,
}

/// 发射表（kind 0..5）：事件值＝该格经格读取壳的读数（hudres-emu §8：黄金／
/// 木材 /10，维护费率与食物两格原值）。
pub const EMITS: [Emit; 6] = [
    Emit {
        key: EMIT_KEYS[0],
        state_idx: read_chain::PS_GOLD,
    },
    Emit {
        key: EMIT_KEYS[1],
        state_idx: read_chain::PS_LUMBER,
    },
    Emit {
        key: EMIT_KEYS[2],
        state_idx: read_chain::PS_GOLD_UPKEEP_RATE,
    },
    Emit {
        key: EMIT_KEYS[3],
        state_idx: read_chain::PS_LUMBER_UPKEEP_RATE,
    },
    Emit {
        key: EMIT_KEYS[4],
        state_idx: read_chain::PS_FOOD_USED,
    },
    Emit {
        key: EMIT_KEYS[5],
        state_idx: read_chain::PS_FOOD_CAP,
    },
];

/// 一次发射（观察者所见：键＋事件值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Emitted {
    /// 观察者键。
    pub key: u32,
    /// 事件值所读的状态格 idx。
    pub state_idx: i32,
    /// 事件值。
    pub value: i32,
}

/// 发射站：kind 0..5 ⇒ 键与事件值；其余 kind（含 6／7）不发且返回
/// [`EMIT_KIND_RETURN`]（此处以 `None` 表「不发」）；格缺席＝结构化缺席。
pub fn emit_value(kind: i32, cells: &dyn Fn(i32) -> Option<i32>) -> Option<Emitted> {
    let emit = EMITS.get(usize::try_from(kind).ok()?)?;
    let value = read_chain::cell_value(cells(emit.state_idx)?, emit.state_idx);
    Some(Emitted {
        key: emit.key,
        state_idx: emit.state_idx,
        value,
    })
}

/// kind→被分发到的站（0 黄金、1 木材、2／3 维护、4／5 食物、其余无）。
pub const fn station_for_kind(kind: i32) -> Option<Station> {
    match kind {
        0 => Some(Station::Gold),
        1 => Some(Station::Lumber),
        2 | 3 => Some(Station::Upkeep),
        4 | 5 => Some(Station::Food),
        _ => None,
    }
}

/// 注册参数（分发码）→站：由六绑定行＋kind→站对合；项 5／6 未证 ⇒ `None`。
pub const fn station_for_code(code: i32) -> Option<Station> {
    match code {
        0 => Some(Station::Gold),
        1 => Some(Station::Lumber),
        2 => Some(Station::Food),
        3 | 4 => Some(Station::Upkeep),
        _ => None,
    }
}

/// 绑定／解绑／刷新 op（调用记录面；监听柄＝建立助手产物）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BindOp {
    /// 绑定体：容器 `slot` 的监听槽 `listen_off` ← 建立助手产物。
    Bind {
        /// 槽。
        slot: i32,
        /// 绑定体。
        bind_va: u32,
        /// 注册参数。
        code: i32,
        /// 观察者键。
        key: u32,
        /// 监听槽偏移。
        listen_off: u32,
    },
    /// 解绑体：摘除容器 `slot` 上该键的监听。
    Unbind {
        /// 槽。
        slot: i32,
        /// 解绑体。
        unbind_va: u32,
        /// 观察者键。
        key: u32,
    },
    /// 四站刷新 `FUN_6f3b9220`（读本机容器）。
    RefreshStations,
    /// FPS 文本体 `FUN_6f3b0bc0`——接收者落点 `[bar+0x148]`（E-0333 增补 Q2
    /// K3 对合：写站 `FUN_6f0c1020` 接收者；HUD-W3 补落点字段）。
    FpsText {
        /// 接收者落点槽（FPS=`0x148`）。
        receiver_off: usize,
    },
    /// 内存文本体 `FUN_6f3b18e0`——接收者落点 `[bar+0x14c]`（同上）。
    MemText {
        /// 接收者落点槽（mem=`0x14c`）。
        receiver_off: usize,
    },
}

/// 资源条绑定态（ctor 三字段）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bind {
    /// 当前广播槽 `[条+0x150]`（ctor 0xc）。
    pub slot: i32,
    /// 布防旗 `[条+0x154]`（ctor 0）。
    pub armed: bool,
    /// FPS／内存文本体开关 `[条+0x144]`。
    pub show_fps_mem: bool,
}

impl Bind {
    /// ctor `FUN_6f383c30` 初值。
    pub const fn new() -> Self {
        Self {
            slot: CTOR_SLOT,
            armed: false,
            show_fps_mem: false,
        }
    }
}

impl Default for Bind {
    fn default() -> Self {
        Self::new()
    }
}

/// 容器监听槽表：(槽, 监听槽偏移) → 监听柄。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ListenerTable {
    slots: BTreeMap<(i32, u32), u32>,
}

impl ListenerTable {
    /// 读监听柄（未绑 ⇒ `None`）。
    pub fn get(&self, slot: i32, listen_off: u32) -> Option<u32> {
        self.slots.get(&(slot, listen_off)).copied()
    }
}

/// 广播体 `FUN_6f3b2860(资源条, 槽)`：同槽早返（返 `false`）；否则解绑旧槽
/// 六键、绑定新槽六键（监听柄＝建立助手产物）、写 `[条+0x150]`、四站刷新。
pub fn broadcast(
    bind: &mut Bind,
    listeners: &mut ListenerTable,
    slot: i32,
    handle: u32,
    out: &mut Vec<BindOp>,
) -> bool {
    if bind.slot == slot {
        return false;
    }
    let old = bind.slot;
    for b in BINDS.iter() {
        if listeners.slots.remove(&(old, b.listen_off)).is_some() {
            out.push(BindOp::Unbind {
                slot: old,
                unbind_va: b.unbind_va,
                key: b.key,
            });
        }
    }
    for b in BINDS.iter() {
        listeners.slots.insert((slot, b.listen_off), handle);
        out.push(BindOp::Bind {
            slot,
            bind_va: b.bind_va,
            code: b.code,
            key: b.key,
            listen_off: b.listen_off,
        });
    }
    bind.slot = slot;
    out.push(BindOp::RefreshStations);
    true
}

/// 单次 tick 的动作面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TickPlan {
    /// 本 tick 是否广播（仅首 tick）。
    pub broadcast: bool,
    /// 本 tick 是否追加 FPS／内存文本体。
    pub fps_mem: bool,
}

/// tick `FUN_6f3a4980`：`[条+0x154]`==0 ⇒ 置 1 并广播本机槽（宿主 +0x28
/// 字）；`[条+0x144]`≠0 ⇒ 追加 FPS／内存文本体。此后 tick 不触文本帧。
pub fn tick(
    bind: &mut Bind,
    listeners: &mut ListenerTable,
    local_slot: i32,
    handle: u32,
    out: &mut Vec<BindOp>,
) -> TickPlan {
    let broadcast = if bind.armed {
        false
    } else {
        bind.armed = true;
        broadcast(bind, listeners, local_slot, handle, out)
    };
    let fps_mem = bind.show_fps_mem;
    if fps_mem {
        out.push(BindOp::FpsText {
            receiver_off: FPS_RENDER_OFF,
        });
        out.push(BindOp::MemText {
            receiver_off: MEM_RENDER_OFF,
        });
    }
    TickPlan { broadcast, fps_mem }
}
