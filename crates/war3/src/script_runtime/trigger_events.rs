//! 事件注册族+分发站——E-0211 增补P M② 消费（写码刀6，纯消费零新取证；
//! 摘要单一源=`evidence/summaries/e0211p-trigger2.txt` §2）。
//!
//! **注册链五步同构（21 native 全表，job-q 21 体）**：
//! ①`FUN_6f1d1410`（句柄→CTriggerWar3，'lga+' 型门）②逐参解码 thunk 族
//! ③**事件枚举值域门+键算术（键=0x80200+枚举）**④族专属订阅体
//! `FUN_6f25cXX`（TimerEvent=`FUN_6f25cce0` 单行转发 `FUN_6f0437e0(timeout,
//! 0x80204,trigger,periodic,0)`=源代理订阅原语·源 vt 槽2）⑤`FUN_6f278a00`
//! （AUEventRegNode 挂 trigger+0x28）→`FUN_6f2651d0`（Hevent 句柄注册）。
//! 对象参数族两枚**固定键**：TimerEvent 0x80204 / GameStateEvent 0x80268
//! （订阅带 FUN_6f25c6f0，激发=VM 写监视回调 B FUN_6f269860——E-0231 §8）；
//! 其余对象参数族键=源侧对象。21 名全桥接线=`tick_exec`（枚举实参位经
//! [`enum_arg_index`] 机械定位）。
//!
//! **分发站=`FUN_6f27b0b0`（CTriggerWar3 vt 槽3）**：事件对象{+8 键,+0xc 源}
//! →FUN_6f037350 解析目标触发器→'lga+' 型门+`[+0x20]==0` 使能门→**特例键
//! 0x80274：[trig+0x60] 递减 clamp≥0 返 1（不清栈不点火）**→源有效性门→
//! 上下文栈四压 {2,4,5,6=键−0x80200}→**`FUN_6f27c020` 点火**（[trig+0x58]++
//! →+0x64 单元 kind≠0 门→FUN_6f279170 评估→TEST→[trig+0x5c]++→
//! FUN_6f279d80(0) 动作环）→四退。
//!
//! **边界（勿越）**：
//! - **源侧 per-tick walker=E-0231 增补Q 定谳**（FUN_6f0370f0=族1 fire 体，
//!   [node+0x18] vt 槽3=分发站同槽）——本域仍**无自主触发面**：注册与分发
//!   全是显式调用；执行链接线（GameTick→四族→族1 fire→本域）=
//!   `crate::script_runtime::tick_exec`。
//! - 评估双通道：`EvalInput::Real`＝M① 真执行（折算环+七槽表）；kind↔ctor
//!   映射（P③）与双单元写方（P④）未闭——kind=触发器显式字段；boolexpr
//!   子树求值（P②，vt+0x78 各类型体未取）——条件在档=结构化
//!   [`DispatchOutcome::EvalBlocked`]。`EvalInput::Reading`＝读数面（既有）。
//! - 源有效性门公式（`[[源+0xc]+0x28]&[+0x24]==0xffffffff→0`）=源对象内部
//!   域未建模——读数显式供给。

use crate::script_runtime::trigger_host::{TrigObj, TriggerHost};

/// 注册/分发链锚（Game.dll 1.27，sha256 e04d1716…）。
#[allow(dead_code)] // 锚表=文档面
pub mod va {
    /// 句柄→CTriggerWar3 型门 `FUN_6f1d1410`（注册链第①步/分发站头段）。
    pub const FN_TYPE_GATE: u32 = 0x6f1d1410;
    /// TimerEvent 订阅体 `FUN_6f25cce0`（单行转发 FUN_6f0437e0）。
    pub const FN_SUB_TIMER: u32 = 0x6f25cce0;
    /// 源代理订阅原语 `FUN_6f0437e0`（源对象 vt 槽2 五参挂接；19 callers=
    /// 全族「向源注册」站）。
    pub const FN_SUBSCRIBE_PRIM: u32 = 0x6f0437e0;
    /// PlayerUnitEvent 订阅体 `FUN_6f25c8e0`（双虚调挂接形）。
    pub const FN_SUB_PLAYER_UNIT: u32 = 0x6f25c8e0;
    /// AUEventRegNode 挂链体 `FUN_6f278a00`（头插 trigger+0x28）。
    pub const FN_NODE_ATTACH: u32 = 0x6f278a00;
    /// Hevent 句柄注册 `FUN_6f2651d0`（注册链第⑤步尾）。
    pub const FN_HEVENT_REGISTER: u32 = 0x6f2651d0;
    /// game+0x1c 惰建 getter `FUN_6f1c3200`（注册链语境）。
    pub const FN_LAZY_GAME_1C: u32 = 0x6f1c3200;
    /// 分发站 `FUN_6f27b0b0`（CTriggerWar3 vt 槽3；1204B）。
    pub const FN_DISPATCH_STATION: u32 = 0x6f27b0b0;
    /// 点火体 `FUN_6f27c020`（47B：计数→kind 门→评估→执行计数→动作环）。
    pub const FN_FIRE: u32 = 0x6f27c020;
    /// 条件聚合器 `FUN_6f279170`（七槽跳表 @0x6f279210+0xa0；M①）。
    pub const FN_EVAL_AGGREGATOR: u32 = 0x6f279170;
    /// 单触发器条件全量求值环 `FUN_6f278bb0`（AND/OR 并行折无短路；M①）。
    pub const FN_EVAL_LOOP: u32 = 0x6f278bb0;
    /// 动作环 `FUN_6f279d80`（执行体=FUN_6f27a5e0）。
    pub const FN_ACTION_RING: u32 = 0x6f279d80;
    /// 上下文栈推 `FUN_6f26b980`（分发站四压 {2,4,5}）。
    pub const FN_CTX_PUSH: u32 = 0x6f26b980;
    /// 上下文栈推（键槽位 6）`FUN_6f26b920`。
    pub const FN_CTX_PUSH_KEY: u32 = 0x6f26b920;
}

/// 事件键基（键=0x80200+枚举；值域表=摘要 §2）。
pub const KEY_BASE: u32 = 0x80200;
/// TimerEvent 固定键（FUN_6f0437e0(timeout,**0x80204**,trigger,periodic,0)
/// ——GameEvent enum 4 槽位；=KEY_BASE+4）。
pub const KEY_TIMER_EVENT: u32 = 0x80204;
/// 特例递减键 0x80274（分发站：[trig+0x60] 递减 clamp≥0 返 1 不点火）。
pub const KEY_PENDING_DECREMENT: u32 = 0x80274;
/// GameEvent/PlayerEvent 特引键 0x8020c（两族特支锚）。
pub const KEY_SPECIAL_020C: u32 = 0x8020c;
/// GameStateEvent 固定键 0x80268（E-0231 §8/增补 af..ai）：订阅带
/// `FUN_6f25c6f0`←`TriggerRegisterGameStateEvent`（native 0x6f1f9650）；
/// 激发=VM 变量/数组写监视回调 B `FUN_6f269860`（名查→[域+0x254]=值+
/// [域+0x24c]=0x80268→vt 槽4）——与 TimerEvent 0x80204 同构配对（不随
/// gamestate 枚举算术）。
pub const KEY_GAME_STATE_EVENT: u32 = 0x80268;

/// 事件枚举值域（摘要 §2 键/值域表逐行）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventDomain {
    /// GameEvent：enum∈{0..=0xa, 0x100..=0x104}（另特引 0x8020c）。
    GameEvent,
    /// PlayerEvent：enum<0x100（另 0x8020c 特支）。
    PlayerEvent,
    /// PlayerUnitEvent：enum∈{0x12..=0x32, 0x10d..=0x117}。
    PlayerUnitEvent,
    /// UnitEvent/FilterUnitEvent：enum∈{0x3c..=0x57, 0x11e..=0x128}。
    UnitEvent,
    /// PlayerStateEvent：state<0x1a。
    PlayerStateEvent,
    /// UnitStateEvent：limitop<0x80106。
    UnitStateEvent,
    /// 对象参数族（无枚举域门——订阅体直收对象/实参；键=源侧承载，
    /// 已钉=TimerEvent 0x80204）。
    ObjectParam,
}

impl EventDomain {
    /// 值域判定（域内=true）。
    pub fn admits(&self, value: u32) -> bool {
        match self {
            EventDomain::GameEvent => {
                (0..=0xa).contains(&value) || (0x100..=0x104).contains(&value)
            }
            EventDomain::PlayerEvent => value < 0x100,
            EventDomain::PlayerUnitEvent => {
                (0x12..=0x32).contains(&value) || (0x10d..=0x117).contains(&value)
            }
            EventDomain::UnitEvent => {
                // E-0211 增补Y 体级勘正（0x6f1fa060 伪码双段范围检查直读）：
                // 引擎门=0x34..=0x58 ∪ 0x119..=0x129（M② 表扫域 0x3c..=0x57
                // ∪ 0x11e..=0x128 过窄——漏 0x34..0x3b/0x58/0x119..0x11d/
                // 0x129；common.j EVENT_UNIT_DEATH=53 即在补入带内）。
                (0x34..=0x58).contains(&value) || (0x119..=0x129).contains(&value)
            }
            EventDomain::PlayerStateEvent => value < 0x1a,
            EventDomain::UnitStateEvent => value < 0x80106,
            EventDomain::ObjectParam => true,
        }
    }
}

/// 事件键计算（键算术=0x80200+枚举；对象参数族直收实参）。
///
/// Err=值域门外（注册链第③步拒绝形态）。对象参数族两枚固定键：
/// TimerEvent 0x80204（第④步订阅体直收 timeout/periodic，枚举槽位=4）/
/// GameStateEvent 0x80268（VM 写监视回调 B 激发）；其余对象参数族无键
/// 承载（键=源侧对象）。
pub fn event_key(
    native: &RegistrationNative,
    enum_value: Option<u32>,
) -> Result<Option<u32>, DomainReject> {
    if native.domain == EventDomain::ObjectParam {
        return Ok(match native.name {
            "TriggerRegisterTimerEvent" => Some(KEY_TIMER_EVENT),
            "TriggerRegisterGameStateEvent" => Some(KEY_GAME_STATE_EVENT),
            _ => None,
        });
    }
    let Some(v) = enum_value else {
        return Err(DomainReject::MissingEnum);
    };
    if !native.domain.admits(v) {
        return Err(DomainReject::OutOfDomain {
            domain: native.domain,
            value: v,
        });
    }
    Ok(Some(KEY_BASE.wrapping_add(v)))
}

/// 值域拒绝（注册链第③步）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DomainReject {
    /// 枚举域族缺枚举实参。
    MissingEnum,
    /// 枚举值在族值域外。
    OutOfDomain { domain: EventDomain, value: u32 },
}

/// 一行注册族 native（21 全表；VA=`evidence/summaries/e0211-natives.txt`
/// E1 表 fn 列）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegistrationNative {
    pub name: &'static str,
    /// native 分发体 VA（0x6f1f9xxx 带）。
    pub va: u32,
    pub domain: EventDomain,
}

/// 注册族 21 全表（job-q batch 逐体；排版=摘要 §2 值域表对照）。
#[rustfmt::skip]
pub const REGISTRATION_FAMILY: [RegistrationNative; 21] = [
    RegistrationNative { name: "TriggerRegisterVariableEvent",          va: 0x6f1f_a350, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterTimerEvent",             va: 0x6f1f_9d60, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterTimerExpireEvent",       va: 0x6f1f_9e20, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterGameStateEvent",         va: 0x6f1f_9650, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterDialogEvent",            va: 0x6f1f_92d0, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterDialogButtonEvent",      va: 0x6f1f_9210, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterGameEvent",              va: 0x6f1f_9570, domain: EventDomain::GameEvent },
    RegistrationNative { name: "TriggerRegisterPlayerStateEvent",       va: 0x6f1f_9b40, domain: EventDomain::PlayerStateEvent },
    RegistrationNative { name: "TriggerRegisterPlayerEvent",            va: 0x6f1f_9a20, domain: EventDomain::PlayerEvent },
    RegistrationNative { name: "TriggerRegisterPlayerUnitEvent",        va: 0x6f1f_9c60, domain: EventDomain::PlayerUnitEvent },
    RegistrationNative { name: "TriggerRegisterPlayerAllianceChange",   va: 0x6f1f_9880, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterPlayerChatEvent",        va: 0x6f1f_9950, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterUnitStateEvent",         va: 0x6f1f_a260, domain: EventDomain::UnitStateEvent },
    RegistrationNative { name: "TriggerRegisterDeathEvent",             va: 0x6f1f_9140, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterUnitEvent",              va: 0x6f1f_a060, domain: EventDomain::UnitEvent },
    RegistrationNative { name: "TriggerRegisterFilterUnitEvent",        va: 0x6f1f_9470, domain: EventDomain::UnitEvent },
    RegistrationNative { name: "TriggerRegisterUnitInRange",            va: 0x6f1f_a170, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterEnterRegion",            va: 0x6f1f_9390, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterLeaveRegion",            va: 0x6f1f_97a0, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterTrackableHitEvent",      va: 0x6f1f_9ee0, domain: EventDomain::ObjectParam },
    RegistrationNative { name: "TriggerRegisterTrackableTrackEvent",    va: 0x6f1f_9fa0, domain: EventDomain::ObjectParam },
];

/// 按名查注册族行（缺席=None）。
pub fn registration_native(name: &str) -> Option<&'static RegistrationNative> {
    REGISTRATION_FAMILY.iter().find(|n| n.name == name)
}

/// 枚举实参位（注册链第②步逐参解码 thunk 的产品面定位）：按 NATIVE_TABLE
/// 签名（E1 表 sig 列）内该族枚举型 handle token 的首次出现序号机械定位
/// ——GameEvent=`Hgameevent`@1；PlayerEvent=`Hplayerevent`@2；
/// PlayerUnitEvent=`Hplayerunitevent`@2；UnitEvent/FilterUnitEvent=
/// `Hunitevent`@2；PlayerStateEvent=`Hplayerstate`@2；
/// UnitStateEvent=`Hunitstate`@2。对象参数族（含 TimerEvent/
/// GameStateEvent 两枚固定键族）无枚举实参=None。
pub fn enum_arg_index(native: &RegistrationNative) -> Option<usize> {
    let token = match native.domain {
        EventDomain::GameEvent => "gameevent",
        EventDomain::PlayerEvent => "playerevent",
        EventDomain::PlayerUnitEvent => "playerunitevent",
        EventDomain::UnitEvent => "unitevent",
        EventDomain::PlayerStateEvent => "playerstate",
        EventDomain::UnitStateEvent => "unitstate",
        EventDomain::ObjectParam => return None,
    };
    let sig = crate::jass::native(native.name)?.sig;
    handle_token_index(sig, token)
}

/// 签名内 `H<token>` 形参序号（0 基；`;`/空格跳过、单字母各一参——与
/// `tick_exec::sig_argc` 同文法）。
fn handle_token_index(sig: &str, token: &str) -> Option<usize> {
    let body = &sig[1..sig.find(')')?];
    let b = body.as_bytes();
    let (mut idx, mut i) = (0usize, 0usize);
    while i < b.len() {
        match b[i] {
            b';' | b' ' => i += 1,
            b'H' => {
                let start = i + 1;
                i = start;
                while i < b.len() && b[i].is_ascii_lowercase() {
                    i += 1;
                }
                if &body[start..i] == token {
                    return Some(idx);
                }
                idx += 1;
            }
            b'B' | b'C' | b'I' | b'R' | b'S' | b'V' => {
                i += 1;
                idx += 1;
            }
            _ => i += 1,
        }
    }
    None
}

/// 一条注册记录（注册链五步的产品面产物：键+触发器+序号）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TriggerEventRegistration {
    /// 注册序（返回句柄序=Hevent 注册序的产品面）。
    pub seq: u32,
    /// 注册 native 行。
    pub native: &'static RegistrationNative,
    /// 事件键（对象参数族=None=源侧承载）。
    pub key: Option<u32>,
    /// 目标触发器句柄。
    pub trigger: i32,
}

/// 注册拒绝（结构化；对应注册链①③步门）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerEventReject {
    /// 未在注册族 21 表（不造面）。
    UnknownNative,
    /// FUN_6f1d1410 型门：句柄空/非触发器对象。
    TriggerNotResolved,
    /// 值域门（第③步）。
    Domain(DomainReject),
}

/// 触发器事件注册表（注册侧模型；分发侧=dispatch）。
#[derive(Debug, Default)]
pub struct TriggerEventRegistry {
    registrations: Vec<TriggerEventRegistration>,
}

impl TriggerEventRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// 注册（注册链五步可执行面：①型门→③值域门+键算术→⑤记录）。
    ///
    /// `enum_value`=枚举域族实参（对象参数族=None）；第②④步（解码 thunk/
    /// 订阅体）=引擎侧源对象挂接，产品面以键+句柄记录承载（订阅原语
    /// FUN_6f0437e0=源 vt 槽2，源域未建模不实现）。
    pub fn register(
        &mut self,
        host: &TriggerHost,
        native_name: &str,
        trigger: i32,
        enum_value: Option<u32>,
    ) -> Result<TriggerEventRegistration, TriggerEventReject> {
        let Some(native) = registration_native(native_name) else {
            return Err(TriggerEventReject::UnknownNative);
        };
        // ①型门：句柄须解析为 CTriggerWar3（'lga+' 门的产品面=对象表查询）。
        if !matches!(host.object(trigger), Some(TrigObj::Trigger { .. })) {
            return Err(TriggerEventReject::TriggerNotResolved);
        }
        let key = event_key(native, enum_value).map_err(TriggerEventReject::Domain)?;
        let seq = self.registrations.len() as u32 + 1;
        let rec = TriggerEventRegistration {
            seq,
            native,
            key,
            trigger,
        };
        self.registrations.push(rec);
        Ok(rec)
    }

    /// 注册记录（保序）。
    pub fn registrations(&self) -> &[TriggerEventRegistration] {
        &self.registrations
    }

    /// 按事件键查注册（分发站入口对账：该键下的目标触发器集）。
    pub fn registered_for(&self, key: u32) -> Vec<i32> {
        self.registrations
            .iter()
            .filter(|r| r.key == Some(key))
            .map(|r| r.trigger)
            .collect()
    }
}

/// 分发站可观察面（FUN_6f27b0b0 逐门结果）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchOutcome {
    /// FUN_6f037350 解析失败/型门不过（事件对象 +0xc 源→目标触发器链断）。
    TriggerNotResolved,
    /// `[trig+0x20]!=0` 使能门挡。
    Disabled,
    /// 特例键 0x80274：待决计数递减 clamp≥0，返 1（不清栈不点火）。
    PendingDecrement { remaining: i32 },
    /// 源有效性门挡（`[[源+0xc]+0x28]&[+0x24]==0xffffffff`——读数供给）。
    SourceInvalid,
    /// 点火完成（FUN_6f27c020 全序）。
    Fired(FireReport),
    /// 真评估结构化停（P② boolexpr vt+0x78 求值体未取；计数 ++ 已按引擎序
    /// 先行落账——点火头 ++ 先于评估）。
    EvalBlocked { what: &'static str, anchor: u32 },
}

/// 点火报告（FUN_6f27c020 计数/门/动作环）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FireReport {
    /// [trig+0x58] 求值计数（点火头 ++ 后）。
    pub eval_count_058: u32,
    /// +0x64 单元 kind≠0 门（Real=触发器 `gate_kind_064` 字段；false=不评估
    /// 不执行）。
    pub kind_gate_open: bool,
    /// FUN_6f279170 评估是否执行（kind 门开才走）。
    pub evaluated: bool,
    /// 评估结果（TEST 位；true=过执行门）。
    pub eval_passed: bool,
    /// [trig+0x5c] 执行计数（TEST 过后 ++）。
    pub exec_count_05c: u32,
    /// 动作环推入动作数（FUN_6f279d80(0)→pending）。
    pub actions_queued: usize,
}

/// 点火体评估输入（FUN_6f27c020 的 kind 门+FUN_6f279170 评估供给面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvalInput {
    /// 读数供给（宿主/既有测试面）：`gate_kind`=[trig+0x64] 单元算子码读数
    /// （P③ 未决不推导）；`result`=聚合器返回值读数。
    Reading { gate_kind: u8, result: bool },
    /// 真评估（M① 已闭）：gate kind=触发器 `gate_kind_064` 字段；评估=
    /// [`TriggerHost::aggregate`]（FUN_6f278bb0 折算环+FUN_6f279170 七槽表
    /// 真执行；条件在档=P② 结构化停）。
    Real,
}

/// 分发站（FUN_6f27b0b0→FUN_6f27c020 可执行转录）。
///
/// `source_valid`=源有效性门读数（源对象内部域未建模——读数供给）。
/// **无自主触发面**——本函数只被显式调用（源侧 walker=E-0231 增补Q 定谳
/// FUN_6f0370f0；消费接线=`crate::script_runtime::tick_exec`）。
pub fn dispatch(
    host: &mut TriggerHost,
    target_trigger: i32,
    event_key: u32,
    source_valid: bool,
    eval: EvalInput,
) -> DispatchOutcome {
    // 解析+型门（FUN_6f037350→'lga+'）——读面一次绑定。
    let (flag_020, pending_060, eval_count, exec_count, gate_kind_field) =
        match host.trigger_mut(target_trigger) {
            Some(TrigObj::Trigger {
                flag_020,
                pending_060,
                gate_kind_064,
                eval_count_058,
                exec_count_05c,
                ..
            }) => (
                *flag_020,
                *pending_060,
                *eval_count_058,
                *exec_count_05c,
                *gate_kind_064,
            ),
            _ => return DispatchOutcome::TriggerNotResolved,
        };
    // 使能门（[+0x20]==0 放行）。
    if flag_020 != 0 {
        return DispatchOutcome::Disabled;
    }
    // 特例键 0x80274：待决计数递减 clamp≥0，返 1 不点火。
    if event_key == KEY_PENDING_DECREMENT {
        let remaining = (pending_060 - 1).max(0);
        if let Some(TrigObj::Trigger { pending_060, .. }) = host.trigger_mut(target_trigger) {
            *pending_060 = remaining;
        }
        return DispatchOutcome::PendingDecrement { remaining };
    }
    // 源有效性门（读数供给）。
    if !source_valid {
        return DispatchOutcome::SourceInvalid;
    }
    // 上下文栈四压 {2,trig,0}/{4,源,1}/{5,源句柄,1}/{6,键−0x80200}（形状
    // 登记；栈域未建模；槽 5 读回消费=GetExpiredTimer——tick_exec 承载）
    // → 点火体 FUN_6f27c020：**[+0x58]++ 先行**（引擎序：++→kind 门→评估）。
    let new_eval_count = eval_count + 1;
    if let Some(TrigObj::Trigger { eval_count_058, .. }) = host.trigger_mut(target_trigger) {
        *eval_count_058 = new_eval_count;
    }
    let (gate_kind, eval_result) = match eval {
        EvalInput::Reading { gate_kind, result } => (gate_kind, result),
        EvalInput::Real => {
            if gate_kind_field != 0 {
                match host.aggregate(target_trigger, new_eval_count) {
                    Ok(result) => (gate_kind_field, result),
                    Err(e) => {
                        return DispatchOutcome::EvalBlocked {
                            what: e.what,
                            anchor: e.anchor,
                        }
                    }
                }
            } else {
                (gate_kind_field, false)
            }
        }
    };
    let kind_gate_open = gate_kind != 0;
    let (evaluated, eval_passed) = if kind_gate_open {
        // FUN_6f279170 评估；TEST 位=执行门。
        (true, eval_result)
    } else {
        (false, false)
    };
    // 聚合器全支写 [trig+0x74]=result（M①；勘正：原实现仅 TEST 过写——评估
    // 执行即写）。Real 面 aggregate 内已写；Reading 面在此补写。
    if evaluated {
        if matches!(eval, EvalInput::Reading { .. }) {
            if let Some(TrigObj::Trigger {
                last_result_074, ..
            }) = host.trigger_mut(target_trigger)
            {
                *last_result_074 = i32::from(eval_result);
            }
        }
    }
    let mut new_exec_count = exec_count;
    let mut actions_queued = 0;
    if evaluated && eval_passed {
        new_exec_count += 1;
        if let Some(TrigObj::Trigger { exec_count_05c, .. }) = host.trigger_mut(target_trigger) {
            *exec_count_05c = new_exec_count;
        }
        // 动作环 FUN_6f279d80(0)——与 TriggerExecute 同环（pending 推入）。
        actions_queued = host.push_actions_for_fire(target_trigger);
    }
    DispatchOutcome::Fired(FireReport {
        eval_count_058: new_eval_count,
        kind_gate_open,
        evaluated,
        eval_passed,
        exec_count_05c: new_exec_count,
        actions_queued,
    })
}
