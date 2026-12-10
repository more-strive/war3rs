//! 到期派发目标体与 comp 元数据（E-0250 增补四事实V／事实W／事实Y.4／Y.5；
//! 落码契约 C6／C7／C8／C9 消费；2026-11-26 B2 写码窗，纯消费零新取证）。
//!
//! asm 权威＝`evidence/summaries/e0250e-bodies-asm.txt`。
//!
//! **到期派发协议（事实W）**：队列模板族四实例，comp 条目所在队列＝类型 #1
//! （壳 0x6f0325e0／walker 0x6f036f10／弹环 0x6f035150／堆弹核 0x6f0320d0／
//! 派发 [`FN_DISPATCH_COMP`]／重插臂 [`FN_REINSERT_COMP`]）。选队
//! `FUN_6f1064a0(mgr,comp)`＝`[comp+0x14] bit31 ? &mgr+0x110 : &mgr+0xbc` ⇒
//! bit31 清＝时钟头 mgr+0x14＋请求队列 mgr+0xbc，两者都由 **GameTick 门体
//! `FUN_6f02efc0` 驱动、不切量子**（勘正候选 5）；bit31 置＝mgr+0x68＋
//! mgr+0x110，由 AsyncIdle 泵 `FUN_6f02eef0` 驱动（`t>299.0` 切量子）。
//! **WS3 族映射勘误交叉注记（E-0231 增补（WSIM-EV）§WS3）**：类型 #1＝族3
//! （Behavior main，mgr+0xBC——fire 体 0x6f037140）；类型 #2 带（mgr+0x68/
//! mgr+0x110）＝族2/族3 的 "(l)" 副本（AsyncIdle 泵）；四族全链表＝
//! `tick_consumers::WS3_FIRE_CHAIN`。
//!
//! **vt+0x48 目标体 `FUN_6f120440(comp,entry)`**：
//! `entry==[comp+0x1c]`→预步 [`prestep_f9d0`]；否则
//! `code=[entry+0x1c]`→`FUN_6f11e040`（**ECX 仍＝comp**：摘 `[comp+0x20]` 槽
//! 条目并置抑制位、清槽）→`FUN_6f1204b0(comp,code)`（监听者通知，记录如
//! [`ListenerRecord`]）——增补五事实 AE.2／勘正候选 18：第二支**不把
//! `[entry+0x1c]` 当对象指针**，它是事件码。**抛射体定时条目到期＝锚定＋速度
//! 清零＋挂后续请求，自身不重新施加一步**——再施加来自延迟对象
//! CMissileBounce 的 +0xBC 槽（`FUN_6f6b2480`，由其 +0xB4 更新体路由；见
//! [`super::motion_supply`]）。
//!
//! 适用范围（增补五事实 AD）：本模块各体属**弹道／驱动体的运动步进**（施加核
//! 静态可达面只在弹道族），不是引擎单位行走的还原口径——单位行走在路径带
//! （CLrPath 族每帧步进体；E-0250 增补六已取证，落码于
//! [`super::motion_walk`]）。
//!
//! 未闭（原样保留）：监听者 `[[agent+0x54]->vt+0x18](code,&记录)` 的目标体
//! （`FUN_6f03a3b0` 之后的后续）未转录——产品只记通知记录与计数；类型 #1
//! 时同步 0x6f034fd0／堆弹核 0x6f0320d0 与类型 #2 对应体归一化零差异
//! （事实 AE.4，逐句以在库 #2 体为准）。

use super::motion_angle::ANGLE_GATE_BITS;
use super::motion_exec::{
    ClockNode, EntrySlot, MotionCells, MotionComp, MotionProvider, MotionQueue, QueueEntry,
};
use super::motion_provider::AccelOutcome;
use super::softfloat::{soft_add, soft_sub};

// ===== C9 comp 类身份与字段锚（事实V；RTTI 直读） =====

/// 运动组件类 `NIpse::CBhPoProjectile` vftable（20 槽 +0x00..+0x48；COL
/// 0x6fa7157c、TD 0x6fb7ecac）。
pub const COMP_VFTABLE: u32 = 0x6f96_0af8;
/// 构造 0x6f0fbc40（调基类构造→写 vftable→清 +0x38..+0x64、+0x68/+0x6c=−1、
/// +0x74/+0x78=零元）。
pub const COMP_CTOR: u32 = 0x6f0f_bc40;
/// 基类 `NIpse::CPrBehavior` vftable（19 槽；+0x44=导入跳板 0x6f771134→
/// `MSVCR120!_purecall`）。
pub const COMP_BASE_VFTABLE: u32 = 0x6f96_01e4;
/// 基类构造。
pub const COMP_BASE_CTOR: u32 = 0x6f0f_c330;
/// 兄弟类 `NIpse::CBhPoBehavior` vftable。
pub const COMP_SIBLING_VFTABLE: u32 = 0x6f96_0a98;
/// 兄弟类 vt+0x48（槽18）体址（E-0231 增补（WSIM-EV）WS2 新锚＋**WS8 定谳＝
/// 单条 `ret 4` 空桩**——族2/3 comp 层 Behavior 基族到期回调占位空桩，真体
/// 仅 CBhPoProjectile〔[`COMP_VT_48`]〕；普查面＝
/// `world_runtime::world_sim_sub::dispatch48`）。零行为面＝如实（空桩无落码）。
pub const COMP_SIBLING_VT48: u32 = 0x6f10_2770;
/// vt+0x00。
pub const COMP_VT_00: u32 = 0x6f10_1eb0;
/// vt+0x04。
pub const COMP_VT_04: u32 = 0x6f10_0730;
/// vt+0x08。
pub const COMP_VT_08: u32 = 0x6f0f_ce30;
/// vt+0x0c 复位站（[`reset_station_vt0c`]）。
pub const COMP_VT_0C_RESET: u32 = 0x6f11_f730;
/// vt+0x10。
pub const COMP_VT_10: u32 = 0x6f11_e0c0;
/// vt+0x14。
pub const COMP_VT_14: u32 = 0x6f03_a750;
/// vt+0x18。
pub const COMP_VT_18: u32 = 0x6f03_a830;
/// vt+0x1c。
pub const COMP_VT_1C: u32 = 0x6f03_a970;
/// vt+0x20。
pub const COMP_VT_20: u32 = 0x6f11_e1a0;
/// vt+0x24 读档。
pub const COMP_VT_24_LOAD: u32 = 0x6f11_f8b0;
/// vt+0x28 存档（版本门 `vt+0x14()>=6001`）。
pub const COMP_VT_28_SAVE: u32 = 0x6f11_f7d0;
/// vt+0x2c。
pub const COMP_VT_2C: u32 = 0x6f03_a4c0;
/// vt+0x30。
pub const COMP_VT_30: u32 = 0x6f03_a8c0;
/// vt+0x34。
pub const COMP_VT_34: u32 = 0x6f03_a490;
/// vt+0x38。
pub const COMP_VT_38: u32 = 0x6f03_a8a0;
/// vt+0x3c。
pub const COMP_VT_3C: u32 = 0x6f0f_e980;
/// vt+0x40。
pub const COMP_VT_40: u32 = 0x6f0f_dfb0;
/// vt+0x44（以 this 调 FUN_6f120130→FUN_6f11fba0）。
pub const COMP_VT_44: u32 = 0x6f12_0520;
/// vt+0x48 到期目标体 [`vt48_dispatch`]。
pub const COMP_VT_48: u32 = 0x6f12_0440;

/// comp+0x14 旗；bit31=时间域选择位（判读候选 10，非定谳：置→AsyncIdle 域）。
pub const COMP_FLAG14_TIME_DOMAIN: u32 = 0x8000_0000;
/// comp+0x30 bit0=有效（`FUN_6f11ef20` 的 provider 解析门）。
pub const COMP_FLAG_VALID: u32 = 1;
/// comp+0x30 bit1=e4f0 态（[`state_4f0`] 置/清）。
pub const COMP_FLAG_STATE: u32 = 2;
/// comp+0x30 bit18 复位标（构造清零；vt+0x0c 复位站置位；预步按它走 e4f0(1,0,0)）。
pub const COMP_FLAG_RESET_MARK: u32 = 0x4_0000;
/// comp+0x1c 定时条目指针槽（FUN_6f11dfc0 存）。
pub const COMP_OFF_TIMER_ENTRY: u32 = 0x1c;
/// comp+0x20 后续请求条目指针槽（FUN_6f11df40 存）。
pub const COMP_OFF_SCHED_ENTRY: u32 = 0x20;
/// comp+0x24/+0x28 provider 句柄对。
pub const COMP_OFF_PROV_HANDLES: u32 = 0x24;
/// comp+0x30 旗。
pub const COMP_OFF_FLAGS30: u32 = 0x30;
/// comp+0x38/+0x3c OUT_A。
pub const COMP_OFF_OUT_A: u32 = 0x38;
/// comp+0x40/+0x44 现位镜像。
pub const COMP_OFF_CUR_MIRROR: u32 = 0x40;
/// comp+0x48/+0x4c z 域。
pub const COMP_OFF_Z: u32 = 0x48;
/// comp+0x50/+0x54 OUT_B 速度向量。
pub const COMP_OFF_OUT_B: u32 = 0x50;
/// comp+0x58 |v|。
pub const COMP_OFF_MAGNITUDE: u32 = 0x58;
/// comp+0x5c 角度。
pub const COMP_OFF_ANGLE: u32 = 0x5c;
/// comp+0x60/+0x64 快照。
pub const COMP_OFF_SNAPSHOT: u32 = 0x60;
/// comp+0x68/+0x6c 当前锚对（−1/−1=无效）。
pub const COMP_OFF_ANCHOR: u32 = 0x68;
/// comp+0x74 速度镜像。
pub const COMP_OFF_SPEED_MIRROR: u32 = 0x74;
/// comp+0x78 p4 镜像。
pub const COMP_OFF_P4_MIRROR: u32 = 0x78;

// ===== C8 条目布局与堆序（FUN_6f11e410；基=节点+4） =====

/// 条目 +0x04 due（堆键，f32）。
pub const ENTRY_OFF_DUE: u32 = 0x04;
/// 条目 +0x08 t′（重插间隔）。
pub const ENTRY_OFF_INTERVAL: u32 = 0x08;
/// 条目 +0x0c 队列（池宿主）。
pub const ENTRY_OFF_QUEUE: u32 = 0x0c;
/// 条目 +0x10 旗。
pub const ENTRY_OFF_FLAGS: u32 = 0x10;
/// 条目 +0x14 序号（平键裁决）。
pub const ENTRY_OFF_SERIAL: u32 = 0x14;
/// 条目 +0x18 comp。
pub const ENTRY_OFF_COMP: u32 = 0x18;
/// 条目 +0x1c argC（定时条目=0；后续请求条目=fourCC）。
pub const ENTRY_OFF_ARGC: u32 = 0x1c;
/// 旗 bit0=周期（派发后走重插臂、不池归还）。
pub const ENTRY_FLAG_PERIODIC: u32 = 1;
/// 旗 bit16=派发抑制（预步/重臂旧条目 `|=0x10000`）。
pub const ENTRY_FLAG_SUPPRESS: u32 = 0x1_0000;
/// 旗 bit17=在堆（入队 0x20000；弹出清）。
pub const ENTRY_FLAG_IN_HEAP: u32 = 0x2_0000;

/// 后续请求条目键 'e~jp'（`FUN_6f1203a0` 经 `FUN_6f11df40(comp,&零元,0x706a7e65)`；
/// 字节 65 7e 6a 70）。条目到期走 vt+0x48 第二支：以该键为事件码做监听者通知
/// （`FUN_6f03a3b0` 码集含它；增补五事实 AE.2）。
pub const KEY_FOLLOW_UP_EJP: u32 = 0x706a_7e65;
/// vt+0x48 目标体 `FUN_6f120440`（CBhPoProjectile vtable +0x48）。
pub const FN_VT48_TARGET: u32 = 0x6f12_0440;
/// 监听者通知体 `FUN_6f1204b0`（comp，code；RET 0x10）。
pub const FN_LISTENER_NOTIFY: u32 = 0x6f12_04b0;
/// 代理事件码过滤体 `FUN_6f03a3b0`（`[[prov+0x30]->vt+0x20]`；码∈码集→
/// `[[agent+0x54]->vt+0x18](code,&记录)`）。
pub const FN_AGENT_EVENT_FILTER: u32 = 0x6f03_a3b0;

// ===== C7 驱动归属与派发函数锚（事实W） =====

/// comp 队列（类型 #1）的派发函数（勘正候选 4：库里旧记 0x6f037190 是类型
/// #2 的派发体，两者协议同为 vt+0x48）。
pub const FN_DISPATCH_COMP: u32 = 0x6f03_7140;
/// 类型 #1 重插臂。
pub const FN_REINSERT_COMP: u32 = 0x6f03_64c0;
/// 类型 #2（时钟头 mgr+0x14／mgr+0x68 族）派发体。
pub const FN_DISPATCH_CLOCK_FAMILY: u32 = 0x6f03_7190;
/// 类型 #1 壳（thiscall，t*）。
pub const FN_SHELL_COMP: u32 = 0x6f03_25e0;
/// 类型 #1 walker。
pub const FN_WALKER_COMP: u32 = 0x6f03_6f10;
/// 管理器单例。
pub const MOTION_MANAGER: u32 = 0x6fbc_5fb0;
/// 管理器 +0x14 时钟头（bit31 清域）。
pub const MGR_OFF_CLOCK_DEFAULT: u32 = 0x14;
/// 管理器 +0x68 时钟头（bit31 置域）。
pub const MGR_OFF_CLOCK_REALTIME: u32 = 0x68;
/// 管理器 +0xbc 请求队列（comp 默认队列；GameTick 门体驱动、不切量子）。
pub const MGR_OFF_QUEUE_DEFAULT: u32 = 0xbc;
/// 管理器 +0x110 请求队列（comp bit31 置域；AsyncIdle 泵驱动）。
pub const MGR_OFF_QUEUE_REALTIME: u32 = 0x110;
/// GameTick 门体（调四壳；默认 comp 队列只由它驱动）。
pub const FN_GAME_TICK_DOOR: u32 = 0x6f02_efc0;
/// AsyncIdle 到期批处理泵（`t>299.0` 切量子）。
pub const FN_ASYNC_IDLE_PUMP: u32 = 0x6f02_eef0;

// ===== C6 预步与 vt+0x48 目标体 =====

/// FUN_6f11e4f0（ECX=comp，on，detachTimer，detachSched；RET 0xc）：
/// `on≠0`→按两标志摘 +0x1c/+0x20 链并 `[comp+0x30]|=2`；`on==0`→`&=~2`。
pub fn state_4f0(
    comp: &mut MotionComp,
    on: bool,
    detach_timer: bool,
    detach_sched: bool,
    queue: &mut MotionQueue,
) {
    if !on {
        comp.state_30 &= !COMP_FLAG_STATE;
        return;
    }
    if detach_timer {
        super::motion_exec::prestep_detach(comp, queue); // FUN_6f11e060
    }
    if detach_sched {
        detach_sched_e040(comp, queue); // FUN_6f11e040
    }
    comp.state_30 |= COMP_FLAG_STATE;
}

/// FUN_6f11e040（ECX=obj）：`e=[obj+0x20]≠0→e->flags|=0x10000、[obj+0x20]=0`；
/// 返回 e（产品=条目 serial）。
pub fn detach_sched_e040(comp: &mut MotionComp, queue: &mut MotionQueue) -> Option<u32> {
    match comp.sched_entry.take() {
        Some(serial) => {
            if let Some(e) = queue.entry_mut_by_serial(serial) {
                e.flags |= ENTRY_FLAG_SUPPRESS;
            }
            Some(serial)
        }
        None => None,
    }
}

/// FUN_6f1203a0（ECX=comp）：`[comp+0x20]==0→FUN_6f11df40(comp,&零元,'e~jp')`
/// 惰建后续请求（due=`软加(last,max(零元,1e-4))`、t′=1e-4、argC=键）；返回
/// 新建条目 serial，已挂→None。
pub fn ensure_follow_up_3a0(
    comp_id: u32,
    comp: &mut MotionComp,
    queue: &mut MotionQueue,
    cells: &MotionCells,
) -> Option<u32> {
    if comp.sched_entry.is_some() {
        return None;
    }
    let serial = queue.request_follow_up(comp_id, cells.zero_cell, KEY_FOLLOW_UP_EJP);
    comp.sched_entry = Some(serial);
    Some(serial)
}

/// 预步 FUN_6f11f9d0 的结局。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PrestepOutcome {
    /// 门过（`[comp+0x1c]≠0`）；false=其余字段全空。
    pub ran: bool,
    /// 旧条目被置抑制位并摘链（`FUN_6f11e060` 的 e 非空）。
    pub detached: bool,
    /// `[comp+0x30]&0x40000` 支走了 `FUN_6f11e4f0(comp,1,0,0)`。
    pub reset_mark_state_on: bool,
    /// `FUN_6f11ef20(comp,0)` 返回 provider（产品=调用方给定的在否）。
    pub provider_present: bool,
    /// `bf30(prov,{−vx,−vy},1)` 的 ce30 结局与再锚定基点。
    pub accel: Option<(AccelOutcome, [f32; 2])>,
    /// `FUN_6f1203a0` 新建的后续请求条目 serial。
    pub follow_up_created: Option<u32>,
}

impl Default for PrestepOutcome {
    fn default() -> Self {
        Self {
            ran: false,
            detached: false,
            reset_mark_state_on: false,
            provider_present: false,
            accel: None,
            follow_up_created: None,
        }
    }
}

/// 预步 FUN_6f11f9d0（ECX=comp；fba0 头无条件调用，门在体内）。
///
/// `[comp+0x1c]!=0` 才做：`FUN_6f11e060`（旧条目 `|=0x10000`、`[comp+0x1c]=0`）
/// →`[comp+0x30]&0x40000` 时 `FUN_6f11e4f0(comp,1,0,0)`→
/// `prov=FUN_6f11ef20(comp,0)`，非 NULL 时软减 `{0−vx,0−vy}`→
/// `FUN_6f10bf30(prov,&{−vx,−vy},1)`（再锚定＋速度清零）→`FUN_6f1203a0(comp)`。
pub fn prestep_f9d0(
    comp_id: u32,
    comp: &mut MotionComp,
    prov: Option<&mut MotionProvider>,
    queue: &mut MotionQueue,
    node: &ClockNode,
    cells: &MotionCells,
) -> PrestepOutcome {
    let mut out = PrestepOutcome::default();
    if comp.timer_entry.is_none() {
        return out;
    }
    out.ran = true;
    out.detached = super::motion_exec::prestep_detach(comp, queue);
    if comp.state_30 & COMP_FLAG_RESET_MARK != 0 {
        state_4f0(comp, true, false, false, queue);
        out.reset_mark_state_on = true;
    }
    if let Some(p) = prov {
        out.provider_present = true;
        let delta = [
            soft_sub(cells.zero_cell, p.vel[0]),
            soft_sub(cells.zero_cell, p.vel[1]),
        ];
        out.accel = Some(p.reanchor_accel(delta, true, node, cells));
    }
    out.follow_up_created = ensure_follow_up_3a0(comp_id, comp, queue, cells);
    out
}

/// `FUN_6f1204b0` 栈构监听者记录（记录基＝`[ebp−0x30]`，跨 +0x00..+0x28 共
/// 11 dword；asm 写站直录——增补五事实 AE.2）。
///
/// 事实 AE.2 记作八字段 `{comp+0xc, comp+0x10, code, provider, 0, 0, −1, −1}`；
/// asm 写站实为 9 处：+0x10／+0x14 由 `xorps xmm0,xmm0`＋`movdqu` 置零，
/// **+0x18／+0x1c 未写**（栈残值，不建模、不入比对），+0x20 写 0，+0x24／
/// +0x28 写 −1。经 `[[prov+0x30]->vt+0x20](&记录)` 传出；`FUN_6f03a3b0` 读
/// 记录 +8（事件码）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ListenerRecord {
    /// +0x00＝`[comp+0xc]`（CPrBehavior 基类字；构造清零，写方未取）。
    pub comp_word_c: u32,
    /// +0x04＝`[comp+0x10]`（同上）。
    pub comp_word_10: u32,
    /// +0x08＝事件码（`FUN_6f120440` 的 EDX 实参＝`[entry+0x1c]`）。
    pub code: u32,
    /// +0x0c＝provider（`FUN_6f11ef20(comp,0)` 的返回非空才有记录；产品=在否）。
    pub provider_present: bool,
    /// +0x10／+0x14＝`{0, 0}`。
    pub zero_10_14: [u32; 2],
    /// +0x20＝0（+0x18／+0x1c 未写，不在本结构内）。
    pub zero_20: u32,
    /// +0x24／+0x28＝`{−1, −1}`。
    pub neg1_24_28: [u32; 2],
}

/// `FUN_6f120440`（CBhPoProjectile vt+0x48；ECX=comp，entry；RET 4）的结局。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Vt48Outcome {
    /// `entry==[comp+0x1c]`：预步 FUN_6f11f9d0。
    Prestep(PrestepOutcome),
    /// 否则（第二支）：`code=[entry+0x1c]`→`FUN_6f11e040`（ECX 仍＝comp：摘
    /// `[comp+0x20]` 槽条目、置抑制位、清槽）→`FUN_6f1204b0(comp,code)`
    /// （`prov` 在场且 `[prov+0x30]` 非空时发一条记录；`notify=None`=未发）。
    /// `'e~jp'` 后续请求条目到期即走此支。
    DetachNotify {
        /// `FUN_6f11e040` 摘下的条目 serial（槽空=None）。
        detached: Option<u32>,
        /// 发出的监听者记录。
        notify: Option<ListenerRecord>,
    },
}

/// vt+0x48 目标体 FUN_6f120440 全式（增补四 C6＋增补五 C16）。
pub fn vt48_dispatch(
    entry: &QueueEntry,
    comp_id: u32,
    comp: &mut MotionComp,
    prov: Option<&mut MotionProvider>,
    queue: &mut MotionQueue,
    node: &ClockNode,
    cells: &MotionCells,
) -> Vt48Outcome {
    // cmp esi,[edi+0x1c]：条目指针＝comp+0x1c 槽（产品=条目 serial 身份）。
    if comp.timer_entry == Some(entry.serial) {
        return Vt48Outcome::Prestep(prestep_f9d0(comp_id, comp, prov, queue, node, cells));
    }
    // mov esi,[entry+0x1c]（事件码）；call FUN_6f11e040 时 ECX 仍＝comp。
    let detached = detach_sched_e040(comp, queue);
    // FUN_6f1204b0(comp,code)：prov=FUN_6f11ef20(comp,0)；空→不发。
    let notify = prov.filter(|p| p.listener_present).map(|p| {
        p.listener_notify_count += 1;
        ListenerRecord {
            comp_word_c: comp.word_c,
            comp_word_10: comp.word_10,
            code: entry.argc,
            provider_present: true,
            zero_10_14: [0, 0],
            zero_20: 0,
            neg1_24_28: [u32::MAX; 2],
        }
    });
    Vt48Outcome::DetachNotify { detached, notify }
}

// ===== 条目身份与重插臂（FUN_6f11dfc0／6f11df40／6f0364c0） =====

impl MotionQueue {
    /// 条目按 serial 身份查（comp+0x1c／+0x20 指针槽的产品承载）。
    pub fn entry_by_serial(&self, serial: u32) -> Option<&QueueEntry> {
        self.entries.iter().find(|e| e.serial == serial)
    }

    /// 条目按 serial 身份可变查。
    pub fn entry_mut_by_serial(&mut self, serial: u32) -> Option<&mut QueueEntry> {
        self.entries.iter_mut().find(|e| e.serial == serial)
    }

    /// FUN_6f11dfc0（定时条目，存 `[comp+0x1c]`）：旧条目 `|=0x10000`（在队
    /// 才标记；池节点语义零效果）→`t′=max(t,1e-4)`→`serial++`→
    /// `due=软加(last,t′)`→入队。返回新条目 serial。
    pub fn re_arm_timer(&mut self, old_serial: Option<u32>, comp: u32, t: f32) -> u32 {
        if let Some(e) = old_serial.and_then(|s| self.entry_mut_by_serial(s)) {
            e.flags |= ENTRY_FLAG_SUPPRESS;
        }
        let idx = self.re_arm(None, comp, t);
        self.entries[idx].serial
    }

    /// FUN_6f11df40（后续请求条目，存 `[comp+0x20]`）：与 dfc0 44 条仅差两处
    /// 槽位——旧 +0x20 条目 `|=0x10000`、新条目 argC=键。返回新条目 serial。
    pub fn request_follow_up(&mut self, comp: u32, t: f32, key: u32) -> u32 {
        let t_prime = if super::motion_exec::FLUSH_EPS > t {
            super::motion_exec::FLUSH_EPS
        } else {
            t
        };
        self.enqueue(comp, t_prime, key, EntrySlot::Sched).1
    }

    /// 重插臂 FUN_6f0364c0（类型 #1；this=队列，entry；RET 4）：
    /// `due′=软加(queue.last, entry.t′)`→写键；`flags=(flags&~0x10000)|0x20000`；
    /// `FUN_6f032700` 入堆。返回 due′。
    pub fn reinsert_364c0(&mut self, entry: &mut QueueEntry) -> f32 {
        let due = soft_add(self.last, entry.interval);
        entry.due = due;
        entry.flags = (entry.flags & !ENTRY_FLAG_SUPPRESS) | ENTRY_FLAG_IN_HEAP;
        let idx = self
            .entries
            .partition_point(|e| (e.due, e.serial) < (entry.due, entry.serial));
        self.entries.insert(idx, *entry);
        if due < self.next_due {
            self.next_due = due;
        }
        due
    }
}

// ===== C9 复位站 vt+0x0c（FUN_6f11f730） =====

/// 复位站结局。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResetStationOutcome {
    /// 首调 `FUN_6f11e080(arg)`（体在产物，未逐句——登记不建模）。
    pub callee_6f11e080_invoked: bool,
    /// `[comp+0x30] |= 0x40000`。
    pub reset_mark_set: bool,
}

/// 复位站 FUN_6f11f730（ECX=comp，arg；RET 4；CBhPoProjectile vt+0x0c）：
/// `FUN_6f11e080(arg)`→`+0x50/+0x54=0`→`+0x40/+0x44`＝其拷贝→`+0x48=0`→
/// `+0x60/+0x5c/+0x58/+0x4c=零元`→`+0x64=0`→`+0x6c/+0x68=−1`→
/// `+0x78/+0x74=零元`→`[this+0x30]|=0x40000`。
pub fn reset_station_vt0c(comp: &mut MotionComp, zero_cell: f32) -> ResetStationOutcome {
    comp.out_b = [0.0; 2];
    comp.cur_mirror = comp.out_b;
    comp.z_basis = 0.0;
    comp.snap_slots[0] = zero_cell;
    comp.angle = zero_cell;
    comp.v_magnitude = zero_cell;
    comp.z_target = zero_cell;
    comp.snap_slots[1] = 0.0;
    comp.anchor_current = [u32::MAX; 2];
    comp.p4_mirror = zero_cell;
    comp.speed_mirror = zero_cell;
    comp.state_30 |= COMP_FLAG_RESET_MARK;
    ResetStationOutcome {
        callee_6f11e080_invoked: true,
        reset_mark_set: true,
    }
}

/// 角度门比较数（C2：`angle_of` 与 acos 核同门）。
pub const ANGLE_GATE: u32 = ANGLE_GATE_BITS;
