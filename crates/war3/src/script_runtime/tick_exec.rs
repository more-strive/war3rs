//! GameTick 执行域——JASS/Trigger/Timer 三面真实消费链接线
//! （E-0231 事实G/J/K+E-0211 增补P/Q 消费，2026-11-16 刀2，纯消费零新取证）。
//!
//! **执行链（每一环证据闭合，全锚）**：
//! JASS 脚本 0x15 native（[`TickExecCore`] 桥）→ CreateTrigger/
//! TriggerAddAction（E-0211 增补M 对象域）→ TriggerRegisterTimerEvent
//! （FUN_6f25cce0→FUN_6f0437e0(timeout,**0x80204**,trigger,periodic,0)=源
//! 代理订阅原语——增补P M②）/CreateTimer/TimerStart（FUN_6f22c070 双通道：
//! handlerFunc 登记+[timer+0x44] 排程+**0x80204 自订阅**——E-0231 事实K）→
//! 族1 节点（due=now+timeout、periodic=bit0、[node+0x18]=分发站宿主）→
//! **GameTick 泵** [`TickExecDomain::on_game_tick`]（桩 FUN_6f34d430→门
//! FUN_6f02efc0 `[DAT_6fbb82bc+0x38]==0`→四步 walker→步进体四族同形→
//! 族1 fire 体 FUN_6f0370f0 `[node+0x18] vt+0xc 槽3`——E-0231 事实G/J、
//! walker 定谳=E-0211 增补Q）→ 分发站 FUN_6f27b0b0（ctx 四压
//! {2,4,**5=源句柄**,6=键−0x80200}）→ 点火体 FUN_6f27c020（++→+0x64 kind
//! 门→聚合器→TEST→++→动作环）→ 条件聚合（M① 真执行——见
//! [`crate::script_runtime::trigger_host::TriggerHost::aggregate`]）→
//! 动作环 FUN_6f27a5e0（链表走序+虚调槽 7 同步执行+返回值不收集——M④）→
//! JASS 函数经**帧栈**（0x16/0x27/0x08——增补L）真实执行（每调用独立
//! op 预算=FUN_6f7f1a20 调用局部计数同形）；动作内 GetExpiredTimer 经
//! **ctx 槽 5 读回**（0x6f1e2410 双路的会话参槽路——E-0231 事实K）。
//!
//! **注册族 21 全桥（增补P M②）**：其余 20 名走 registry 注册链 ①型门/
//! ③值域门（枚举实参位按 NATIVE_TABLE 签名机械定位——`enum_arg_index`）/
//! ⑤记录，返回 Hevent 句柄（`FUN_6f2651d0` 产品面=基+注册序）；②④步源
//! 对象挂接（`FUN_6f0437e0` 源 vt 槽2——源域未建模）不实现=注册记录形。
//! GameStateEvent 固定键 0x80268（E-0231 §8：VM 写监视回调 B 激发）与
//! TimerEvent 0x80204 同构配对；其余对象参数族键=源侧对象。分发仍
//! **只显式**（无自主触发面）；TriggerExecuteWait 与 TriggerExecute 同体
//! （wait 位参落 [会话+0x6c]，消费方 FUN_6f27a190 未逐=沿留）。
//!
//! **无独立 JASS tick 执行站**（E-0231 事实K 四问之二定谳）——本域即该
//! 结论的产品承载：定时器执行完全骑 GameTick→四族→族1 fire 链。
//!
//! **红线沿守**：泵只被显式调用（tick_runtime/world_entry 接线=下一窗，
//! 本窗文件白名单不含）；族2/3/4=非 JASS 面（Relation (l)/Behavior (l)——
//! 形状记账不执行）；未支持 native 一律结构化 [`NativeUnsupported`]（禁
//! 静默 0 槽）；playability/不可玩审计不因本域翻真。
//!
//! **读数边界（引擎侧写方未证——显式输入不推导）**：`gate_open`=[管理器
//! +0x38]==0、`paused`=[族对象+0x4c]&1、`now`=族 +0x48 值源（秒域——
//! GameTick 载荷同域，worldclock::PAYLOAD_SCALE 单位族）；分发站源有效
//! 性门（`[[源+0xc]+0x28]&[+0x24]==0xffffffff`）=本域注册源在档即 true。

//! **Convert* 恒等族+CreateGroup（E-0211 增补T/U，2026-11-16）**：块
//! 0x6f1db6d0..0x6f1db9f0 连续 44 native 全域 `return param_1`（字节形
//! `55 8B EC 8B 45 08 5D C3` ×0x10 对齐+44 伪码全等）——枚举句柄值=实参
//! 整值（无界检查=如实转录）；CreateGroup=池对象+FUN_6f2651d0 注册的产品
//! 句柄。解锁〈init〉全局常量带（common.j 33 名 Convert 引用面+blizzard.j
//! bj_lastCreatedGroup）——Booty Bay 〈init〉结构化停（ConvertPlayerColor）
//! 解除。

use std::collections::BTreeMap;

use crate::jass::{self, slot_kind};
use crate::script_runtime::boot::{CompiledProgram, BOOT_OP_LIMIT};
use crate::script_runtime::stream_vm::{
    NativeBridge, NativeUnsupported, Slot, StreamVm, StringHeap, VarCell, VmError, VmSession,
};
use crate::script_runtime::trigger_events::{
    dispatch, enum_arg_index, registration_native, DispatchOutcome, EvalInput,
    TriggerEventRegistry, TriggerEventReject, KEY_TIMER_EVENT,
};
use crate::script_runtime::trigger_host::TriggerHost;
use crate::tick_consumers::{
    create_timer_e0231, get_expired_timer_e0231, timer_start_e0231, FireReport,
    GetExpiredTimerOutcome, TimerDomain,
};

/// 执行链锚（Game.dll 1.27，sha256 e04d1716…；单一源=tick_consumers::va
/// 复用+本域独有体）。
pub mod va {
    /// TriggerRegisterTimerEvent 订阅体 `FUN_6f25cce0`（单行转发订阅原语）。
    pub const FN_SUB_TIMER_EVENT: u32 = 0x6f25_cce0;
    /// TimerStart 双通道注册体 `FUN_6f22c070`（惰建/回调登记/排程/自订阅）。
    pub const FN_TIMERSTART_DUAL: u32 = 0x6f22_c070;
    /// GetExpiredTimer `FUN_6f1e2410`（96B 手工解码——E-0231 K）。
    pub const FN_GET_EXPIRED_TIMER: u32 = 0x6f1e_2410;
    /// TimerGetElapsed elapsed 计算体 `FUN_6f2148d0`（**体未逐**——结构化拒锚）。
    pub const FN_TIMER_ELAPSED_BODY: u32 = 0x6f21_48d0;
    /// 槽23 共享销毁体 `FUN_6f0385d0`（DestroyTimer/DestroyTrigger 同槽；
    /// 体未转录——结构化拒锚）。
    pub const FN_SLOT23_DESTROY: u32 = 0x6f03_85d0;
    /// GetExpiredTimer 到期上下文查询 `FUN_6f1e5d70`（[域+0x20] 写方未证
    /// ——产品恒走 ctx 槽 5 路）。
    pub const FN_EXPIRED_CONTEXT: u32 = 0x6f1e_5d70;
    /// 族1 fire 体 `FUN_6f0370f0`（E-0211 增补Q：源侧 walker 定谳）。
    pub const FN_FAMILY1_FIRE: u32 = 0x6f03_70f0;
}

/// Timer 对象句柄基（产品面区分：0x1000 起为触发器域句柄——引擎句柄=
/// 对象指针位型，产品=不透明身份分域）。
pub const TIMER_HANDLE_BASE: i32 = 0x4000_0000;

/// 事件句柄基（注册链第⑤步 `FUN_6f2651d0` Hevent 注册的产品面身份）：
/// 值=`基+注册序`（注册序=registry 记录 seq——HandleId 语义下仅需不透明
/// 唯一）。
pub const HEVENT_HANDLE_BASE: i32 = 0x5000_0000;

/// group 句柄基（CreateGroup 产品面身份——引擎=池对象〔FUN_6f1012b0(1)
/// →+0x54〕+`FUN_6f2651d0(obj,0)` 注册〔E-0211 增补U 体读〕；产品=不透明
/// 唯一身份，与 timer/hevent 分域；组操作族未实现=结构化拒）。
pub const GROUP_HANDLE_BASE: i32 = 0x6000_0000;

/// Convert* 恒等族块界（E-0211 增补T：0x6f1db6d0..0x6f1db9f0 连续 44 个
/// native 全域 `return param_1`——块字节读 `55 8B EC 8B 45 08 5D C3` 每
/// 0x10 对齐 0xCC 填充 + 44 体伪码全等；块界内 NATIVE_TABLE 条目即本族）。
pub const CONVERT_BLOCK_LO: u32 = 0x6f1d_b6d0;
/// 块尾开区间（0x6f1db9f0=CopySaveGame，非本族）。
pub const CONVERT_BLOCK_HI: u32 = 0x6f1d_b9f0;

/// 名→块内恒等族判定（机械推导=NATIVE_TABLE fn_va 落块界；表内该带 44 条
/// sig 全形 `(I)H*;`——枚举句柄值即整值本身）。
pub fn is_convert_identity(name: &str) -> bool {
    jass::native(name).is_some_and(|e| e.fn_va >= CONVERT_BLOCK_LO && e.fn_va < CONVERT_BLOCK_HI)
}

/// 族1 订阅目标（[node+0x18] 分发站宿主对象的产品面——E-0231 事实J：
/// 族1 fire 虚调 vt 槽3=CTriggerWar3 分发站同槽）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FireTarget {
    /// TriggerRegisterTimerEvent 订阅：目标触发器+隐式源句柄（订阅缺省源
    /// this[2] 计数共享——E-0231 x..y；产品=隐式源句柄，ctx 槽 5 读回面）。
    Trigger { trigger: i32, source_handle: i32 },
    /// TimerStart 自订阅：timer 对象（handlerFunc 通道——E-0231 事实K）。
    Timer { handle: i32 },
}

/// Timer 对象（FUN_6f20d9a0 惰建于 [timer+0x40] 子对象+FUN_6f1f5650
/// handlerFunc 落 [子对象+0x24]——ae/af..ai 轮布局勘正后的产品面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TimerObject {
    /// FUN_6f1f5650 登记的 JASS 回调进入字（None=未登记）。
    handler_entry: Option<u32>,
    /// [timer+0x40] 惰建+排程已发生（TimerStart ①③ 步幂等面）。
    started: bool,
}

/// sig 参数数（与 jass_runtime/jass_trigger 测试同口径的机械解析：`;` 跳过、
/// `H`+小写串=handle 单参、`B/C/I/R/S/V` 单字母各一参——E-0211 消费注记
/// 「签名参数文法第四形态」全扫描规则）。
pub fn sig_argc(sig: &str) -> usize {
    let body = &sig[1..sig.find(')').unwrap()];
    let b = body.as_bytes();
    let mut n = 0;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b';' | b' ' => i += 1,
            b'H' => {
                i += 1;
                while i < b.len() && b[i].is_ascii_lowercase() {
                    i += 1;
                }
                n += 1;
            }
            b'B' | b'C' | b'I' | b'R' | b'S' | b'V' => {
                i += 1;
                n += 1;
            }
            _ => i += 1,
        }
    }
    n
}

/// sig 返回槽型（`)` 后首字母——尾分号变体同解析；H/C→handle 型）。
pub fn sig_ret(sig: &str) -> u8 {
    let r = &sig[sig.find(')').unwrap() + 1..];
    match r.as_bytes().first() {
        Some(b'B') => slot_kind::BOOLEAN,
        Some(b'I') => slot_kind::INTEGER,
        Some(b'R') => slot_kind::REAL,
        Some(b'S') => slot_kind::STRING,
        Some(b'H') | Some(b'C') => slot_kind::HANDLE,
        _ => 0,
    }
}

/// 触发器域 native 名集（增补M 对象域——经 [`TriggerHost::call`] 单一分派）。
const TRIGGER_DOMAIN: &[&str] = &[
    "CreateTrigger",
    "Condition",
    "And",
    "Or",
    "Not",
    "TriggerAddCondition",
    "TriggerAddAction",
    "TriggerExecute",
    "TriggerExecuteWait",
    "TriggerEvaluate",
    "DestroyTrigger",
    "TriggerClearActions",
];

/// GameTick 执行域核心（native 桥+四域状态）。
#[derive(Debug, Default)]
pub struct TickExecCore {
    /// 触发器对象域（增补M/M⑤）。
    pub host: TriggerHost,
    /// 事件注册族（增补P M②——注册侧）。
    pub registry: TriggerEventRegistry,
    /// 定时器管理器域四族（E-0231 事实J——族1=JASS 面）。
    pub timer_domain: TimerDomain,
    /// timer 对象表（CreateTimer 产物）。
    timers: BTreeMap<i32, TimerObject>,
    /// 族1 节点序号→订阅目标（[node+0x18] 宿主的产品面）。
    targets: BTreeMap<u32, FireTarget>,
    /// 分发站 ctx 四压的槽 5（源句柄）——fire 期间置、泵收口清
    /// （GetExpiredTimer 读回面，E-0231 事实K）。
    ctx_slot5: Option<i32>,
    next_seq: u32,
    next_timer_handle: i32,
    /// CreateGroup 产物序（GROUP_HANDLE_BASE 起；〈init〉blizzard.j 全局带
    /// bj_lastCreatedGroup 等消费）。
    next_group_handle: i32,
}

impl TickExecCore {
    pub fn new() -> Self {
        TickExecCore {
            host: TriggerHost::new(),
            registry: TriggerEventRegistry::new(),
            timer_domain: TimerDomain::default(),
            timers: BTreeMap::new(),
            targets: BTreeMap::new(),
            ctx_slot5: None,
            next_seq: 0,
            next_timer_handle: TIMER_HANDLE_BASE,
            next_group_handle: GROUP_HANDLE_BASE,
        }
    }

    fn alloc_timer_handle(&mut self) -> i32 {
        let h = self.next_timer_handle;
        self.next_timer_handle += 1;
        h
    }

    fn next_node_seq(&mut self) -> u32 {
        let s = self.next_seq;
        self.next_seq += 1;
        s
    }

    /// 族1 当前时刻（TimerStart/注册的 due 基——引擎=注册时读族时刻）。
    fn family_now(&self) -> f32 {
        self.timer_domain.families[0].now_040
    }

    /// ctx 槽 5 读回面（fire 期间=Some(源句柄)）。
    pub fn ctx_slot5(&self) -> Option<i32> {
        self.ctx_slot5
    }

    /// 族1 订阅目标对账面。
    pub fn fire_target(&self, seq: u32) -> Option<FireTarget> {
        self.targets.get(&seq).copied()
    }
}

fn real_arg(args: &[Slot], idx: usize) -> f32 {
    args.get(idx)
        .map(|s| f32::from_bits(s.value as u32))
        .unwrap_or(0.0)
}

fn handle_arg(args: &[Slot], idx: usize) -> i32 {
    args.get(idx).map(|s| s.value).unwrap_or(0)
}

fn handle_slot(h: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: h,
    }
}

fn null_slot() -> Slot {
    Slot { kind: 0, value: 0 }
}

fn unsupported(name: &str, what: &'static str, anchor: u32) -> NativeUnsupported {
    NativeUnsupported {
        name: name.to_string(),
        what,
        anchor,
    }
}

impl NativeBridge for TickExecCore {
    fn info(&self, name: &str) -> Option<(u8, u8)> {
        jass::native(name).map(|e| (sig_argc(e.sig) as u8, sig_ret(e.sig)))
    }

    fn try_call(&mut self, name: &str, args: &[Slot]) -> Result<Slot, NativeUnsupported> {
        // 触发器域（增补M）：单一分派经 TriggerHost::call。
        if TRIGGER_DOMAIN.contains(&name) {
            return match self.host.call(name, args) {
                Ok(slot) => Ok(slot.unwrap_or_else(null_slot)),
                Err(e) => Err(unsupported(name, e.what, e.anchor)),
            };
        }
        match name {
            // FUN_6f1e27a0→FUN_6f1e6ec0=`return param_1`（面2 定案——句柄值
            // 恒等；返回型按 sig=I）。
            "GetHandleId" => Ok(Slot {
                kind: slot_kind::INTEGER,
                value: args.first().map(|s| s.value).unwrap_or(0),
            }),
            // Convert* 恒等族（E-0211 增补T）：块 0x6f1db6d0..0x6f1db9f0
            // 44 体全 `return param_1`（cdecl 字节形 55 8B EC 8B 45 08 5D C3
            // ×0x10 对齐）——枚举句柄值=实参整值原样；返回型按 sig=H*。
            // 〈init〉common.j 全局常量带（PLAYER_COLOR_RED..=BROWN 等 33 名
            // 引用面）由此解锁；无界检查（引擎体无界检查=如实转录）。
            _ if is_convert_identity(name) => Ok(handle_slot(handle_arg(args, 0))),
            // CreateGroup（E-0211 增补U 体读）：池对象+FUN_6f2651d0 注册——
            // 产品=新 group 句柄（组操作族未实现=结构化拒；blizzard.j 全局
            // 带 bj_lastCreatedGroup 消费）。
            "CreateGroup" => {
                let h = self.next_group_handle;
                self.next_group_handle += 1;
                Ok(handle_slot(h))
            }
            // FUN_6f25cce0→FUN_6f0437e0(timeout,0x80204,trigger,periodic,0)
            // （增补P M②）：注册链五步中的①型门/③值域门经 registry；
            // ②④步=引擎源对象挂接——产品面=族1 节点+隐式源句柄（注册产物
            // Hevent=源句柄承载）。
            "TriggerRegisterTimerEvent" => {
                let t = handle_arg(args, 0);
                let timeout = real_arg(args, 1);
                let periodic = args.get(2).map(|s| s.value != 0).unwrap_or(false);
                self.registry
                    .register(&self.host, name, t, None)
                    .map_err(|e| {
                        unsupported(
                            name,
                            match e {
                                TriggerEventReject::UnknownNative => "注册族表缺名（不造面）",
                                _ => "注册链门拒（型门 FUN_6f1d1410/值域门——引擎侧失败返面未取证）",
                            },
                            va::FN_SUB_TIMER_EVENT,
                        )
                    })?;
                let source = self.alloc_timer_handle();
                let seq = self.next_node_seq();
                let face = timer_start_e0231(self.family_now(), timeout, periodic, seq, true);
                self.targets.insert(
                    seq,
                    FireTarget::Trigger {
                        trigger: t,
                        source_handle: source,
                    },
                );
                self.timer_domain.insert(0, face.node);
                Ok(handle_slot(source))
            }
            // 注册族其余 20 名（e0211p §2 五步同构）：①型门/③值域门经
            // registry（枚举实参按签名机械定位——enum_arg_index，缺参
            // 以 0xFFFF_FFFF 落值域外拒）；⑤记录；②④步=源对象挂接
            // （FUN_6f0437e0 源 vt 槽2——源域未建模）→产品面=注册记录+
            // Hevent 句柄（FUN_6f2651d0）。无自主触发面（沿守）。
            _ if registration_native(name).is_some() => {
                let nat = registration_native(name).expect("守内");
                let t = handle_arg(args, 0);
                let enum_value = enum_arg_index(nat)
                    .map(|i| args.get(i).map(|s| s.value as u32).unwrap_or(u32::MAX));
                let rec = self
                    .registry
                    .register(&self.host, name, t, enum_value)
                    .map_err(|e| {
                        unsupported(
                            name,
                            match e {
                                TriggerEventReject::UnknownNative => "注册族表缺名（不造面）",
                                TriggerEventReject::TriggerNotResolved => {
                                    "注册链①型门拒（FUN_6f1d1410——引擎侧失败返面未取证）"
                                }
                                TriggerEventReject::Domain(_) => {
                                    "注册链③值域门拒（枚举实参在值域外/缺失——引擎侧失败返面未取证）"
                                }
                            },
                            nat.va,
                        )
                    })?;
                Ok(handle_slot(HEVENT_HANDLE_BASE + rec.seq as i32))
            }
            // FUN_6f1deab0（E-0231 K）：生成器槽7+句柄注册类型 1。
            "CreateTimer" => {
                let h = self.alloc_timer_handle();
                let _face = create_timer_e0231(h as u32);
                self.timers.insert(
                    h,
                    TimerObject {
                        handler_entry: None,
                        started: false,
                    },
                );
                Ok(handle_slot(h))
            }
            // FUN_6f1f8fe0→FUN_6f22c070 四步（E-0231 K）：①惰建 ②handlerFunc
            // 登记 ③[timer+0x44](timeout,1) 排程 ④0x80204 自订阅。
            "TimerStart" => {
                let h = handle_arg(args, 0);
                let timeout = real_arg(args, 1);
                let periodic = args.get(2).map(|s| s.value != 0).unwrap_or(false);
                let entry = args.get(3).map(|s| s.value as u32).unwrap_or(0);
                let Some(timer) = self.timers.get_mut(&h) else {
                    // 解析门 FUN_6f1d0dd0 失败面：引擎返 0——产品同形。
                    return Ok(null_slot());
                };
                let already = timer.started;
                timer.handler_entry = Some(entry);
                timer.started = true;
                let seq = self.next_node_seq();
                let face = timer_start_e0231(self.family_now(), timeout, periodic, seq, already);
                self.targets.insert(seq, FireTarget::Timer { handle: h });
                self.timer_domain.insert(0, face.node);
                Ok(null_slot())
            }
            // FUN_6f1e2410 双路（E-0231 K）：到期域路 [域+0x20] 写方未证
            // （va::FN_EXPIRED_CONTEXT）——产品恒走会话参槽 5 路（=分发站
            // ctx 四压的槽 5）；无 fire 上下文=0。
            "GetExpiredTimer" => {
                let slot5 = self.ctx_slot5;
                let outcome = get_expired_timer_e0231(
                    None,
                    slot5.map(|v| v as u32).unwrap_or(0),
                    slot5.is_some(),
                );
                match outcome {
                    GetExpiredTimerOutcome::ExpiredContext { timer, .. } => {
                        Ok(handle_slot(timer as i32))
                    }
                    GetExpiredTimerOutcome::SessionSlot5 { value } => Ok(handle_slot(value as i32)),
                }
            }
            // FUN_6f1f8f50→FUN_6f2148d0：计算体未逐——结构化拒（不产 elapsed）。
            "TimerGetElapsed" => Err(unsupported(
                name,
                "FUN_6f2148d0 elapsed 计算体未取（E-0231 K 沿留）",
                va::FN_TIMER_ELAPSED_BODY,
            )),
            // FUN_6f1df790→vt+0x5c 槽23 共享销毁链（体未转录——与
            // DestroyTrigger 同策略结构化拒）。
            "DestroyTimer" => Err(unsupported(
                name,
                "槽23 共享销毁链体未转录（FUN_6f0385d0）",
                va::FN_SLOT23_DESTROY,
            )),
            _ => {
                // 表内其余 native：fn 在档但实现体未取证——结构化拒（fn_va
                // 透出）；表外=未注册名。
                match jass::native(name) {
                    Some(e) => Err(unsupported(
                        name,
                        if e.ai_only {
                            "仅 AI 块注册（fn=空桩 0x6f70a0c0）"
                        } else {
                            "注册 fn 在档，实现体未取证/未转录"
                        },
                        e.fn_va,
                    )),
                    None => Err(unsupported(
                        name,
                        "native 名不在注册表（NATIVE_TABLE 1291）",
                        0,
                    )),
                }
            }
        }
    }

    fn call(&mut self, name: &str, args: &[Slot]) -> Slot {
        self.try_call(name, args).unwrap_or_else(|_| null_slot())
    }

    fn take_reentrant_calls(&mut self) -> Vec<u32> {
        self.host.take_pending_action_entries()
    }
}

/// 一次族 fire 的执行记录（分发站→点火→动作帧栈执行全链可观察面）。
#[derive(Debug, Clone, PartialEq)]
pub struct FireExecRecord {
    /// 所属族（0=族1 JASS 面；2/3/4 数值=Relation (l)/Behavior (l) 非 JASS 面）。
    pub family: u8,
    /// 到期节点序号。
    pub seq: u32,
    /// 到期时刻（秒域）。
    pub due: f32,
    /// 周期重臂（族1 周期位——FUN_6f036450 形状）。
    pub rearmed: bool,
    /// 订阅目标（None=裸节点〔宿主直注形状面〕——无执行）。
    pub target: Option<FireTarget>,
    /// 触发器通路的分发站结果（目标=触发器才有值）。
    pub dispatch: Option<DispatchOutcome>,
    /// 动作执行记录（进入字→退出；M④ 引擎形：返回值不收集/无条件续跑）。
    pub action_runs: Vec<(
        u32,
        Result<crate::script_runtime::stream_vm::VmExit, VmError>,
    )>,
}

/// 一次 GameTick 子步泵报告。
#[derive(Debug, Clone, PartialEq)]
pub struct TickExecReport {
    /// FUN_6f02efc0 门读数（false=[DAT_6fbb82bc+0x38]!=0 拦截——零步进）。
    pub gate_open: bool,
    /// 四族 fire 序（族序/到期序）。
    pub fires: Vec<FireExecRecord>,
}

/// GameTick 执行域（core=桥+四域状态；globals/strings=跨泵持久的 VM 会话域
/// ——Instance +0x285c 全局表/运行期串堆同位）。
pub struct TickExecDomain {
    /// 桥+四域状态（fire 期间被会话借用）。
    pub core: TickExecCore,
    globals: BTreeMap<String, VarCell>,
    strings: StringHeap,
}

impl Default for TickExecDomain {
    fn default() -> Self {
        Self::new()
    }
}

impl TickExecDomain {
    pub fn new() -> Self {
        TickExecDomain {
            core: TickExecCore::new(),
            globals: BTreeMap::new(),
            strings: StringHeap::new(),
        }
    }

    /// 全局变量读面（〈init〉产物对账：PLAYER_COLOR_RED 等常量带；未初始化
    /// 单元照原样透出——调用方按 `initialized` 判）。
    pub fn global(&self, name: &str) -> Option<&VarCell> {
        self.globals.get(name)
    }

    /// 会话形态按名运行（宿主推进面——`<init>`/config/main/arming 函数；
    /// 与泵共用会话域〔全局表/串堆/桥〕——take/restore 分域保持跨泵持久）。
    pub fn run_named(
        &mut self,
        program: &CompiledProgram<'_>,
        name: &str,
    ) -> crate::script_runtime::boot::RunOutcome {
        self.run_named_full(program, name, false, BOOT_OP_LIMIT)
    }

    /// 按名运行全参形（run_init/op_limit 参数化——`config` 走 run_init=true
    /// 引擎形：〈init〉链先行各 [`BOOT_OP_LIMIT`]，E-0211 J3 FUN_6f1e99f0）。
    pub fn run_named_full(
        &mut self,
        program: &CompiledProgram<'_>,
        name: &str,
        run_init: bool,
        op_limit: u32,
    ) -> crate::script_runtime::boot::RunOutcome {
        let mut session = VmSession {
            globals: std::mem::take(&mut self.globals),
            strings: std::mem::take(&mut self.strings),
            bridge: Some(&mut self.core),
        };
        let out = crate::script_runtime::boot::run_named_in(
            program,
            name,
            run_init,
            op_limit,
            &mut session,
        );
        let VmSession {
            globals, strings, ..
        } = session;
        self.globals = globals;
        self.strings = strings;
        out
    }

    /// GameTick 子步泵（FUN_6f34d430 桩→FUN_6f02efc0 门→四步 walker→四族
    /// 步进体→族1 fire→分发站→点火→动作环→JASS 帧栈执行）。
    ///
    /// 读数：`gate_open`=[管理器+0x38]==0；`paused`=[族+0x4c]&1（四族同读
    /// ——步进体同形）；`now`=族 +0x48 值源（秒域，GameTick 载荷同域——
    /// 写方未证=显式输入）。族1 fire→订阅目标解析（seq）；**族2/3/4=非
    /// JASS 面**（形状记账零执行）。
    pub fn on_game_tick(
        &mut self,
        program: &CompiledProgram<'_>,
        gate_open: bool,
        paused: bool,
        now: f32,
    ) -> TickExecReport {
        if !gate_open {
            return TickExecReport {
                gate_open: false,
                fires: Vec::new(),
            };
        }
        let mut fires = Vec::new();
        for family in 0..4usize {
            let step = self.core.timer_domain.step_family(family, paused, now);
            for f in step.fired {
                if family == 0 {
                    // execute_family1_fire 内建 family=0（族1 JASS 面）。
                    fires.push(self.execute_family1_fire(program, &f));
                } else {
                    // 族2/3/4（Relation (l)/Behavior (l)——非 JASS 面）：形状记账。
                    fires.push(FireExecRecord {
                        family: family as u8,
                        seq: f.seq,
                        due: f.due,
                        rearmed: f.rearmed,
                        target: None,
                        dispatch: None,
                        action_runs: Vec::new(),
                    });
                }
            }
        }
        TickExecReport {
            gate_open: true,
            fires,
        }
    }

    /// 族1 fire 执行（FUN_6f0370f0→[node+0x18] vt 槽3=分发站）。
    fn execute_family1_fire(
        &mut self,
        program: &CompiledProgram<'_>,
        fire: &FireReport,
    ) -> FireExecRecord {
        let seq = fire.seq;
        let target = self.core.targets.get(&seq).copied();
        let mut record = FireExecRecord {
            family: 0,
            seq,
            due: fire.due,
            rearmed: fire.rearmed,
            target,
            dispatch: None,
            action_runs: Vec::new(),
        };
        if fire.freed_to_freelist {
            // 单发回收：目标映射随节点回收（周期位重臂保留=续订）。
            self.core.targets.remove(&seq);
        }
        match target {
            Some(FireTarget::Trigger {
                trigger,
                source_handle,
            }) => {
                // ctx 四压 {2,trig,0}/{4,源,1}/{5,源句柄,1}/{6,键−0x80200}
                // ——槽 5 读回面：fire 期间置、收口清。
                self.core.ctx_slot5 = Some(source_handle);
                let outcome = dispatch(
                    &mut self.core.host,
                    trigger,
                    KEY_TIMER_EVENT,
                    true, // 源有效性门读数：本域注册源在档（引擎内部域未建模）。
                    EvalInput::Real,
                );
                if let DispatchOutcome::Fired(report) = &outcome {
                    if report.eval_passed {
                        record.action_runs = self.drain_action_entries(program);
                    }
                }
                self.core.ctx_slot5 = None;
                record.dispatch = Some(outcome);
            }
            Some(FireTarget::Timer { handle }) => {
                // E-0231 事实K 执行链：族1 fire→分发站→fire→动作环——timer
                // 对象域的分发站/fire 门（timer 类布局）未转录（未决⑨）→
                // handlerFunc 直执行（K 链动作环等位）。
                let entry = self
                    .core
                    .timers
                    .get(&handle)
                    .and_then(|t| t.handler_entry)
                    .unwrap_or(0);
                self.core.ctx_slot5 = Some(handle);
                if entry != 0 {
                    let r = self.run_entry(program, entry);
                    record.action_runs.push((entry, r));
                }
                self.core.ctx_slot5 = None;
            }
            None => {
                // 裸节点（宿主直注——tick_runtime 形状测试面）：无执行。
            }
        }
        record
    }

    /// 排空动作进入字（动作环 FUN_6f27a5e0 引擎形：链表走序、虚调槽 7 同步
    /// 执行、**返回值不收集/无条件续跑**——M④）。逐条弹取：嵌套
    /// TriggerExecute 在条内 0x15 尾即时排空（重入协议=嵌套动作环形）。
    fn drain_action_entries(
        &mut self,
        program: &CompiledProgram<'_>,
    ) -> Vec<(
        u32,
        Result<crate::script_runtime::stream_vm::VmExit, VmError>,
    )> {
        let mut runs = Vec::new();
        while let Some(entry) = self.core.host.pop_pending_action_entry() {
            let r = self.run_entry(program, entry);
            runs.push((entry, r));
        }
        runs
    }

    /// 单条进入字执行（帧栈面：压运行边界帧+独立 op 预算=FUN_6f7f1a20 调用
    /// 局部计数同形；会话域〔全局表/串堆〕跨泵持久——take/restore 借用分域）。
    fn run_entry(
        &mut self,
        program: &CompiledProgram<'_>,
        entry: u32,
    ) -> Result<crate::script_runtime::stream_vm::VmExit, VmError> {
        let mut session = VmSession {
            globals: std::mem::take(&mut self.globals),
            strings: std::mem::take(&mut self.strings),
            bridge: Some(&mut self.core),
        };
        let result = {
            let mut vm = StreamVm::new(program.words, program.loaded, entry as usize)
                .with_symbols(&program.symbol_names)
                .with_session(&mut session);
            vm.run(BOOT_OP_LIMIT)
        };
        let VmSession {
            globals, strings, ..
        } = session;
        self.globals = globals;
        self.strings = strings;
        result
    }
}
