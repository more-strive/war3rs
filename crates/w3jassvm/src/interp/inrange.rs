//! UnitInRange 域 native（单位入圈边沿事件）。
//!
//! `TriggerRegisterUnitInRange(t, u, r, filter)`——注册「任意单位进入
//! u 的 r 码圈」边沿事件。真图 6.83d 七处注册群依赖（endgame-analysis
//! 定案的整局不终局根因即本域缺席）：兵线段二 NUO 以三会合点 marker
//! （DZ/ZZ/BZ）注册 300 圈，入圈者被改令 `attack` 敌方纵深（U0/II）——
//! 兵过会合点的唯一推进机制；另有 DO2 阵营雾显（全单位 600 圈）、
//! DX3 法力燃烧 dummy（235 圈）、VS4 光环（750 圈）等。
//!
//! 语义锁（真图脚本实证）：
//! - 触发上下文 GetTriggerUnit = **入圈单位**（非锚点）：NUO/CL2 对入圈者
//!   发令/改技能等级，VS4 以 hashtable 反查锚点而 GetTriggerUnit 当候选
//!   判敌我——三处独立消费一致；
//! - filter 与 region enter 同制：分发时求值、false 整个触发器不跑；
//!   filter 内 GetFilterUnit = 入圈候选（EnumCtx 栈，组域过滤同槽）。
//!
//! **假设而非实证**（记此处待定案，待探针地图定案）：
//! - 边沿 = 距离从 >r 跨到 <=r（平方比较含等号，组域 in_range 闭边界
//!   同规）；圈内移动不再触发、出圈后再入圈再触发；引擎无「离开范围」
//!   事件（RemoveUnit/死亡不发）；
//! - 双侧移动等价：候选走向锚点、锚点走向候选都算入圈（脚本迁移路径
//!   两方向各查一遍；世界侧移动统一走同步尾拍的成对快照）；
//! - CreateUnit 落点已入圈 = 入圈（region enter 预置入界同规）；注册时
//!   已在圈内的单位不补触发（注册即基线）；
//! - 死单位不作候选（无移动能力，锚点迁移扫描跳过）；死锚点/已移除锚点
//!   → 注册失效（规格考古定案：引擎保守同判——脚本对 12s 哑兵自配 DEATH
//!   清理，锚亡即挂空转）；触发器销毁后注册悬挂空转（与 expire 绑定同规）；
//! - 无 Convert 常量族，GetTriggerEventId 答 null（region 事件同规）。

use std::rc::Rc;

use crate::value::{Handle, Value};
use crate::ExecError;

#[derive(Clone)]
pub(crate) struct InRangeReg {
    pub(crate) trigger: Handle,
    /// 圈锚点（注册时的单位句柄；单位出表后注册悬挂）
    pub(crate) anchor: Handle,
    pub(crate) range: f32,
    pub(crate) filter: Option<Rc<str>>,
}

/// UnitInRange 注册表：注册序 = 触发序（Vec——确定性纪律，永不迭代
/// HashMap）。`syncing` 是同步尾拍的窗口位：`sync_world_positions`
/// 进行中脚本侧迁移不分发（同一批位移由尾拍成对评估，防双发）。
pub(crate) struct InRangeTable {
    regs: Vec<InRangeReg>,
    pub(crate) syncing: bool,
}

impl InRangeTable {
    pub(crate) fn new() -> Self {
        Self {
            regs: Vec::new(),
            syncing: false,
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.regs.is_empty()
    }

    fn add_reg(&mut self, reg: InRangeReg) {
        self.regs.push(reg);
    }

    /// 注册快照（注册序）——回调可增删注册，先取快照再跑
    fn snapshot(&self) -> Vec<InRangeReg> {
        self.regs.clone()
    }
}

impl Default for InRangeTable {
    fn default() -> Self {
        Self::new()
    }
}

/// 平方距离（§5.5 无开方；f32 乘加即判据，与组域 in_range 同口径）
fn dist_sq(a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (a.0 - b.0, a.1 - b.1);
    dx * dx + dy * dy
}

/// 入圈边沿：旧距 > r 且新距 <= r（含等号）
fn crossed(d_old_sq: f32, d_new_sq: f32, range: f32) -> bool {
    let r_sq = range * range;
    d_old_sq > r_sq && d_new_sq <= r_sq
}

/// 命中 UnitInRange 域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let num = |i: usize| args.get(i).map_or(0.0, Value::as_num);
    match name {
        // (trigger, unit, range, filter)——签名锚见 corpus 测试
        "TriggerRegisterUnitInRange" => {
            let (Some(t), Some(u)) = (handle(0), handle(1)) else {
                return Some(Ok(Value::Null));
            };
            if it.sched.trigger(t).is_none() || it.units.get(u).is_none() {
                return Some(Ok(Value::Null));
            }
            let filter = handle(3).and_then(|b| it.sched.boolexpr(b));
            let e = it.alloc_handle();
            it.inrange.add_reg(InRangeReg {
                trigger: t,
                anchor: u,
                range: num(2),
                filter,
            });
            Some(Ok(Value::Handle(e)))
        }
        _ => None,
    }
}

/// 脚本侧位置迁移的入圈分发（SetUnitX/Y/Position 族与复活落位改完后
/// 调用；世界侧移动不经此处——同步尾拍成对评估）。锚点与候选两方向：
/// 本单位作为候选入他人圈；本单位作为锚点迁移时携带他者入圈。
pub(crate) fn on_unit_moved(
    it: &mut super::Interp<'_>,
    unit: Handle,
    old: (f32, f32),
    new: (f32, f32),
) -> Result<(), ExecError> {
    if it.inrange.syncing || it.inrange.is_empty() || old == new {
        return Ok(());
    }
    for reg in it.inrange.snapshot() {
        if !it.units.get(reg.anchor).is_some_and(|a| a.alive) {
            continue; // 锚点已死/已移除：注册失效（模块注释假设档）
        }
        if reg.anchor != unit {
            // 方向一：本单位入锚点之圈（锚点本调用未动，距离基线一致）
            let Some(a) = it.units.get(reg.anchor) else {
                continue;
            };
            if crossed(
                dist_sq(old, (a.x, a.y)),
                dist_sq(new, (a.x, a.y)),
                reg.range,
            ) {
                fire(it, unit, &reg)?;
            }
        } else {
            // 方向二：锚点迁移，他单位因锚点新位入圈（快照先行——回调可移动）
            for (v, x, y) in it.units.alive_positions() {
                if v == unit {
                    continue;
                }
                if crossed(dist_sq(old, (x, y)), dist_sq(new, (x, y)), reg.range) {
                    fire(it, v, &reg)?;
                }
            }
        }
    }
    Ok(())
}

/// 单位创建落点已入圈 → 入圈（region enter 预置入界同规，假设档见模块注释）
pub(crate) fn on_unit_created(
    it: &mut super::Interp<'_>,
    unit: Handle,
    x: f32,
    y: f32,
) -> Result<(), ExecError> {
    if it.inrange.is_empty() {
        return Ok(());
    }
    for reg in it.inrange.snapshot() {
        if reg.anchor == unit {
            continue;
        }
        let Some(a) = it.units.get(reg.anchor).filter(|a| a.alive) else {
            continue; // 死锚点注册失效（模块注释假设档）
        };
        if dist_sq((x, y), (a.x, a.y)) <= reg.range * reg.range {
            fire(it, unit, &reg)?;
        }
    }
    Ok(())
}

/// 同步尾拍的成对评估：`before` = 同步前全量活单位快照（创建序，由
/// spatial 域取）。每注册 × 每候选比对新旧距离——候选动/锚点动/两者
/// 都动统一覆盖；同步 loop 内的脚本再迁移（区域回调传送）已在快照差
/// 里，不重复点火（on_unit_moved 的 syncing 门拦掉脚本路径分发）。
/// 期间新建的单位不在 `before`（创建钩子已按创建位评估）。
pub(crate) fn on_positions_synced(
    it: &mut super::Interp<'_>,
    before: &[(Handle, f32, f32)],
) -> Result<(), ExecError> {
    if it.inrange.is_empty() {
        return Ok(());
    }
    let now = it.units.alive_positions();
    // 现位查表（只按键读，永不遍历——hashtable 域同纪律）
    let mut now_map = std::collections::HashMap::with_capacity(now.len());
    for &(h, x, y) in &now {
        now_map.insert(h, (x, y));
    }
    for reg in it.inrange.snapshot() {
        let Some(&(_, ax_old, ay_old)) = before.iter().find(|(h, _, _)| *h == reg.anchor) else {
            continue; // 锚点同步期间新建：创建钩子已评估，本拍无旧位可差
        };
        let Some(&(ax, ay)) = now_map.get(&reg.anchor) else {
            continue; // 锚点已被移除：注册悬挂
        };
        let anchor_moved = (ax, ay) != (ax_old, ay_old);
        for &(v, vx_old, vy_old) in before {
            if v == reg.anchor {
                continue;
            }
            let Some(&(vx, vy)) = now_map.get(&v) else {
                continue; // 候选已移除/已死
            };
            // 双静默短路（绝大多数对：兵营对兵营本拍都不动）
            if !anchor_moved && (vx, vy) == (vx_old, vy_old) {
                continue;
            }
            if crossed(
                dist_sq((vx_old, vy_old), (ax_old, ay_old)),
                dist_sq((vx, vy), (ax, ay)),
                reg.range,
            ) {
                fire(it, v, &reg)?;
            }
        }
    }
    Ok(())
}

/// 一次入圈触发：filter 门（EnumCtx+Firing 双栈——GetFilterUnit 与
/// GetTriggerUnit 在 filter 内都指向候选）→ enabled 门 → 条件 → 动作
/// （与 region enter 的 fire_region_regs 同构）
fn fire(it: &mut super::Interp<'_>, candidate: Handle, reg: &InRangeReg) -> Result<(), ExecError> {
    // 死单位不作候选（假设档见模块注释）
    if !it.units.get(candidate).is_some_and(|u| u.alive) {
        return Ok(());
    }
    if let Some(f) = &reg.filter {
        it.sched.push_enum(super::sched::EnumCtx {
            unit: Some(candidate),
            ..Default::default()
        });
        it.sched.push_firing(super::Firing {
            unit: Some(candidate), // filter 在触发器外：GetTriggeringTrigger 为 null
            ..Default::default()
        });
        let pass = it.call_code(f, 0);
        it.sched.pop_firing();
        it.sched.pop_enum();
        if !matches!(pass?, Value::Bool(true)) {
            return Ok(());
        }
    }
    it.sched.push_firing(super::Firing {
        trigger: Some(reg.trigger),
        unit: Some(candidate), // GetTriggerUnit = 入圈单位（语义锁见模块注释）
        ..Default::default()
    });
    let res = super::triggers::fire(it, reg.trigger);
    it.sched.pop_firing();
    res
}

#[cfg(test)]
mod tests;
