//! 精灵事件核（E-0336 事实①；UANIM-3 消费——2026-12-06，对局线）。
//!
//! 证据契约（摘要 B1–B6、I3 pins；附录 U1／U4／U9 执行读数）：
//! - **事件对象**＝CSpriteUber_ 内联 0x20 步结构，ctor `FUN_6f180800` 内联构造 9 个（kind0..8）并经
//!   `FUN_6f18e8c0` 注册进事件表 `[精灵+0x10][kind*4]`：+0xd 旗字节（bit0 有序表族、值 2＝派发路选择、值 4＝已登记、
//!   值 8＝setter 变更标）——ctor 旗 kind0＝1、**kind8＝2**、余 0；+0x10 回调、+0x14 上下文、+0x18 浮点、+0x1c cur。
//!   kind8 结果槽初值 −1（站 0x6f180b21）；kind7 结果槽初值 1.0f 位型（站 0x6f180aa9）。余 kind 本面不登记不派发。
//! - **登记** `FUN_6f18edb0(精灵, edx=kind, (回调, 上下文, 浮点))`→`FUN_6f18ecd0`：`[对象+0xd]|=4`、+0x10/+0x14/+0x18 写入。
//!   旗&1 者另入有序表 `FUN_6f18ee20`（kind0 族；不建模）。
//! - **派发** `FUN_6f18ea90(精灵, edx=kind, &out12)`→派发核 `FUN_6f18e5d0`：旗&4 未置 ⇒ 跳过；否则按旗&2 分路——
//!   **值 2（槽 2 体 `FUN_6f187610`）＝调回调（ecx=上下文、edx=&栈局部 cur〔初值取记录 +0x1c〕）后不回写**；
//!   **0（槽 1 体 `FUN_6f187420`）＝回调后经槽 3 setter `FUN_6f184be0` 回写**（值变 ⇒ 置变更标、记录 cur←局部值）；
//!   回调后清登记位 4（**一次性**）。出参三字只写首字＝记录 cur（+0x20/+0x24 不动）。
//! - **旧派发包装** `FUN_6f18ead0(精灵, edx=kind)`：局部槽清零后走派发核，返回出参首字（＝派发后记录 cur）。
//! - 派发核传给回调的浮点实参＝核内清零的栈槽（恒 0.0f），与登记时写入 +0x18 的浮点无关（本面回调不读它）。
//!
//! 边界（如实，未证处不外推）：有序表链结构不建模（插入条件判定已落——[`ordered_table_insert_required`]，
//! e0336.md 增补（一）Q7 T8 定谳）、kind0–6／9 以外的事件族用途不建模；回调体只承载本面登记过的五种
//! （站立切换／行走切换／两走速查询体）与地址身份登记（体未登记——派发只留审计事件）。

use super::media::UnitMedia;
use super::{AnimSideEvent, UnitAnim};

/// 事件对象数（kind0..8）。
pub const EVENT_KINDS: usize = 9;

/// 旗字节值 1：有序表族（ctor 仅 kind0；登记时另入有序表——不建模）。
pub const EVENT_FLAG_ORDERED_TABLE: u8 = 0x01;
/// 旗字节值 2：派发路选择（槽 2＝回调不回写；ctor 仅 kind8）。
pub const EVENT_FLAG_NO_WRITEBACK: u8 = 0x02;
/// 旗字节值 4：已登记（派发后清——一次性）。
pub const EVENT_FLAG_REGISTERED: u8 = 0x04;
/// 旗字节值 8：setter 变更标（槽 3 setter 写入且值变时置）。
pub const EVENT_FLAG_SETTER_CHANGED: u8 = 0x08;

/// kind 1：击杀事件族回调 `FUN_6f67f540`（经登记包装 `FUN_6f18ecb0`）。
pub const EVENT_KIND_KILL_AUX: u8 = 1;
/// kind 4：击杀回调 `FUN_6f67f510`（经登记包装 `FUN_6f18eb80`）。
pub const EVENT_KIND_KILL: u8 = 4;
/// kind 7：走速查询（`FUN_6f677d50` 登记）。
pub const EVENT_KIND_WALK_SPEED: u8 = 7;
/// kind 8：行走↔站立切换。
pub const EVENT_KIND_SWITCH: u8 = 8;

/// 结果槽（+0x1c）初值（I2：首派发回调收到的 cur＝−1；kind8）。
pub const EVENT_RESULT_INITIAL: i32 = -1;
/// kind7 结果槽初值＝1.0f 位型（站 0x6f180aa9；T7）。
pub const EVENT_RESULT_INITIAL_WALK_SPEED: i32 = 0x3f80_0000;
/// 重发体 `FUN_6f677dd0` 的停止值（派 kind8 返回 −2 ⇒ 不重发）。
pub const EVENT_REISSUE_STOP: i32 = -2;

/// 有序表插入体（kind0 族；e0336.md 增补（一）Q7——T8 定谳）。
pub const FN_ORDERED_INSERT: u32 = 0x6f18_ee20;
/// 有序表插入条件判定体尾段（`FUN_6f18ecd0`）。
pub const FN_ORDERED_GATE_BODY: u32 = 0x6f18_ecd0;
/// 有序表双链根偏移（`[owner+0x14]`）与头走查起（`[owner+0x1c]`；比较域＝对象 `+0x18` 浮点，降序）。
pub const ORDERED_TABLE_ROOT_OFFSET: u32 = 0x14;
pub const ORDERED_TABLE_HEAD_OFFSET: u32 = 0x1c;
pub const ORDERED_TABLE_FLOAT_OFFSET: u32 = 0x18;

/// 登记体 `FUN_6f18edb0`（经 `FUN_6f18ecd0`）。
pub const FN_EVENT_REGISTER: u32 = 0x6f18_edb0;
/// 登记体本体 `FUN_6f18ecd0`。
pub const FN_EVENT_REGISTER_BODY: u32 = 0x6f18_ecd0;
/// 派发（带 out12）`FUN_6f18ea90`。
pub const FN_EVENT_DISPATCH: u32 = 0x6f18_ea90;
/// 旧派发包装 `FUN_6f18ead0`（返回 cur）。
pub const FN_EVENT_DISPATCH_OLD: u32 = 0x6f18_ead0;
/// 派发核 `FUN_6f18e5d0`。
pub const FN_EVENT_CORE: u32 = 0x6f18_e5d0;
/// 槽 2 体（回调不回写）`FUN_6f187610`。
pub const FN_EVENT_CALL_ONLY: u32 = 0x6f18_7610;
/// 槽 3 setter `FUN_6f184be0`。
pub const FN_EVENT_SETTER: u32 = 0x6f18_4be0;

/// 登记为精灵事件回调的体。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventCallback {
    /// 站立切换回调 `FUN_6f64c6a0`。
    StandSwitch,
    /// 行走切换回调 `FUN_6f64c780`。
    WalkSwitch,
    /// 走速查询·等速形 `FUN_6f67f1e0`。
    SpeedQueryEqual,
    /// 走速查询·混合形 `FUN_6f67f270`。
    SpeedQueryMixed,
    /// 以地址身份登记的回调（体未登记）：派发只留审计事件，不写结果槽。
    Opaque(u32),
    /// 探针替身回调（写 `*cur`）：槽 2／槽 1 回写差的机械验证用（摘要 B5）。
    #[doc(hidden)]
    WritesCur(i32),
}

/// 精灵事件对象（内联 0x20 步结构的消费面形）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpriteEvent {
    /// `+0xd` 旗字节。
    pub flags: u8,
    /// `+0x10` 回调（登记写入；`None`＝未写）。
    pub callback: Option<EventCallback>,
    /// `+0x18` 浮点（登记写入；登记前无语义）。
    pub float_arg: f32,
    /// `+0x1c` 结果槽 cur。
    pub cur: i32,
}

impl SpriteEvent {
    /// ctor `FUN_6f180800` 的内联初值：旗字节 kind0＝1、kind8＝2、余 0；结果槽 kind7＝1.0f 位型、kind8＝−1。
    pub const fn new(kind: u8) -> Self {
        let flags = match kind {
            0 => EVENT_FLAG_ORDERED_TABLE,
            8 => EVENT_FLAG_NO_WRITEBACK,
            _ => 0,
        };
        let cur = match kind {
            EVENT_KIND_WALK_SPEED => EVENT_RESULT_INITIAL_WALK_SPEED,
            _ => EVENT_RESULT_INITIAL,
        };
        Self {
            flags,
            callback: None,
            float_arg: 0.0,
            cur,
        }
    }
}

/// 派发出参 out12 `{+0x1c, +0x20, +0x24}`：派发核只写首字。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventOut {
    pub words: [u32; 3],
}

impl EventOut {
    pub const fn from_cur(cur: i32) -> Self {
        Self {
            words: [cur as u32, 0, 0],
        }
    }
}

/// 有序表插入条件（e0336.md 增补（一）Q7——T8 定谳；`FUN_6f18ecd0` 尾段
/// `test [记录+0xd],1; jne →FUN_6f18ee20; test 回调,回调; je 跳`）＝**旗 bit0 ∨ 回调≠0**。
/// 命中 ⇒ 另入有序表 `FUN_6f18ee20`（按 `+0x18` 浮点降序插于首个 ≤ 者，双链根 `[owner+0x14]`、
/// 头走查起 `[owner+0x1c]`）。回调≠0 以登记回调在场承载（`Option` 有值；地址身份回调含地址 0 的
/// `Opaque` 形在产品无构造点）。表本体（链结构）不建模——本面只落判定。
pub fn ordered_table_insert_required(flags: u8, callback: Option<EventCallback>) -> bool {
    flags & EVENT_FLAG_ORDERED_TABLE != 0 || callback.is_some()
}

/// 一次派发的读数：是否进了回调、出参。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventDispatch {
    /// 登记位在（进了派发路——回调为空时也算）。
    pub ran: bool,
    pub out: EventOut,
}

impl UnitAnim {
    /// 事件对象（只读）。
    pub fn event(&self, kind: u8) -> &SpriteEvent {
        &self.events[usize::from(kind)]
    }

    /// 登记体 `FUN_6f18edb0(精灵, kind, 回调, 上下文, 浮点)`：`[对象+0xd]|=4`、写回调与浮点（上下文恒为单位）。
    pub fn register_event(&mut self, kind: u8, callback: EventCallback, float_arg: f32) {
        let ev = &mut self.events[usize::from(kind)];
        ev.flags |= EVENT_FLAG_REGISTERED;
        ev.callback = Some(callback);
        ev.float_arg = float_arg;
    }

    /// 登记位是否在（事件对象 `+0xd & 4`）。
    pub fn event_registered(&self, kind: u8) -> bool {
        self.event(kind).flags & EVENT_FLAG_REGISTERED != 0
    }

    /// 槽 3 setter `FUN_6f184be0(对象, &cur)`：值变 ⇒ 置变更标并写记录 cur；值未变不动。
    pub fn set_event_cur(&mut self, kind: u8, cur: i32) {
        let ev = &mut self.events[usize::from(kind)];
        if ev.cur != cur {
            ev.flags |= EVENT_FLAG_SETTER_CHANGED;
            ev.cur = cur;
        }
    }

    /// 派发 `FUN_6f18ea90(精灵, kind, &out12)`：登记位未置 ⇒ 不进回调、出参首字＝记录 cur；否则按旗字节值 2 分路
    /// （值 2＝回调不回写；0＝回调后经 setter 回写），回调后清登记位（一次性）。
    pub fn dispatch_event(&mut self, media: &UnitMedia, kind: u8) -> EventDispatch {
        let ev = &self.events[usize::from(kind)];
        if ev.flags & EVENT_FLAG_REGISTERED == 0 {
            return EventDispatch {
                ran: false,
                out: EventOut::from_cur(ev.cur),
            };
        }
        let no_writeback = ev.flags & EVENT_FLAG_NO_WRITEBACK != 0;
        let callback = ev.callback;
        // 栈局部 cur（初值取记录 +0x1c）。
        let mut local = ev.cur;
        self.run_event_callback(media, kind, callback, &mut local);
        if !no_writeback {
            self.set_event_cur(kind, local);
        }
        self.events[usize::from(kind)].flags &= !EVENT_FLAG_REGISTERED;
        EventDispatch {
            ran: true,
            out: EventOut::from_cur(self.events[usize::from(kind)].cur),
        }
    }

    /// 旧派发包装 `FUN_6f18ead0(精灵, kind)`：走派发核，返回出参首字（＝派发后记录 cur）。
    pub fn dispatch_event_cur(&mut self, media: &UnitMedia, kind: u8) -> i32 {
        self.dispatch_event(media, kind).out.words[0] as i32
    }

    /// 回调体分派（ecx＝单位、edx＝&局部 cur、浮点实参＝0.0f）。
    fn run_event_callback(
        &mut self,
        media: &UnitMedia,
        kind: u8,
        callback: Option<EventCallback>,
        local: &mut i32,
    ) {
        let Some(callback) = callback else {
            return;
        };
        match callback {
            // 两切换回调的槽请求只作用于队列／审计事件，不回写 cur（原版经 edx 间接可写，此处两体不写）。
            EventCallback::StandSwitch => {
                self.stand_switch(media, *local);
            }
            EventCallback::WalkSwitch => {
                self.walk_switch(media, *local);
            }
            // 查询体把 edx 当出参指针：先写默认 [unit+0x300]，覆写臂见 switch。
            EventCallback::SpeedQueryEqual => {
                *local = self.speed_query_equal(media).to_bits() as i32;
            }
            EventCallback::SpeedQueryMixed => {
                *local = self.speed_query_mixed(media).to_bits() as i32;
            }
            EventCallback::Opaque(callback) => self
                .side_events
                .push(AnimSideEvent::OpaqueDispatch { kind, callback }),
            EventCallback::WritesCur(value) => *local = value,
        }
    }
}
