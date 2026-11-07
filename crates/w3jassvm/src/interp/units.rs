//! 单位域 native（最小单位身份表：身份 + 位置 + 朝向 + 用户数据）。
//!
//! 这是 JASS 视角的实体底账，不是 w3sim 的战斗模拟——模拟层接进来时以
//! 本表为桥（脚本经 native 改位置/生死，模拟读表进 tick）。表随域走
//! （表 + native + 测试一体），不进 sched：调度器管时间/集合/上下文，
//! 单位域自包含，且 sched 已近体量软目标。
//!
//! 语义锁（语料实证，1.26 签名照抄）：
//! - CreateUnit(player, unitid, x, y, face)：face 为角度（GetUnitFacing
//!   同单位制），原样存取不做规范化；
//! - **KillUnit ≠ RemoveUnit**：死单位保留在表里——引擎尸体衰变前仍被
//!   GroupEnumUnits* 枚举到；RemoveUnit 才出表（出表即永不再枚举）；
//! - **KillUnit 归零 life**：官方死亡判词 `GetUnitState(u, LIFE) <= 0`
//!   （Blizzard.j:3308）要求死单位读 0——迁移时同步写零；
//! - 查询面全是 constant native（GetUnitX/Y/Facing/TypeId/OwningPlayer/
//!   GetUnitUserData）——引擎保证无副作用，我们也只读。
//! - Get/SetUnitState 四槽（LIFE/MAX_LIFE/MANA/MAX_MANA，码表见 states
//!   域）：普通可写状态槽，写生命走阈值分发 + 非正即死（语义见 states）。
//!
//! **假设而非实证**（记此处待定案）：null/已移除单位的查询 = 类型零值
//! （位置 0.0、UserData 0、OwningPlayer null）；CreateUnit 的 player 参数
//! 为 null 时归中立被动槽 15（引擎未定义，中立归属是无主兜底）。死亡事件
//! 在 KillUnit 调用栈内同步分发（触发语义与触发序假设见 events 模块）。
//! 位置迁移族（SetUnitX/Y/Position[Loc]）改完后做 region 边界穿越分发、
//! CreateUnit 入界 / RemoveUnit 离界（语义与触发序假设见 regions 模块）——
//! SetUnitPosition 与 SetUnitX/Y 引擎里有寻路挤兑差异，本表无路径层，
//! 行为等价（如实记录）。

use crate::value::{Handle, Value, PLAYER_BASE};
use crate::ExecError;

/// 名字域（GetUnitName/GetObjectName）：只读展示面，独立成文件（§4.1）
mod names;

/// 中立被动槽（CreateUnit 无主时的兜底归属；bj_PLAYER_NEUTRAL_PASSIVE=15 实证）
const NEUTRAL_PASSIVE: u32 = 15;

pub(crate) struct Unit {
    pub(crate) handle: Handle,
    /// 归属玩家柄
    pub(crate) owner: Handle,
    /// 单位类型 4CC（'hfoo' 等，原样整数存取）
    pub(crate) typeid: i32,
    pub(crate) x: f32,
    pub(crate) y: f32,
    /// 朝向（度）
    pub(crate) face: f32,
    /// KillUnit 置 false；死单位仍可枚举（RemoveUnit 才出表）
    pub(crate) alive: bool,
    /// SetUnitUserData 的脚本侧挂载位（引擎每个单位一个整数槽，社区惯用法）
    pub(crate) userdata: i32,
    /// 状态四槽（码表见 states 域）。无对象目录时初值 0；backend 提供
    /// UnitInitialState 时在 region enter 前替换为对象数值。
    pub(crate) life: f32,
    pub(crate) mana: f32,
    pub(crate) max_life: f32,
    pub(crate) max_mana: f32,
    /// 技能记账槽（native 分发在 abilities 域；添加序 = 遍历序）。
    /// 死单位保留（引擎同构）；RemoveUnit 随单位整体出表
    pub(crate) abilities: Vec<AbilityEntry>,
    /// 分类位（IsUnitType 谓词面，分发在 classify 域；真值随出生状态写入）
    pub(crate) class: super::classify::UnitClassification,
    /// 眩晕运行态（3.11c buff 回灌面）：世界 BuffEvent 经桥 set_world_stunned
    /// 写入——IsUnitType(STUNNED) 的真值源。VM 内生默认 false
    pub(crate) stunned: bool,
    /// 最近一次受令的 order id（GetUnitCurrentOrder 的应答，发令事件族）：
    /// 仅脚本 Issue* 路径记账（受理时写入）——世界侧玩家令不回写（余量，
    /// 记档）；0 = 无令（引擎同构：无令单位答 0）
    pub(crate) current_order: i32,
    /// 索敌范围台账（Get/SetUnitAcquireRange；码借道 states::ACQUIRE_RANGE）。
    /// 世界在场时权威值 = Def.aggro（经 unit_state 通道），本槽只作独立
    /// VM 的本地值与 SetUnitAcquireRange 的直通写面（168 刀）
    pub(crate) acquire_range: f32,
    /// 点值（GetUnitPointValue 的应答；upoi → UnitData.points 经
    /// UnitInitialState 出生种子，175 刀）。无目录 0
    pub(crate) point_value: i32,
}

/// 技能记账条目：4CC 技能码 + 等级 + 永久标记
/// （UnitMakeAbilityPermanent 的位——变形管线接线前记账不消费）
pub(crate) struct AbilityEntry {
    pub(crate) code: i32,
    pub(crate) level: i32,
    pub(crate) permanent: bool,
    /// 授予来源容器码（279 刀）：0 = 直挂（UnitAddAbility/出生册）；
    /// 非 0 = Aspb 容器展开条目（摘该书时连带拆除；同码由两本不同
    /// 书各授一条互不牵连——引擎「技能实例带来源」的记账形态）
    pub(crate) book: i32,
}

impl Unit {
    /// 状态槽读写。调用方已做码校验（states::state_code 只放行记账过的
    /// 0..3；ACQUIRE_RANGE=4 不经 Convert 面、由 Get/SetUnitAcquireRange
    /// 专用臂直达），`_` 分支是不可达兜底（读 0 写空转）
    pub(crate) fn state(&self, code: u32) -> f32 {
        match code {
            super::states::LIFE => self.life,
            super::states::MAX_LIFE => self.max_life,
            super::states::MANA => self.mana,
            super::states::ACQUIRE_RANGE => self.acquire_range,
            _ => self.max_mana,
        }
    }

    pub(crate) fn set_state(&mut self, code: u32, v: f32) {
        match code {
            super::states::LIFE => self.life = v,
            super::states::MAX_LIFE => self.max_life = v,
            super::states::MANA => self.mana = v,
            super::states::ACQUIRE_RANGE => self.acquire_range = v,
            _ => self.max_mana = v,
        }
    }
}

/// 单位表：创建序存放（alloc_handle 单调 → = id 升序）。
/// **枚举候选一律按此序产出**——确定性纪律（同脚本同枚举序，锁步前提）。
/// 候选以快照返回（Vec<Handle>），调用方先取快照再跑回调，避免跨可变借用
pub(crate) struct UnitTable {
    units: Vec<Unit>,
    /// 名字表（183 刀）：4CC → `Name=`（桥从对象目录侧表搬运——VM 不持有
    /// objdata，构建图隔离同 item_catalog/unit_prices 先例）。无目录的
    /// 独立 VM 是空表，native 答空串（零值桩同行为）
    names: std::collections::BTreeMap<i32, String>,
    /// 英雄名册：4CC → `Propernames=` 逗号表（保序保重）
    proper_names: std::collections::BTreeMap<i32, Vec<String>>,
    /// 每类型创建计数（名册轮取序号；1 = 该类型首只）。只按类型增减，
    /// 不参与遍历——确定性纪律同表内其余结构
    name_seq: std::collections::BTreeMap<i32, u32>,
}

impl UnitTable {
    pub(crate) fn new() -> Self {
        Self {
            units: Vec::new(),
            names: std::collections::BTreeMap::new(),
            proper_names: std::collections::BTreeMap::new(),
            name_seq: std::collections::BTreeMap::new(),
        }
    }

    /// 注入名字两表（桥在脚本执行前调；重复注入 = 整表替换）
    pub(crate) fn set_names(
        &mut self,
        names: std::collections::BTreeMap<i32, String>,
        proper_names: std::collections::BTreeMap<i32, Vec<String>>,
    ) {
        self.names = names;
        self.proper_names = proper_names;
    }

    /// 对象名（`GetUnitName`/`GetObjectName` 的取值源）
    pub(crate) fn name_of(&self, typeid: i32) -> Option<&str> {
        self.names.get(&typeid).map(String::as_str)
    }

    /// 英雄名：按该类型的**创建序**轮取名册（原版：同 rawcode 第二只拿
    /// 第二个名字，名册用尽回到第一个）。名字表缺席 → None（答空串）
    pub(crate) fn proper_name_for(&self, typeid: i32) -> Option<&str> {
        let list = self.proper_names.get(&typeid)?;
        if list.is_empty() {
            return None;
        }
        // 未在创建表里（如复活改类型/脚本外造的单位）按首只处理
        let seq = self.name_seq.get(&typeid).copied().unwrap_or(1).max(1);
        let idx = (seq as usize - 1) % list.len();
        Some(list[idx].as_str())
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn create(
        &mut self,
        handle: Handle,
        owner: Handle,
        typeid: i32,
        x: f32,
        y: f32,
        face: f32,
    ) {
        // 名册轮取序号：该类型第几只（GetHeroProperName 用，见 proper_name_for）
        *self.name_seq.entry(typeid).or_insert(0) += 1;
        self.units.push(Unit {
            handle,
            owner,
            typeid,
            x,
            y,
            face,
            alive: true,
            userdata: 0,
            life: 0.0,
            mana: 0.0,
            max_life: 0.0,
            max_mana: 0.0,
            abilities: Vec::new(),
            class: super::classify::UnitClassification::default(),
            stunned: false,
            current_order: 0,
            acquire_range: 0.0,
            point_value: 0,
        });
    }

    pub(crate) fn remove(&mut self, h: Handle) {
        self.units.retain(|u| u.handle != h);
    }

    /// 标记死亡（同时归零 life——官方判词 `GetUnitState(u, LIFE) <= 0`
    /// 要求死单位读 0）。返回是否发生存活→死亡迁移——死亡事件只在迁移时
    /// 发一次（已死/已移除再 Kill = false，见 events 域的触发语义）
    pub(crate) fn kill(&mut self, h: Handle) -> bool {
        if let Some(u) = self.units.iter_mut().find(|u| u.handle == h) {
            if u.alive {
                u.alive = false;
                u.life = 0.0;
                return true;
            }
        }
        false
    }

    pub(crate) fn get(&self, h: Handle) -> Option<&Unit> {
        self.units.iter().find(|u| u.handle == h)
    }

    pub(crate) fn get_mut(&mut self, h: Handle) -> Option<&mut Unit> {
        self.units.iter_mut().find(|u| u.handle == h)
    }

    /// 指定玩家的候选（创建序）
    pub(crate) fn of_player(&self, p: Handle) -> Vec<Handle> {
        self.units
            .iter()
            .filter(|u| u.owner == p)
            .map(|u| u.handle)
            .collect()
    }

    /// 指定单位类型（4CC 原样整数）的候选（创建序）。引擎的「同类型」=
    /// 同一类型码——`GroupEnumUnitsOfType(g, "hfoo", …)` 的 unitname 字面量
    /// 就是类型码的 4CC 文本，文本→码的解析在调用侧（groups 域 fourcc_of）。
    pub(crate) fn of_type(&self, typeid: i32) -> Vec<Handle> {
        self.units
            .iter()
            .filter(|u| u.typeid == typeid)
            .map(|u| u.handle)
            .collect()
    }

    /// 圆内候选（创建序）。**平方距离比较，不开方**——开方是超越函数
    /// （确定性纪律禁用），平方比较同时更精确：dx²+dy² <= r² 逐位可推。
    /// r < 0 → 空；r = 0 → 恰在圆心的单位（边界含等号）
    pub(crate) fn in_range(&self, x: f32, y: f32, r: f32) -> Vec<Handle> {
        if r < 0.0 {
            return Vec::new();
        }
        let r2 = r * r;
        self.units
            .iter()
            .filter(|u| {
                let (dx, dy) = (u.x - x, u.y - y);
                dx * dx + dy * dy <= r2
            })
            .map(|u| u.handle)
            .collect()
    }

    /// 矩形内候选（创建序，闭区间含四边——与 in_range 的边界等号同规）
    pub(crate) fn in_rect(&self, minx: f32, miny: f32, maxx: f32, maxy: f32) -> Vec<Handle> {
        self.units
            .iter()
            .filter(|u| u.x >= minx && u.x <= maxx && u.y >= miny && u.y <= maxy)
            .map(|u| u.handle)
            .collect()
    }

    /// 活单位 (句柄, x, y) 全表快照（创建序）——入圈域同步尾拍的成对
    /// 评估基线（before 快照与 now 现位都从这里取，同序可比）
    pub(crate) fn alive_positions(&self) -> Vec<(Handle, f32, f32)> {
        self.units
            .iter()
            .filter(|u| u.alive)
            .map(|u| (u.handle, u.x, u.y))
            .collect()
    }
}

impl Default for UnitTable {
    fn default() -> Self {
        Self::new()
    }
}

/// 命中单位域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let handle = |i: usize| args.get(i).and_then(Value::as_handle);
    let num = |i: usize| args.get(i).map_or(0.0, Value::as_num);
    let int = |i: usize| match args.get(i) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    };
    let r = |v: Value| Some(Ok(v));
    if let Some(r) = names::native(it, name, args) {
        return Some(r);
    }
    match name {
        "CreateUnit" => {
            // 无主（null/错型）归中立被动 15；类型检查过的脚本到不了错型分支
            let owner = handle(0).unwrap_or(Handle(PLAYER_BASE + NEUTRAL_PASSIVE));
            let (x, y) = (num(2), num(3));
            let h = it.alloc_handle();
            it.units.create(h, owner, int(1), x, y, num(4));
            super::sim::on_unit_created(it, h, true);
            // 落点在 region 内 = enter（假设档见 regions 模块）；
            // 落点已入圈 = 入圈（假设档见 inrange 模块，同规）
            if let Err(e) = super::regions::on_unit_created(it, h, x, y) {
                return Some(Err(e));
            }
            Some(super::inrange::on_unit_created(it, h, x, y).map(|_| Value::Handle(h)))
        }
        // 位置取自 location（Blizzard.j 的 CreateNUnitsAtLoc 包装循环走这里；
        // null/坏柄 loc → (0,0) 创建，假设档——引擎真值未证，记此待探针）
        "CreateUnitAtLoc" => {
            let owner = handle(0).unwrap_or(Handle(PLAYER_BASE + NEUTRAL_PASSIVE));
            let (x, y) = handle(2)
                .and_then(|l| it.geom.loc_get(l))
                .unwrap_or((0.0, 0.0));
            let h = it.alloc_handle();
            it.units.create(h, owner, int(1), x, y, num(3));
            super::sim::on_unit_created(it, h, true);
            if let Err(e) = super::regions::on_unit_created(it, h, x, y) {
                return Some(Err(e));
            }
            Some(super::inrange::on_unit_created(it, h, x, y).map(|_| Value::Handle(h)))
        }
        // 归属迁移（91 刀）：VM 记账改主 + 世界实体归属/阵营随主（桥经
        // sim::on_unit_owner）。DotA 选人链的定案实证——ZO1（war3map.j:8165）
        // 把十英雄逐个 SetUnitOwner 到 BO/CO 玩家，零值桩时代该链全断、
        // 脚本世界所有权闸全关。colorChange 暂不消费（3.9 渲染面）
        "SetUnitOwner" => {
            if let (Some(h), Some(p)) = (handle(0), handle(1)) {
                if let Some(u) = it.units.get_mut(h) {
                    u.owner = p;
                }
                let slot = match p.0.checked_sub(PLAYER_BASE) {
                    Some(s) => s.min(15) as u8,
                    _ => 15, // 中立被动（与 sim::NEUTRAL_SLOT 同值）
                };
                super::sim::on_unit_owner(it, h, slot);
            }
            r(Value::Null)
        }
        "KillUnit" => {
            if let Some(h) = handle(0) {
                // 存活→死亡迁移才同步分发死亡事件（回调错误原样上抛，同时间泵）
                if it.units.kill(h) {
                    // 世界侧同步移除 + 映射清理（3.5 双向死亡同步）
                    super::sim::on_unit_killed(it, h);
                    // 脚本自杀无击杀者（GetKillingUnit 答 null——五十五刀）
                    return Some(super::events::fire_unit_death(it, h, None).map(|_| Value::Null));
                }
            }
            r(Value::Null)
        }
        "RemoveUnit" => {
            if let Some(h) = handle(0) {
                // 出表前取位置：界内 → leave（假设档见 regions 模块）
                let pos = it.units.get(h).map(|u| (u.x, u.y));
                it.units.remove(h);
                // 世界侧同步移除 + 映射清理（3.5 双向死亡同步）
                super::sim::on_unit_killed(it, h);
                if let Some((x, y)) = pos {
                    return Some(super::regions::on_unit_removed(it, h, x, y).map(|_| Value::Null));
                }
            }
            r(Value::Null)
        }
        // 位置迁移族：改完后做 region 边界穿越分发（事件语义见 regions 模块）
        "SetUnitX" | "SetUnitY" | "SetUnitPosition" | "SetUnitPositionLoc" => {
            let h = handle(0)?;
            // PositionLoc 的目标取自 location（null/已移除 → 空转，与几何域同规）
            let target = match name {
                "SetUnitX" => (num(1), 0.0),
                "SetUnitY" => (0.0, num(1)),
                "SetUnitPosition" => (num(1), num(2)),
                _ => match handle(1).and_then(|l| it.geom.loc_get(l)) {
                    Some(p) => p,
                    None => return r(Value::Null),
                },
            };
            let crossed = super::sim::spatial::read(it, h).and_then(|old| {
                let new = match name {
                    "SetUnitX" => (target.0, old.1),
                    "SetUnitY" => (old.0, target.1),
                    _ => target,
                };
                super::sim::spatial::write(it, h, new.0, new.1).map(|new| (old, new))
            });
            if let Some((old, new)) = crossed {
                if let Err(e) = super::regions::on_unit_moved(it, h, old, new) {
                    return Some(Err(e));
                }
                // 入圈边沿分发（锚点/候选两方向，见 inrange 模块）
                return Some(super::inrange::on_unit_moved(it, h, old, new).map(|_| Value::Null));
            }
            r(Value::Null)
        }
        // 状态面：四槽读写（码经 states 域记账校验；null/未知 = 零值/空转）
        "GetUnitState" | "GetWidgetLife" => {
            let code = if name == "GetWidgetLife" {
                Some(super::states::LIFE)
            } else {
                handle(1).and_then(|s| it.states.state_code(s))
            };
            let v = match (handle(0), code) {
                (Some(h), Some(c)) => super::sim::vitals::read(it, h, c),
                _ => 0.0,
            };
            r(Value::Real(v))
        }
        "SetUnitState" | "SetWidgetLife" => {
            let code = if name == "SetWidgetLife" {
                Some(super::states::LIFE)
            } else {
                handle(1).and_then(|s| it.states.state_code(s))
            };
            let (Some(h), Some(code)) = (handle(0), code) else {
                return r(Value::Null);
            };
            let old = super::sim::vitals::read(it, h, code);
            match it.units.get(h) {
                Some(u) => {
                    // 死单位生命恒 0（kill 归零的不变式，官方判词 LIFE<=0
                    // 要求）——写生命空转，不触发阈值也不复活（假设档）
                    if code == super::states::LIFE && !u.alive {
                        return r(Value::Null);
                    }
                }
                None => return r(Value::Null),
            }
            let new = super::sim::vitals::write(
                it,
                h,
                code,
                num(if name == "SetWidgetLife" { 1 } else { 2 }),
            );
            // 阈值先行：写入边沿分发（假设档见 states 模块）
            if let Some(e) = super::states::on_state_changed(it, h, code, old, new).err() {
                return Some(Err(e));
            }
            // 写非正生命给活单位 = 死亡迁移（真引擎语义；迁移才发死亡）
            if code == super::states::LIFE && new <= 0.0 && it.units.kill(h) {
                // 世界侧同步移除 + 映射清理（3.5 双向死亡同步，与 KillUnit 同径）
                super::sim::on_unit_killed(it, h);
                // 写状态自杀无击杀者
                return Some(super::events::fire_unit_death(it, h, None).map(|_| Value::Null));
            }
            r(Value::Null)
        }
        // 索敌范围读写对（168 刀）：CU2 塔系统注册门 GetUnitAcquireRange!=0
        // 的读面（war3map.j:29734，零值时代整段被跳过）。读真值源 = 世界
        // Def.aggro（objdata acquisition_range 自 3.1 接线，经 unit_state
        // 内部码 4 通道）；写侧台账直通（脚本对 N0 设 150 ×3 处，
        // SetUnitInvulnerable 先例）。不走 Convert 码面/阈值分发
        "GetUnitAcquireRange" => {
            let v = match handle(0) {
                Some(h) if it.units.get(h).is_some() => {
                    super::sim::vitals::read(it, h, super::states::ACQUIRE_RANGE)
                }
                _ => 0.0,
            };
            r(Value::Real(v))
        }
        "SetUnitAcquireRange" => {
            if let Some(h) = handle(0) {
                if it.units.get(h).is_some() {
                    super::sim::vitals::write(it, h, super::states::ACQUIRE_RANGE, num(1));
                }
            }
            r(Value::Null)
        }
        "SetUnitFacing" | "SetUnitUserData" => {
            let h = handle(0)?;
            if let Some(u) = it.units.get_mut(h) {
                match name {
                    "SetUnitFacing" => u.face = num(1),
                    _ => u.userdata = int(1),
                }
            }
            r(Value::Null)
        }
        "GetUnitX" | "GetUnitY" => {
            let v = handle(0)
                .and_then(|h| super::sim::spatial::read(it, h))
                .map_or(0.0, |(x, y)| if name == "GetUnitX" { x } else { y });
            r(Value::Real(v))
        }
        "GetUnitFacing" => {
            let v = handle(0)
                .and_then(|h| it.units.get(h))
                .map_or(0.0, |u| u.face);
            r(Value::Real(v))
        }
        "GetUnitTypeId" => r(Value::Int(
            handle(0)
                .and_then(|h| it.units.get(h))
                .map_or(0, |u| u.typeid),
        )),
        // 点值（175 刀卖单位链）：upoi → UnitData.points 出生种子；
        // null/未入表答 0（防御面同族）
        "GetUnitPointValue" => r(Value::Int(
            handle(0)
                .and_then(|h| it.units.get(h))
                .map_or(0, |u| u.point_value),
        )),
        "GetUnitUserData" => r(Value::Int(
            handle(0)
                .and_then(|h| it.units.get(h))
                .map_or(0, |u| u.userdata),
        )),
        "GetOwningPlayer" => r(handle(0)
            .and_then(|h| it.units.get(h))
            .map_or(Value::Null, |u| Value::Handle(u.owner))),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use crate::{Interp, Value};

    const NATIVES: &str = "
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native KillUnit takes unit whichUnit returns nothing
native RemoveUnit takes unit whichUnit returns nothing
native SetUnitX takes unit whichUnit, real newX returns nothing
native SetUnitY takes unit whichUnit, real newY returns nothing
native SetUnitFacing takes unit whichUnit, real facingAngle returns nothing
native SetUnitUserData takes unit whichUnit, integer data returns nothing
native SetUnitAcquireRange takes unit whichUnit, real newAcquireRange returns nothing
constant native GetUnitAcquireRange takes unit whichUnit returns real
constant native GetUnitX takes unit whichUnit returns real
constant native GetUnitY takes unit whichUnit returns real
constant native GetUnitFacing takes unit whichUnit returns real
constant native GetOwningPlayer takes unit whichUnit returns player
constant native GetUnitTypeId takes unit whichUnit returns integer
constant native GetUnitUserData takes unit whichUnit returns integer
native Player takes integer number returns player
native GetPlayerId takes player whichPlayer returns integer
native GetHandleId takes handle h returns integer
";

    fn load(src: &str) -> Interp<'static> {
        let prog = w3jass::parse(&format!("{NATIVES}\n{src}")).expect("语法");
        let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
        let mut it = Interp::new();
        it.load(units);
        it.init_globals().expect("全局初始化");
        it.call("main").expect("main");
        it
    }

    /// SetUnitOwner 记账面（91 刀）：GetOwningPlayer 读回新主；
    /// 世界归属迁移腿由 w3bridge e2e/serve DoD 锁（宿主 assign_hero 同构）
    #[test]
    fn set_unit_owner_roundtrip() {
        let it = load(
            "
globals
unit u = null
integer o1 = -1
integer o2 = -1
integer o3 = -1
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(2), 'hfoo', 0.0, 0.0, 0.0)
    set o1 = GetPlayerId(GetOwningPlayer(u))
    call SetUnitOwner(u, Player(7), false)
    set o2 = GetPlayerId(GetOwningPlayer(u))
    call SetUnitOwner(u, Player(0), true)
    set o3 = GetPlayerId(GetOwningPlayer(u))
endfunction",
        );
        let int = |n: &str| match it.global(n) {
            Some(Value::Int(v)) => *v,
            o => panic!("{n} 应为整数，实际 {o:?}"),
        };
        assert_eq!(int("o1"), 2, "创建主");
        assert_eq!(int("o2"), 7, "SetUnitOwner 后读回新主");
        assert_eq!(int("o3"), 0, "再次改主（colorChange=true 同记账）");
    }

    /// 索敌范围台账对（168 刀）：独立 VM 默认 0 → Set 直通 → Get 读回；
    /// 世界真值腿（Def.aggro）由真图 e2e 锁（CU2 注册门 !=0 激活观测）
    #[test]
    fn acquire_range_ledger_roundtrip() {
        let it = load(
            "
globals
unit u = null
real ar0 = -1.0
real ar1 = -1.0
real ar2 = -1.0
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set ar0 = GetUnitAcquireRange(u)
    call SetUnitAcquireRange(u, 150.0)
    set ar1 = GetUnitAcquireRange(u)
    set ar2 = GetUnitAcquireRange(null)
endfunction",
        );
        let real = |n: &str| match it.global(n) {
            Some(Value::Real(v)) => *v,
            o => panic!("{n} 应为实数，实际 {o:?}"),
        };
        assert_eq!(real("ar0"), 0.0, "独立 VM 默认 0");
        assert_eq!(real("ar1"), 150.0, "Set 后读回（台账直通）");
        assert_eq!(real("ar2"), 0.0, "null 单位答零值");
    }

    /// CreateUnit 全参落表；查询面 roundtrip；Set* 就地改后读到新值；
    /// 类型 4CC 原样存取（脚本侧 'hfoo' 直接比较）
    #[test]
    fn create_query_roundtrip() {
        let it = load(
            "
globals
unit u = null
real px = -1.0
real py = -1.0
real face = -1.0
real px2 = -1.0
real py2 = -1.0
real face2 = -1.0
integer owner = -1
boolean tid_ok = false
integer ud = -1
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(2), 'hfoo', 100.5, -50.0, 270.0)
    set px = GetUnitX(u)
    set py = GetUnitY(u)
    set face = GetUnitFacing(u)
    set owner = GetPlayerId(GetOwningPlayer(u))
    set tid_ok = GetUnitTypeId(u) == 'hfoo'
    call SetUnitX(u, 200.0)
    call SetUnitY(u, 300.0)
    call SetUnitFacing(u, 90.0)
    call SetUnitUserData(u, 77)
    set px2 = GetUnitX(u)
    set py2 = GetUnitY(u)
    set face2 = GetUnitFacing(u)
    set ud = GetUnitUserData(u)
endfunction",
        );
        let real = |n: &str| match it.global(n) {
            Some(Value::Real(v)) => *v,
            o => panic!("{n} 应为实数，实际 {o:?}"),
        };
        assert_eq!(real("px"), 100.5);
        assert_eq!(real("py"), -50.0);
        assert_eq!(real("face"), 270.0, "朝向原样存取（度）");
        assert_eq!(real("px2"), 200.0, "SetUnitX 就地改");
        assert_eq!(real("py2"), 300.0);
        assert_eq!(real("face2"), 90.0);
        assert_eq!(
            it.global("owner"),
            Some(&Value::Int(2)),
            "GetOwningPlayer → GetPlayerId roundtrip"
        );
        assert_eq!(it.global("tid_ok"), Some(&Value::Bool(true)), "4CC 原样");
        assert_eq!(it.global("ud"), Some(&Value::Int(77)), "UserData roundtrip");
    }

    /// 防御面：已移除/未创建单位的查询 = 类型零值，不报错
    #[test]
    fn removed_unit_queries_are_zero() {
        let it = load(
            "
globals
unit u = null
unit ghost = null
real px = -1.0
boolean owner_null = false
integer ud = -1
integer tid = -1
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'hpea', 1.0, 1.0, 0.0)
    call SetUnitUserData(u, 5)
    call RemoveUnit(u)
    set px = GetUnitX(u)
    set owner_null = GetOwningPlayer(u) == null
    set ud = GetUnitUserData(u)
    set tid = GetUnitTypeId(ghost)
endfunction",
        );
        assert_eq!(
            it.global("px"),
            Some(&Value::Real(0.0)),
            "已移除单位位置 = 0.0"
        );
        assert_eq!(
            it.global("owner_null"),
            Some(&Value::Bool(true)),
            "已移除单位归属 = null"
        );
        assert_eq!(it.global("ud"), Some(&Value::Int(0)));
        assert_eq!(it.global("tid"), Some(&Value::Int(0)), "null 单位类型 = 0");
    }

    /// CreateUnit 的 player 参数为 null → 归中立被动槽 15（假设档，见模块注释）
    #[test]
    fn unowned_unit_goes_to_neutral_passive() {
        let it = load(
            "
globals
unit u = null
integer owner = -1
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(null, 'hfoo', 0.0, 0.0, 0.0)
    set owner = GetPlayerId(GetOwningPlayer(u))
endfunction",
        );
        assert_eq!(it.global("owner"), Some(&Value::Int(15)));
    }
}
