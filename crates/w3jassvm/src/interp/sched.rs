//! 引擎调度器：游戏时钟、计时器轮、触发器表、boolexpr 绑定、触发/枚举
//! 上下文栈、组/力容器表。
//!
//! **时间模型 = 宿主推进制**：解释器不自己走时间，宿主（测试 / 将来的服务器
//! tick 循环）按固定步长调 [`crate::Interp::advance_clock`]。f32 定步长累计
//! 是确定性的（IEEE 同操作同结果）；换步长 = 换输入，不破坏"同输入同输出"。
//!
//! 到期语义（对齐引擎"每个游戏循环每计时器至多触发一次"的粒度）：
//! - 每次泵先**快照**当时已到期的回调再逐个执行；泵内新布防（含周期重布防）
//!   一律等下一泵——回调里 `TimerStart(t, 0, ...)` 不会在当前泵内自旋；
//! - 周期计时器重布防用 `到期时刻 + timeout`（相位无漂移，社区实测引擎行为），
//!   不是"从现在起重计"；
//! - 同刻到期按 `(到期时刻, 布防序)` 升序触发；布防序全局单调，
//!   同脚本同结果——锁步纪律延伸到时间事件。
//!
//! 以下是**假设而非实证**（语料不触及，记此处待探针地图定案）：
//! 单次计时器到期后 `TimerGetElapsed` 继续增长（clock − 起点）、
//! `TimerGetRemaining` 恒 0、`TimerGetTimeout` 返回最近一次布防的 timeout；
//! 暂停期间 elapsed/remaining 冻结，恢复时两者按暂停时长整体顺延。

use std::collections::HashMap;
use std::rc::Rc;

use crate::value::Handle;

/// 一次到期待执行的回调（泵的产物，由解释器执行）
pub(crate) struct FireJob {
    /// 排序键：(到期时刻, 布防序, 同计时器内的收集序——handler 先于其绑定的触发器)
    key: (f32, u32, u32),
    pub(crate) kind: FireKind,
}

/// 引擎侧延迟伤害作业（UnitDamagePoint delay>0）：与计时器同泵同键序
pub(crate) struct DamageJob {
    due: f32,
    /// 布防序（与计时器共用计数器 → 同刻排序不冲突）
    seq: u32,
    pub(crate) source: Handle,
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) radius: f32,
    pub(crate) amount: f32,
}

pub(crate) enum FireKind {
    /// TimerStart 的 handler（内部计时器无 handler）
    Handler {
        timer: Handle,
        code: Option<Rc<str>>,
    },
    /// 计时器到期绑定的触发器（内置计时器/expire 事件）。
    /// `timer` = None 表示来自内置计时器（GetExpiredTimer 应答 null）
    Trigger {
        trigger: Handle,
        timer: Option<Handle>,
    },
    /// 引擎侧延迟伤害（UnitDamagePoint 的 delay>0）：落地时才取圈快照
    /// 逐单位走伤害链（damage 域执行；native 侧定时作业的首例）
    Damage {
        source: Handle,
        x: f32,
        y: f32,
        radius: f32,
        amount: f32,
    },
}

/// 正在触发的回调上下文（GetExpiredTimer / GetTriggeringTrigger /
/// GetTriggerUnit / GetTriggerPlayer / GetTriggerEventId / GetTriggeringRegion /
/// GetEventDamage / GetEventDamageSource 读栈顶）
/// 施法上下文（GetSpell* 族的读取面）。ability 是 4CC 整数（非句柄）；
/// 目标四选一（单位/物品/可破坏物/点坐标）由施法管线给出，缺者 None/0
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpellCtx {
    pub ability: i32,
    pub target_unit: Option<Handle>,
    pub target_item: Option<Handle>,
    pub target_destructable: Option<Handle>,
    pub x: f32,
    pub y: f32,
}

/// 聊天上下文（GetEventPlayerChatString/Matched 的读取面）：
/// msg = 玩家实敲全串；matched = 注册串（官方注释语义，恒等注册串）
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChatCtx {
    pub msg: Rc<str>,
    pub matched: Rc<str>,
}

/// Firing 可整体 Default：字面量站点一律 `..Default::default()`，
/// 后续加上下文槽不再逐站补字段
#[derive(Default)]
pub(crate) struct Firing {
    pub(crate) timer: Option<Handle>,
    pub(crate) trigger: Option<Handle>,
    /// 单位事件的当事单位（计时器/触发器事件为 None）
    pub(crate) unit: Option<Handle>,
    /// 玩家单位事件的注册玩家（单位级/计时器事件为 None）
    pub(crate) player: Option<Handle>,
    /// 本次事件注册所用的常量句柄（GetTriggerEventId 的应答；计时器族为 None）
    pub(crate) event: Option<Handle>,
    /// enter/leave region 事件的当事 region（其余事件为 None）
    pub(crate) region: Option<Handle>,
    /// 受击事件的伤害量（GetEventDamage 的应答；其余事件为 None → 读 0.0）
    pub(crate) damage: Option<f32>,
    /// 受击事件的伤害来源单位（GetEventDamageSource 的应答）
    pub(crate) damage_source: Option<Handle>,
    /// 施法五相位事件的上下文（GetSpell* 的应答；其余事件为 None）
    pub(crate) spell: Option<SpellCtx>,
    /// 玩家聊天事件的上下文（GetEventPlayerChatString 的应答）
    pub(crate) chat: Option<ChatCtx>,
}

pub(crate) struct Armed {
    pub(crate) due: f32,
    pub(crate) timeout: f32,
    pub(crate) periodic: bool,
    pub(crate) handler: Option<Rc<str>>,
    pub(crate) arm_seq: u32,
}

pub(crate) struct Timer {
    pub(crate) handle: Handle,
    /// `TriggerRegisterTimerEvent` 的内置计时器：不对脚本暴露，GetExpiredTimer 答 null
    pub(crate) internal: bool,
    pub(crate) armed: Option<Armed>,
    /// Some(暂停时刻)：暂停中（elapsed/remaining 冻结于此）
    pub(crate) paused_at: Option<f32>,
    /// 最近一次布防起点（过期后 elapsed 继续用它算）
    pub(crate) last_started: Option<f32>,
    pub(crate) last_timeout: f32,
    /// `TriggerRegisterTimerExpireEvent` 绑定的触发器（绑定序触发）
    pub(crate) expire_triggers: Vec<Handle>,
}

pub(crate) struct Trigger {
    pub(crate) enabled: bool,
    pub(crate) wait_on_sleeps: bool,
    /// (triggercondition 句柄, 条件函数)；求值 = 按加入序 AND
    pub(crate) conditions: Vec<(Handle, Rc<str>)>,
    /// (triggeraction 句柄, 动作函数)；执行 = 按加入序
    pub(crate) actions: Vec<(Handle, Rc<str>)>,
    pub(crate) eval_count: i32,
    pub(crate) exec_count: i32,
    /// 本触发器经 `TriggerRegisterTimerEvent` 建的内置计时器（销毁时一并拆除）
    pub(crate) own_timers: Vec<Handle>,
}

/// 正在枚举的上下文（ForGroup 的 GetEnumUnit / ForForce 与 ForceEnumPlayers
/// 过滤器的 GetEnumPlayer 读栈顶）——与 Firing 同族的"当前回调看见谁"状态
pub(crate) struct EnumCtx {
    pub(crate) unit: Option<Handle>,
    pub(crate) player: Option<Handle>,
}

/// 句柄集合容器（组/力共用）：容器句柄 id → 成员表。组与力在引擎里同构
/// （有序集合、可枚举、过滤器建模），运行时无子类型——一张表两个实例。
/// **永不遍历 map**（确定性纪律）；成员 Vec = 加入序（FirstOfGroup/枚举序依据）
pub(crate) struct SetTable {
    sets: HashMap<u32, Vec<Handle>>,
}

impl SetTable {
    pub(crate) fn new() -> Self {
        Self {
            sets: HashMap::new(),
        }
    }

    pub(crate) fn create(&mut self, h: Handle) {
        self.sets.insert(h.0, Vec::new());
    }

    pub(crate) fn destroy(&mut self, h: Handle) {
        self.sets.remove(&h.0);
    }

    /// 集合语义：重复加入只占一位（引擎组/力去重，社区共识）
    pub(crate) fn add(&mut self, s: Handle, m: Handle) {
        if let Some(v) = self.sets.get_mut(&s.0) {
            if !v.contains(&m) {
                v.push(m);
            }
        }
    }

    pub(crate) fn remove(&mut self, s: Handle, m: Handle) {
        if let Some(v) = self.sets.get_mut(&s.0) {
            v.retain(|x| *x != m);
        }
    }

    pub(crate) fn clear(&mut self, s: Handle) {
        if let Some(v) = self.sets.get_mut(&s.0) {
            v.clear();
        }
    }

    pub(crate) fn first(&self, s: Handle) -> Option<Handle> {
        self.sets.get(&s.0).and_then(|v| v.first().copied())
    }

    pub(crate) fn contains(&self, s: Handle, m: Handle) -> bool {
        self.sets.get(&s.0).is_some_and(|v| v.contains(&m))
    }

    /// 枚举快照（ForGroup/ForForce 开始时锁定当前成员，见各域模块注释）
    pub(crate) fn snapshot(&self, s: Handle) -> Option<Vec<Handle>> {
        self.sets.get(&s.0).cloned()
    }
}

impl Default for SetTable {
    fn default() -> Self {
        Self::new()
    }
}

pub(crate) struct Scheduler {
    /// 游戏时钟（秒）。宿主固定步长推进；1.26 无 GetGameTime native，不给脚本读
    pub(crate) clock: f32,
    arm_seq: u32,
    /// 创建序存放；到期判定线性扫（脚本计时器个位数到百位，无热点）
    pub(crate) timers: Vec<Timer>,
    /// 按 handle id 查找，**永不遍历**（确定性纪律）
    triggers: HashMap<u32, Trigger>,
    /// Filter/Condition 的 boolexpr 绑定（句柄 → 条件函数）
    boolexprs: HashMap<u32, Rc<str>>,
    /// 组容器表（Group API 域）
    pub(crate) groups: SetTable,
    /// 力容器表（Force API 域）
    pub(crate) forces: SetTable,
    /// 引擎侧延迟伤害作业（到期序收集，与计时器同键统一排序）
    damage_jobs: Vec<DamageJob>,
    firing: Vec<Firing>,
    enum_ctx: Vec<EnumCtx>,
}

impl Scheduler {
    pub(crate) fn new() -> Self {
        Self {
            clock: 0.0,
            arm_seq: 0,
            timers: Vec::new(),
            triggers: HashMap::new(),
            boolexprs: HashMap::new(),
            groups: SetTable::new(),
            forces: SetTable::new(),
            damage_jobs: Vec::new(),
            firing: Vec::new(),
            enum_ctx: Vec::new(),
        }
    }

    // ———— 计时器 ————

    pub(crate) fn add_timer(&mut self, handle: Handle) {
        self.timers.push(Timer {
            handle,
            internal: false,
            armed: None,
            paused_at: None,
            last_started: None,
            last_timeout: 0.0,
            expire_triggers: Vec::new(),
        });
    }

    /// `TriggerRegisterTimerEvent`：建内置计时器并绑定触发器
    pub(crate) fn add_internal_timer(
        &mut self,
        handle: Handle,
        trigger: Handle,
        timeout: f32,
        periodic: bool,
    ) {
        self.arm_seq += 1;
        let seq = self.arm_seq;
        self.timers.push(Timer {
            handle,
            internal: true,
            armed: Some(Armed {
                due: self.clock + timeout,
                timeout,
                periodic,
                handler: None,
                arm_seq: seq,
            }),
            paused_at: None,
            last_started: Some(self.clock),
            last_timeout: timeout,
            expire_triggers: vec![trigger],
        });
    }

    pub(crate) fn remove_timer(&mut self, handle: Handle) {
        self.timers.retain(|t| t.handle != handle);
    }

    fn timer(&self, handle: Handle) -> Option<&Timer> {
        self.timers.iter().find(|t| t.handle == handle)
    }

    pub(crate) fn timer_mut(&mut self, handle: Handle) -> Option<&mut Timer> {
        self.timers.iter_mut().find(|t| t.handle == handle)
    }

    pub(crate) fn timer_start(
        &mut self,
        handle: Handle,
        timeout: f32,
        periodic: bool,
        handler: Option<Rc<str>>,
    ) {
        self.arm_seq += 1;
        let seq = self.arm_seq;
        let clock = self.clock;
        if let Some(t) = self.timers.iter_mut().find(|t| t.handle == handle) {
            t.paused_at = None;
            t.last_started = Some(clock);
            t.last_timeout = timeout;
            t.armed = Some(Armed {
                due: clock + timeout,
                timeout,
                periodic,
                handler,
                arm_seq: seq,
            });
        }
    }

    pub(crate) fn pause_timer(&mut self, handle: Handle) {
        let clock = self.clock;
        if let Some(t) = self.timers.iter_mut().find(|t| t.handle == handle) {
            if t.armed.is_some() && t.paused_at.is_none() {
                t.paused_at = Some(clock);
            }
        }
    }

    pub(crate) fn resume_timer(&mut self, handle: Handle) {
        let clock = self.clock;
        let Some(t) = self.timers.iter_mut().find(|t| t.handle == handle) else {
            return;
        };
        let Some(paused_at) = t.paused_at.take() else {
            return;
        };
        // 恢复 = 整体顺延：due 与起点都加暂停时长（elapsed 不含暂停区间）
        let paused_for = clock - paused_at;
        if let Some(a) = &mut t.armed {
            a.due += paused_for;
        }
        if let Some(start) = &mut t.last_started {
            *start += paused_for;
        }
    }

    pub(crate) fn timer_elapsed(&self, handle: Handle) -> f32 {
        let Some(t) = self.timer(handle) else {
            return 0.0;
        };
        let Some(start) = t.last_started else {
            return 0.0;
        };
        (t.paused_at.unwrap_or(self.clock) - start).max(0.0)
    }

    pub(crate) fn timer_remaining(&self, handle: Handle) -> f32 {
        let Some(t) = self.timer(handle) else {
            return 0.0;
        };
        let Some(a) = &t.armed else { return 0.0 };
        (a.due - t.paused_at.unwrap_or(self.clock)).max(0.0)
    }

    pub(crate) fn timer_timeout(&self, handle: Handle) -> f32 {
        self.timer(handle).map_or(0.0, |t| {
            t.armed.as_ref().map_or(t.last_timeout, |a| a.timeout)
        })
    }

    // ———— 触发器 ————

    pub(crate) fn add_trigger(&mut self, handle: Handle) {
        self.triggers.insert(
            handle.0,
            Trigger {
                enabled: true,
                wait_on_sleeps: true,
                conditions: Vec::new(),
                actions: Vec::new(),
                eval_count: 0,
                exec_count: 0,
                own_timers: Vec::new(),
            },
        );
    }

    /// 销毁触发器并拆除其内置计时器；他人计时器上的 expire 绑定留悬挂
    /// （触发时查无此触发器 → 空转，与引擎"销毁即不再触发"一致）
    pub(crate) fn remove_trigger(&mut self, handle: Handle) {
        if let Some(t) = self.triggers.remove(&handle.0) {
            for h in t.own_timers {
                self.timers.retain(|x| x.handle != h);
            }
        }
    }

    pub(crate) fn trigger(&self, handle: Handle) -> Option<&Trigger> {
        self.triggers.get(&handle.0)
    }

    pub(crate) fn trigger_mut(&mut self, handle: Handle) -> Option<&mut Trigger> {
        self.triggers.get_mut(&handle.0)
    }

    pub(crate) fn trigger_enabled(&self, handle: Handle) -> bool {
        self.triggers.get(&handle.0).is_some_and(|t| t.enabled)
    }

    pub(crate) fn bump_eval(&mut self, handle: Handle) {
        if let Some(t) = self.triggers.get_mut(&handle.0) {
            t.eval_count += 1;
        }
    }

    pub(crate) fn bump_exec(&mut self, handle: Handle) {
        if let Some(t) = self.triggers.get_mut(&handle.0) {
            t.exec_count += 1;
        }
    }

    // ———— boolexpr ————

    pub(crate) fn add_boolexpr(&mut self, handle: Handle, code: Rc<str>) {
        self.boolexprs.insert(handle.0, code);
    }

    pub(crate) fn boolexpr(&self, handle: Handle) -> Option<Rc<str>> {
        self.boolexprs.get(&handle.0).cloned()
    }

    // ———— 触发上下文栈 ————

    pub(crate) fn push_firing(&mut self, f: Firing) {
        self.firing.push(f);
    }

    /// 布防引擎侧延迟伤害作业（与计时器共用 arm_seq → 同刻排序统一）
    pub(crate) fn arm_damage(
        &mut self,
        delay: f32,
        source: Handle,
        x: f32,
        y: f32,
        radius: f32,
        amount: f32,
    ) {
        self.arm_seq += 1;
        self.damage_jobs.push(DamageJob {
            due: self.clock + delay,
            seq: self.arm_seq,
            source,
            x,
            y,
            radius,
            amount,
        });
    }

    pub(crate) fn pop_firing(&mut self) {
        self.firing.pop();
    }

    pub(crate) fn expired_timer(&self) -> Option<Handle> {
        self.firing.last().and_then(|f| f.timer)
    }

    pub(crate) fn triggering_trigger(&self) -> Option<Handle> {
        self.firing.last().and_then(|f| f.trigger)
    }

    pub(crate) fn trigger_unit(&self) -> Option<Handle> {
        self.firing.last().and_then(|f| f.unit)
    }

    pub(crate) fn trigger_player(&self) -> Option<Handle> {
        self.firing.last().and_then(|f| f.player)
    }

    pub(crate) fn trigger_event(&self) -> Option<Handle> {
        self.firing.last().and_then(|f| f.event)
    }

    pub(crate) fn triggering_region(&self) -> Option<Handle> {
        self.firing.last().and_then(|f| f.region)
    }

    /// 受击事件的伤害量（非受击上下文读 0.0——constant native 的零值语义）
    pub(crate) fn event_damage(&self) -> f32 {
        self.firing.last().and_then(|f| f.damage).unwrap_or(0.0)
    }

    pub(crate) fn event_damage_source(&self) -> Option<Handle> {
        self.firing.last().and_then(|f| f.damage_source)
    }

    /// 施法上下文（施法五相位事件内可见；其余事件/裸调用 None）
    pub(crate) fn spell_ctx(&self) -> Option<SpellCtx> {
        self.firing.last().and_then(|f| f.spell)
    }

    /// 聊天上下文（玩家聊天事件内可见；其余事件/裸调用 None）
    pub(crate) fn chat_ctx(&self) -> Option<ChatCtx> {
        self.firing.last().and_then(|f| f.chat.clone())
    }

    // ———— 枚举上下文栈（组/力迭代与过滤器） ————

    pub(crate) fn push_enum(&mut self, e: EnumCtx) {
        self.enum_ctx.push(e);
    }

    pub(crate) fn pop_enum(&mut self) {
        self.enum_ctx.pop();
    }

    pub(crate) fn enum_unit(&self) -> Option<Handle> {
        self.enum_ctx.last().and_then(|e| e.unit)
    }

    pub(crate) fn enum_player(&self) -> Option<Handle> {
        self.enum_ctx.last().and_then(|e| e.player)
    }

    // ———— 泵 ————

    /// 推进时钟并收集到期回调（快照制：见模块注释）。**只收集与重布防，不执行**——
    /// 执行要进解释器（回调是 JASS 代码，会烧燃料、会再布防）
    pub(crate) fn advance(&mut self, dt: f32) -> Vec<FireJob> {
        self.clock += dt;
        let now = self.clock;
        let mut jobs = Vec::new();
        for t in &mut self.timers {
            let Some(a) = &t.armed else { continue };
            if t.paused_at.is_some() || a.due > now {
                continue;
            }
            let ctx_timer = (!t.internal).then_some(t.handle);
            if !t.internal {
                if let Some(code) = &a.handler {
                    jobs.push(FireJob {
                        key: (a.due, a.arm_seq, 0),
                        kind: FireKind::Handler {
                            timer: t.handle,
                            code: Some(code.clone()),
                        },
                    });
                }
            }
            for (i, g) in t.expire_triggers.iter().enumerate() {
                jobs.push(FireJob {
                    key: (a.due, a.arm_seq, 1 + i as u32),
                    kind: FireKind::Trigger {
                        trigger: *g,
                        timer: ctx_timer,
                    },
                });
            }
            // 重布防/解除在收集之后（新布防序 → 下一泵才可再触发）
            self.arm_seq += 1;
            let seq = self.arm_seq;
            let a = t.armed.as_mut().expect("上面已确认 armed 在");
            if a.periodic {
                a.due += a.timeout;
                a.arm_seq = seq;
            } else {
                t.armed = None;
            }
        }
        // 引擎侧延迟伤害：到期者进同一作业流（retain 保序 = 确定性），
        // 未到期者原样留下
        let mut rest = std::mem::take(&mut self.damage_jobs);
        for j in rest.iter().filter(|j| j.due <= now) {
            jobs.push(FireJob {
                key: (j.due, j.seq, 0),
                kind: FireKind::Damage {
                    source: j.source,
                    x: j.x,
                    y: j.y,
                    radius: j.radius,
                    amount: j.amount,
                },
            });
        }
        rest.retain(|j| j.due > now);
        self.damage_jobs = rest;
        jobs.sort_by(|x, y| {
            x.key
                .0
                .total_cmp(&y.key.0)
                .then(x.key.1.cmp(&y.key.1))
                .then(x.key.2.cmp(&y.key.2))
        });
        jobs
    }
}

impl Default for Scheduler {
    fn default() -> Self {
        Self::new()
    }
}
