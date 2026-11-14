//! CGlueMgr 投递基体与观察者模型（E-0094：GlueEvent/deliver_event/slot4·5 基体+ObsNode/ObserverModel/RingLog16/modifier_state）。
use super::*;

/// CGlueMgr 事件结构投影（E-0094 ① 已知字段；未知字段不投影）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlueEvent {
    /// `+0x8` 事件键（观察者哈希桶键；派发命中时被节点 `+0xC` 载荷号
    /// 回写——E-0115 事实②定案，模型 `window::observer`〔E-0133〕）。
    pub key: u32,
    /// `+0xC` 分发宿主（槽4 基体写入）。
    pub host: usize,
    /// `+0x14` 掩码/种类位。
    pub mask_bits: u32,
    /// `+0x24` float 坐标。
    pub x: f32,
    /// `+0x28` float 坐标。
    pub y: f32,
}

impl Default for GlueEvent {
    fn default() -> Self {
        GlueEvent {
            key: 0,
            host: 0,
            mask_bits: 0,
            x: 0.0,
            y: 0.0,
        }
    }
}

/// 投递链宿主面（槽5/观察者哈希环境）。
///
/// 字节偏移不落码：`FUN_6f056300`（undefined4\* 视图：`this[1]`=+4 引用计数、
/// `this[2]`=+8 守卫、`*this`=+0 vt 自删）与 `FUN_6f056340`（char\* 视图：
/// byte+0 旗标 / byte+1 掩码 / ushort+2 计数 / int+4 桶表）对 +0/+4 互斥
/// ——e0104.md 未决⑥，以摘要字段名抽象承载。
pub trait GlueDelivery {
    /// 槽5 守卫：`this[2] != 0`（失败返 0，无副作用）。
    fn slot5_guard(&mut self) -> bool;
    /// `this[1]++`（引用计数，派发期间持有）。
    fn refcount_inc(&mut self);
    /// `this[1]--`；返回回落后的计数值（归零触发自删）。
    fn refcount_dec(&mut self) -> u32;
    /// 引用计数归零自删（`vt[0]` 析构，raw `(**(code**)*in_ECX)()`）。
    fn self_delete(&mut self);
    /// 观察者哈希派发 `FUN_6f056340(key, event)`（桶序遍历+回调+摘链/重排）。
    fn observer_walk(&mut self, key: u32, ev: &mut GlueEvent) -> bool;
}

/// 槽界判定：槽14-24=11 同形别名 thunk（E-0094 ①；槽号被丢弃）。
pub fn is_deliver_slot(slot: u16) -> bool {
    (targets::DELIVER_SLOT_FIRST..=targets::DELIVER_SLOT_LAST).contains(&slot)
}

/// 投递入口（槽14-24 别名 thunks 基类行为）：槽号丢弃 → 槽4 基体 → 槽5。
///
/// 槽界外调用是契约违例（raw 无此路径）：debug 断言，release 与 raw 同形
/// 直接路由。
pub fn deliver_event(
    host: &mut impl GlueDelivery,
    slot: u16,
    dispatch_host: usize,
    ev: &mut GlueEvent,
) {
    debug_assert!(is_deliver_slot(slot), "槽14-24 外无投递 thunk（E-0094 ①）");
    slot4_deliver_base(host, dispatch_host, ev);
}

/// 槽4 基体（`FUN_6f0991f0` raw：`*(event+0xC)=this` → `FUN_6f0562e0`：
/// `vt+0x14`（槽5）`( *(event+8), event )`——首参为键**值**非指针）。
///
/// 返回类型为单元：槽4/桥均为 void（raw `FUN_6f0991f0`/`FUN_6f0562e0` 无返回
/// 传播），槽5 返回值在基链内被丢弃。
pub fn slot4_deliver_base(host: &mut impl GlueDelivery, dispatch_host: usize, ev: &mut GlueEvent) {
    ev.host = dispatch_host;
    let key = ev.key; // FUN_6f0562e0 首参 = *(event+8)（值）
    slot5_dispatch_base(host, key, ev);
}

/// 槽5 基体（`FUN_6f056300` raw：守卫 `this[2]!=0` → `this[1]++` →
/// `FUN_6f056340(key,event)` → `this[1]--` → 归零则 `vt[0]` 自删 → 返派发值；
/// 守卫失败返 0）。
pub fn slot5_dispatch_base(host: &mut impl GlueDelivery, key: u32, ev: &mut GlueEvent) -> bool {
    if !host.slot5_guard() {
        return false;
    }
    host.refcount_inc();
    let dispatched = host.observer_walk(key, ev);
    if host.refcount_dec() == 0 {
        host.self_delete();
    }
    dispatched
}

/// 观察者回调脚本步（确定性模型的回调结果；`ReenterRegister` 模拟回调期间
/// 经槽2 注册面新增观察者——计数增长供 walk 收尾重排条件观测）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandlerOutcome {
    /// 仅返回值。
    Done(bool),
    /// 回调期间重入注册（count += 1）后返回。
    ReenterRegister(bool),
}

/// 观察者桶节点投影（raw 节点消费字段：`+4` 键 / `+8` handler 对象 /
/// `+0xC` 回写值；handler 空=消亡节点）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObsNode {
    /// 节点 `+4`（与事件键比对）。
    pub key: u32,
    /// 节点 `+0xC`（命中时回写事件 `+0x8` 键字段——值语义未决⑦）。
    pub value: u32,
    /// 节点 `+8` handler 对象（None=消亡节点，raw `node[+8]==0` 分支）。
    pub handler: Option<usize>,
}

/// 观察者哈希表确定性模型（`FUN_6f056340` 控制流转录；物理侵入式环形链以
/// 索引序 Vec 承载，遍历次序保持；字段偏移未决⑥不落码）。
#[derive(Debug, Clone, Default)]
pub struct ObserverModel {
    /// 旗标（char\*视图 byte+0）：true=摘链模式（消亡节点摘链释放），
    /// false=保留 + 收尾计数增长时重排。
    pub unlink_flag: bool,
    /// 槽5 守卫读数（`this[2]`，非 0 为过）。
    pub guard: u32,
    /// 引用计数（`this[1]`）。
    pub refcount: u32,
    /// 桶表（桶数=掩码；桶索引=`键&(掩码-1)`）。
    pub buckets: Vec<Vec<ObsNode>>,
    /// 观察者计数（ushort 视图；walk 中可被回调重入增长）。
    pub count: u16,
    /// 回调结果脚本（按回调发生序消费；耗尽按 false）。
    pub handler_results: VecDeque<HandlerOutcome>,
    /// 调用/效果记录（断言面）。
    pub calls: Vec<ObsCall>,
    /// 自删已发生。
    pub self_deleted: bool,
}

/// 观察者面调用/效果记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ObsCall {
    /// 槽5 守卫读取（结果）。
    Guard(bool),
    /// 引用计数自增。
    RefInc,
    /// 哈希派发入口（键）。
    Walk(u32),
    /// 观察者回调（handler 对象 id；实参=event，返回前可能已回写事件键）。
    Handler(usize),
    /// 消亡节点摘链。
    Unlink,
    /// 摘链后节点释放（`FUN_6f04d1f0`）。
    NodeFree,
    /// 收尾重排（`FUN_6f055fd0`；旗标==0 ∧ 计数增长）。
    Regrow,
    /// 引用计数回落（回落后的值）。
    RefDec(u32),
    /// 引用计数归零自删。
    SelfDelete,
}

impl GlueDelivery for ObserverModel {
    fn slot5_guard(&mut self) -> bool {
        let ok = self.guard != 0;
        self.calls.push(ObsCall::Guard(ok));
        ok
    }

    fn refcount_inc(&mut self) {
        self.refcount += 1;
        self.calls.push(ObsCall::RefInc);
    }

    fn refcount_dec(&mut self) -> u32 {
        self.refcount -= 1;
        self.calls.push(ObsCall::RefDec(self.refcount));
        self.refcount
    }

    fn self_delete(&mut self) {
        self.self_deleted = true;
        self.calls.push(ObsCall::SelfDelete);
    }

    fn observer_walk(&mut self, key: u32, ev: &mut GlueEvent) -> bool {
        self.calls.push(ObsCall::Walk(key));
        let saved_count = self.count;
        let mut any = false;
        if !self.buckets.is_empty() {
            let idx = (key & (self.mask().wrapping_sub(1))) as usize;
            let mut nodes = std::mem::take(&mut self.buckets[idx]);
            let mut i = 0;
            while i < nodes.len() {
                let node = nodes[i];
                match node.handler {
                    None => {
                        if self.unlink_flag {
                            // 摘链 + 节点引用计数回落 + 释放（raw 旗标==1 路）
                            self.calls.push(ObsCall::Unlink);
                            nodes.remove(i);
                            self.calls.push(ObsCall::NodeFree);
                            continue; // 已移除，不前进
                        }
                        // 旗标≠1：保留跳过（raw goto LAB_6f05646a）
                    }
                    Some(handler) => {
                        if node.key == key {
                            self.calls.push(ObsCall::Handler(handler));
                            ev.key = node.value; // *(event+0x8)=节点+0xC 值回写
                            let outcome = self
                                .handler_results
                                .pop_front()
                                .unwrap_or(HandlerOutcome::Done(false));
                            match outcome {
                                HandlerOutcome::ReenterRegister(ret) => {
                                    self.count += 1; // 重入注册（槽2 面）
                                    if ret {
                                        any = true; // 非 0 累积，不中断遍历
                                    }
                                }
                                HandlerOutcome::Done(ret) => {
                                    if ret {
                                        any = true;
                                    }
                                }
                            }
                        }
                    }
                }
                i += 1;
            }
            self.buckets[idx] = nodes;
        }
        // 收尾：旗标==0 ∧ 入环计数快照 < 当前计数 → 重排（raw FUN_6f055fd0）
        if !self.unlink_flag && saved_count < self.count {
            self.calls.push(ObsCall::Regrow);
        }
        any
    }
}

impl ObserverModel {
    /// 桶数（=掩码；不变量 `buckets.len() == 桶数`，raw 索引直落物理表）。
    pub fn mask(&self) -> u32 {
        self.buckets.len() as u32
    }
}

// ---------------------------------------------------------------------------
// 泵尾环形记录队列（E-0117 事实②：FUN_6f1536d0/6f1535a0/0x6f153620 机械层）
// ---------------------------------------------------------------------------

/// 泵尾环形记录队列机械层模型（E-0117 事实②；`evidence/summaries/
/// e0117-event-tail.txt` 指令级）。
///
/// 布局：16 槽 × 20B 五字段（+0/+4/+8/+0xC/+0x10）；`read_cursor`=
/// `[0x6fbdab7c]`（弹出推进）、`fill_bound`=`[0x6fbdab78]`（填充界，
/// 唯一推进方=压入体 `FUN_6f153650`〔E-0174 D7 定案，callers 唯一=
/// 引擎输入回调 `FUN_6f153710`；泵尾 `FUN_6f1536d0` 只追赶填充不动游标〕
/// ——泵外框业务命名归 harness）。
///
/// **未实现**（e0137.md 边界）：两游标与五字段的业务语义（帧值/退出
/// 请求命名）；`[0x6fbdaa18]` 写点（0x6f153700 附体）。机械层按指令级
/// 全转录，零猜测。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RingLog16 {
    /// 16 槽五字段记录（0x6fbdaa38 起）。
    pub slots: [[u32; targets::RING_FIELDS]; targets::RING_DEPTH as usize],
    /// 读游标 `[0x6fbdab7c]`。
    pub read_cursor: u32,
    /// 填充界 `[0x6fbdab78]`（写方=泵外框）。
    pub fill_bound: u32,
}

impl Default for RingLog16 {
    fn default() -> Self {
        RingLog16 {
            slots: [[0; targets::RING_FIELDS]; targets::RING_DEPTH as usize],
            read_cursor: 0,
            fill_bound: 0,
        }
    }
}

impl RingLog16 {
    /// 空判谓词 `0x6f153620`：`sete([读游标]==[填充界])`。
    pub fn is_empty(&self) -> bool {
        self.read_cursor == self.fill_bound
    }

    /// 字段填充 `FUN_6f1536d0(ecx=字段序, edx=值)`：读游标==填充界（空）
    /// →不写直返；否则**追赶填充**——从读游标起逐槽 `[槽+4+field*4]=值`
    /// （字段序 0-based 自第二字段：0→+4/1→+8/2→+0xC/3→+0x10），游标
    /// 推进（0xf→0 回绕）直到追平填充界。**不动两游标**。
    ///
    /// 泵尾 tag 调用形 `FUN_6f1536d0(3, [ebp-0x10])` = 写每槽第五字段。
    pub fn fill_field(&mut self, field: usize, value: u32) {
        debug_assert!(
            field < targets::RING_FIELDS - 1,
            "字段序域 0..=3（第一字段无写点在案）"
        );
        let mut idx = self.read_cursor;
        while idx != self.fill_bound {
            self.slots[idx as usize][1 + field] = value;
            idx = if idx == targets::RING_WRAP {
                0
            } else {
                idx + 1
            };
        }
    }

    /// 弹出 `FUN_6f1535a0`：空→`None`（五出参不动）；否则读游标槽五字段
    /// 依次出参、读游标推进（0xf→0 回绕；两路 raw 均返 1）→`Some`。
    pub fn pop(&mut self) -> Option<[u32; targets::RING_FIELDS]> {
        if self.is_empty() {
            return None; // raw xor eax,eax
        }
        let idx = self.read_cursor as usize;
        let out = self.slots[idx];
        self.read_cursor = if self.read_cursor == targets::RING_WRAP {
            0
        } else {
            self.read_cursor + 1
        };
        Some(out)
    }

    /// 直接压入 `FUN_6f153650`（E-0174 D7：填充界唯一推进方；callers 唯一=
    /// 引擎输入回调 `FUN_6f153710`——E-0094「压入体 0x6f153651 无静态引用」
    /// 未决收口=标签差一）。写入序逐指令：
    /// next=填充界（0xf→0 回绕，否则 +1）；next==读游标（满环）→先推进读
    /// 游标（**覆盖丢弃最旧记录**）；写槽五字段；填充界=next。
    ///
    /// 五字段载体：`+0/+4` = ECX/EDX 寄存器载（wndproc 调用点伪码全程无
    /// 重装载=入参 hwnd/msg；门后调用点的寄存器重装载不能排除——与
    /// e0174 未决②同族，调用方显式供给）；`+8/+0xC/+0x10` = 三栈参。
    pub fn push_record(&mut self, rec: [u32; targets::RING_FIELDS]) {
        let next = if self.fill_bound == targets::RING_WRAP {
            0
        } else {
            self.fill_bound + 1
        };
        if next == self.read_cursor {
            // 满环：先推进读游标（丢弃最旧），再覆盖写
            self.read_cursor = if self.read_cursor == targets::RING_WRAP {
                0
            } else {
                self.read_cursor + 1
            };
        }
        let idx = self.fill_bound as usize;
        self.slots[idx] = rec;
        self.fill_bound = next;
    }
}

// ---------------------------------------------------------------------------
// 修饰键两段体（E-0117 事实④尾：FUN_6f14d8b0 指令级）
// ---------------------------------------------------------------------------

/// 修饰键第一段：which→VK 映射（cmp/dec 链 0x6f14d8b0-cc；非法 which→
/// VK 0——**仍走第二段查询**，非早退）。
pub fn modifier_vk(which: u32) -> u32 {
    match which {
        0 => targets::MODIFIER_VK_CONTROL,
        1 => targets::MODIFIER_VK_SHIFT,
        2 => targets::MODIFIER_VK_MENU,
        _ => 0,
    }
}

/// 修饰键第二段：`GetKeyState(VK)` 高位带判定（`test cx,ax` 掩码 0xf000
/// → `setne`）。
pub fn modifier_state(keystate: i16) -> bool {
    (keystate & targets::KEYSTATE_MASK as i16) != 0
}
