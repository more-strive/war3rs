//! AST 解释器（w3jassvm 第一形态；字节码是后续优化，接口不变）。
//!
//! 两条不可妥协的性质：
//! - **确定性**：handle 顺序分配、无哈希迭代参与执行——同一脚本同一结果，
//!   这是未来服务器跑地图脚本进锁步录像的前提；
//! - **有界性**：燃料预算封顶一切执行（每语句/每次调用各耗 1），对抗脚本
//!   的死循环只会得到 `OutOfFuel` 错误，不会挂住服务器。
//!
//! 语义对齐 1.26 运行时：int 32 位回绕、int 除零报错、数组越界（0..=8191）
//! 报错、**错型返回值零化**（return bug 修复语义——返回表达式不做编译期检查，
//! 见 w3jass 类型检查的分歧说明；运行时按函数签名零化，int→real 合法隐转除外）、
//! `debug` 语句不执行。输入假定已过类型检查（CLI 顺序保证）；解释器对
//! 绕过检查的输入只保证不 panic，一律防御性报错。
//!
//! 模块分工：本文件是壳（结构/装载/入口/观测/分发/时间泵）；语句与表达式
//! 执行在 [`exec`]；计时器轮/触发器表/组力容器等引擎状态在 [`sched`]，
//! 其 native 实现按域分文件：[`damage`]（UnitDamageTarget + 受击分发）、
//! [`abilities`]（unit→技能等级记账——DotA buff 系统地基）、
//! [`timers`]（Timer API 全集）、[`triggers`]
//! （触发器计时器事件子集）、[`events`]（单位事件族 + 死亡同步触发）、
//! [`chat`]（玩家聊天注册 + 模式选择指令管道——DotA -ap/-load 面）、
//! [`groups`]（组容器 + 单位枚举）、[`forces`]（力容器 + GetPlayerId）、
//! [`players`]（玩家 16 槽身位/结盟矩阵/经济状态——DotA 出兵经济面）、
//! [`hashtable`]（两级键值容器——1.24+ 补丁版 API）、
//! [`units`]（单位身份表）、[`geometry`]（location/rect 坐标表 + 空间枚举
//! 判据）、[`regions`]（rect/cell 聚合容器 + enter/leave 穿越）、
//! [`states`]（UNIT_STATE/limitop 常量 + 生命/魔法阈值事件）、
//! [`classify`]（UNIT_TYPE 常量族 + IsUnitType 分类谓词）——
//! 单位/几何/事件/region/状态/分类六域的表随域走。
//! 时间模型见 [`sched`] 模块注释：宿主按固定步长泵
//! [`Interp::advance_clock`]，到期回调按 (到期时刻, 布防序) 触发。

mod abilities;
mod camera;
mod chat;
pub(crate) mod classify; // 分类位经 UnitInitialState 出生入表，分发对内
mod cosmetic;
mod damage;
mod env;
pub(crate) mod events; // 事件域：SpellCtx/SpellPhase 经 crate 根 re-export，分发对内
mod exec;
mod fog;
mod forces;
mod gamecache;
mod geometry;
mod groups;
mod hashtable;
mod hero;
pub(crate) mod inrange; // 入圈边沿域：注册/脚本迁移/创建/同步尾拍四入口，分发对内
pub(crate) mod item; // ItemInfo 经 crate 根 re-export，分派对内
mod leaderboard;
pub(crate) mod multiboard;
pub(crate) mod orderev; // 发令事件域：Issue* 点火与 GetOrder* 上下文（对内；码表供 sim 域）
pub(crate) mod players;
mod quest;
mod regions;
mod report; // 观测/报告面（global/快照/native 榜）——§4.1 从根拆出
mod rng;
mod sched;
pub(crate) mod sim; // 桥接域：SimBackend 契约经 crate 根 re-export，分派对内
mod sound;
mod startloc;
mod states;
mod timers;
mod triggers;
mod units;

use std::collections::HashMap;
use std::rc::Rc;

use sched::{FireKind, Firing, Scheduler};
use w3jass::{Decl, FuncDecl, GlobalDecl, Program};

use crate::natives::NativeTable;
use crate::value::{Handle, Kind, Value};

/// 数组下标上限（1.24+ 越界是运行时错误；下界 0）
pub const ARRAY_MAX_INDEX: i32 = 8191;

/// 默认燃料：官方语料初始化用几千，留五个数量级余量给真图脚本
pub const DEFAULT_FUEL: u64 = 50_000_000;

/// 执行错误（行号 0 = 无法定位，如入口查找失败）
#[derive(Debug, Clone, PartialEq)]
pub struct ExecError {
    pub line: u32,
    pub kind: ExecErrorKind,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ExecErrorKind {
    OutOfFuel,
    /// 宿主不得倒退时钟或传入非有限步长。
    InvalidTimeStep,
    UnknownFunction(String),
    UnknownVariable(String),
    /// 对数组整体取值/赋值（缺下标）
    BareArray(String),
    /// 下标越界（0..=8191）或非整数
    BadIndex(i64),
    DivByZero,
    /// exitwhen 逃出了所在函数（没有包住它的 loop）
    ExitOutsideLoop,
    /// 运行时类型不合（类型检查过的脚本到不了这里；防御性报错）
    BadValue(String),
}

impl std::fmt::Display for ExecError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.kind {
            ExecErrorKind::OutOfFuel => write!(f, "燃料耗尽（死循环或超出预算）"),
            ExecErrorKind::InvalidTimeStep => write!(f, "时钟步长必须为有限非负秒数"),
            ExecErrorKind::UnknownFunction(n) => write!(f, "未声明函数 {n}"),
            ExecErrorKind::UnknownVariable(n) => write!(f, "未声明变量 {n}"),
            ExecErrorKind::BareArray(n) => write!(f, "数组 {n} 缺下标"),
            ExecErrorKind::BadIndex(i) => write!(f, "数组下标越界：{i}（合法 0..=8191）"),
            ExecErrorKind::DivByZero => write!(f, "整数除零"),
            ExecErrorKind::ExitOutsideLoop => write!(f, "exitwhen 逃出循环"),
            ExecErrorKind::BadValue(what) => write!(f, "运行时类型不合：{what}"),
        }
    }
}

/// 执行统计（观测面：CLI 打印、测试断言）
#[derive(Debug, Clone, Default)]
pub struct InterpStats {
    pub globals_init: usize,
    pub native_calls: u64,
    pub fuel_used: u64,
}

/// 数组槽：声明类型 + 稀疏元素（未写槽读出 = 类型零值）
pub(crate) struct ArraySlot {
    kind: Kind,
    elems: HashMap<i32, Value>,
}

/// JASS 解释器。`'a` 借住编译单元（AST 不复制，执行只读遍历）
/// 一家店的库存条目：`(shop 句柄, [(item 4CC, cur, max)])`——商店面读面
pub type ShopStock = (Handle, Vec<(i32, i32, i32)>);

/// Aamk 族技能阶梯注入条目（属性加点刀，宿主面线型）：
/// `(4CC, 逐级累计三围)`——三围序 `(agi, int, str)`（`HeroAttributeBonus`
/// 字段序），下标 = 级-1（空洞已在目录层内插抹平）
pub type AbilityLadderEntry = (i32, Vec<(i32, i32, i32)>);

pub struct Interp<'a> {
    funcs: HashMap<&'a str, &'a FuncDecl>,
    globals: HashMap<String, Value>,
    arrays: HashMap<String, ArraySlot>,
    /// 跨单元按装载顺序收集的全局声明（init_globals 消费）
    pending_globals: Vec<&'a GlobalDecl>,
    natives: NativeTable,
    /// 常规 handle 分配器（玩家柄除外，见 value::PLAYER_BASE）
    pub(crate) next_handle: u32,
    fuel: u64,
    stats: InterpStats,
    /// 引擎调度器：时钟/计时器轮/触发器表（见 sched 模块）
    pub(crate) sched: Scheduler,
    /// 单位身份表（见 units 模块——表随域走，不在 sched）
    pub(crate) units: units::UnitTable,
    /// location/rect 坐标表（见 geometry 模块）
    pub(crate) geom: geometry::Geometry,
    /// 事件码/单位事件注册表（见 events 模块）
    pub(crate) events: events::EventTable,
    /// region 容器与 enter/leave 注册表（见 regions 模块）
    pub(crate) regions: regions::RegionTable,
    /// UnitInRange 注册表（见 inrange 模块——入圈边沿事件）
    pub(crate) inrange: inrange::InRangeTable,
    /// 随机数种子流（见 rng 模块——脚本随机的唯一来源，确定性纪律）
    pub(crate) rng: rng::Rng,
    /// 两级键值容器（见 hashtable 模块——1.24+ API，补丁版语料）
    pub(crate) hashtables: hashtable::HashTables,
    /// multiboard/multiboarditem 记账表（见 multiboard 模块——UI 记分板）
    pub(crate) multiboard: multiboard::Multiboards,
    /// leaderboard 记账表（见 leaderboard 模块——UI 排行榜，真读回族）
    pub(crate) leaderboard: leaderboard::Leaderboards,
    /// quest 记账表（见 quest 模块——UI 任务日志，条目独立生命周期）
    pub(crate) quest: quest::Quests,
    /// sound 记账表 + music 全局态（见 sound 模块——UI 音效，零模拟耦合）
    pub(crate) sound: sound::Sounds,
    /// hero 属性记账表（见 hero 模块——Str/Agi/Int/XP/等级/技能点）
    pub(crate) hero: hero::HeroTable,
    /// gamecache 记账表（见 gamecache 模块——任务级两级字符串 KV，
    /// DotA 宿主同步链下半边；SyncStored* 单执行退化 no-op，ADR-0009）
    pub(crate) gamecache: gamecache::GameCaches,
    /// item 记账表（见 item 模块——物品实体 + 背包槽，3.4a）
    pub(crate) item: item::ItemTable,
    pub(crate) env: env::EnvState,
    pub(crate) camera: camera::CameraTable,
    /// 单位表现/商店库存/gamestate 记账（见 cosmetic 模块——长尾桩收官）
    pub(crate) cosmetic: cosmetic::CosmeticTable,
    pub(crate) fog: fog::FogTable,
    /// 聊天注册表（见 chat 模块——模式选择指令管道）
    pub(crate) chat: chat::ChatTable,
    /// 玩家 16 槽身位/结盟矩阵/Convert memo（见 players 模块）
    pub(crate) players: players::PlayerTable,
    startloc: startloc::StartLocTable,
    /// 状态码记账 + 阈值注册表（见 states 模块）
    pub(crate) states: states::StateTable,
    /// unittype 码记账（见 classify 模块——UNIT_TYPE 常量族 + IsUnitType）
    pub(crate) classify: classify::ClassifyTable,
    /// 模拟后端桥（见 sim 模块——backend 在场时 CreateUnit 同步落世界）
    pub(crate) sim: sim::SimBridge,
}

impl Default for Interp<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Interp<'a> {
    pub fn new() -> Self {
        Self::with_fuel(DEFAULT_FUEL)
    }

    pub fn with_fuel(fuel: u64) -> Self {
        Self {
            funcs: HashMap::new(),
            globals: HashMap::new(),
            arrays: HashMap::new(),
            pending_globals: Vec::new(),
            natives: NativeTable::new(),
            next_handle: 0,
            fuel,
            stats: InterpStats::default(),
            sched: Scheduler::new(),
            units: units::UnitTable::new(),
            geom: geometry::Geometry::new(),
            events: events::EventTable::new(),
            regions: regions::RegionTable::new(),
            inrange: inrange::InRangeTable::new(),
            rng: rng::Rng::new(),
            hashtables: hashtable::HashTables::new(),
            multiboard: multiboard::Multiboards::new(),
            leaderboard: leaderboard::Leaderboards::new(),
            quest: quest::Quests::default(),
            sound: sound::Sounds::default(),
            hero: hero::HeroTable::new(),
            gamecache: gamecache::GameCaches::new(),
            item: item::ItemTable::new(),
            env: env::EnvState::new(),
            camera: camera::CameraTable::new(),
            cosmetic: cosmetic::CosmeticTable::new(),
            fog: fog::FogTable::new(),
            chat: chat::ChatTable::new(),
            players: players::PlayerTable::new(),
            startloc: startloc::StartLocTable::new(),
            states: states::StateTable::new(),
            classify: classify::ClassifyTable::new(),
            sim: sim::SimBridge::new(),
        }
    }

    /// 装载编译单元：注册 native 签名与函数表，按序收集全局声明。
    /// 同名先到先得（引擎装载顺序同理；重复定义类型检查层已拦）
    pub fn load(&mut self, units: &'a [Program]) {
        for unit in units {
            for decl in &unit.decls {
                match decl {
                    Decl::Native(n) => {
                        let ret = n
                            .sig
                            .returns
                            .as_deref()
                            .map_or(Kind::Nothing, Kind::from_ty);
                        self.natives.register(&n.sig.name, ret);
                    }
                    Decl::Function(f) => {
                        self.funcs.entry(f.sig.name.as_str()).or_insert(f);
                    }
                    Decl::Globals(g) => self.pending_globals.extend(g.iter()),
                    Decl::Type(_) => {}
                }
            }
        }
    }

    /// 引擎装载行为：按声明顺序求值全部全局（无初始化式 = 类型零值）
    pub fn init_globals(&mut self) -> Result<(), ExecError> {
        for g in std::mem::take(&mut self.pending_globals) {
            let kind = Kind::from_ty(&g.ty);
            if g.array {
                // 数组不允许初始化式（类型检查已拦），这里防御性忽略
                self.arrays.insert(
                    g.name.clone(),
                    ArraySlot {
                        kind,
                        elems: HashMap::new(),
                    },
                );
            } else {
                let v = match &g.init {
                    Some(e) => self.eval(e, &mut exec::Frame::new())?,
                    None => kind.default(),
                };
                self.globals.insert(g.name.clone(), v);
            }
            self.stats.globals_init += 1;
        }
        Ok(())
    }

    /// 调用用户函数（引擎入口 config/main 都无参）
    pub fn call(&mut self, name: &str) -> Result<Value, ExecError> {
        match self.funcs.get(name) {
            Some(&f) => self.call_function(f, &[]),
            None => Err(ExecError {
                line: 0,
                kind: ExecErrorKind::UnknownFunction(name.to_string()),
            }),
        }
    }

    /// 按函数名调用（计时器 handler / 触发器动作与条件共用的入口）
    pub(crate) fn call_code(&mut self, code: &Rc<str>, line: u32) -> Result<Value, ExecError> {
        match self.funcs.get(code.as_ref()) {
            Some(&f) => self.call_function(f, &[]),
            None => Err(ExecError {
                line,
                kind: ExecErrorKind::UnknownFunction(code.to_string()),
            }),
        }
    }

    /// 注入模拟后端（桥接 crate 用）。CreateUnit 落表后、region enter 前
    /// 同步落世界、写出生数值并建立句柄↔世界 id 双向映射（见 sim 模块）
    pub fn set_sim_backend(&mut self, backend: Box<dyn sim::SimBackend>) {
        self.sim.backend = Some(backend);
    }

    /// 借出后端驱动世界（take/put 防 Interp 与 backend 互借）。None = 未注入。
    /// 注意：闭包内**不要**再进 VM——backend 已被借出，期间 CreateUnit
    /// 会直通 units 域独立行为（不落世界）。宿主泵序应是先 advance_clock
    /// 再本方法（见 w3bridge 的 ScriptedGame::step）
    pub fn with_sim_backend<R>(
        &mut self,
        f: impl FnOnce(&mut dyn sim::SimBackend) -> R,
    ) -> Option<R> {
        let mut backend = self.sim.backend.take()?;
        let r = f(backend.as_mut());
        self.sim.backend = Some(backend);
        Some(r)
    }

    /// 已桥接（世界侧有映射）的单位数——e2e 断言 VM↔世界落表一致用
    pub fn sim_bridged_units(&self) -> usize {
        self.sim.world_of.len()
    }

    /// 世界死亡同步（3.5 死亡同步链的世界→VM 腿，宿主泵入口）：把
    /// backend 经 advance_with_deaths 回报的死亡逐条翻到 VM——victim
    /// 翻死 + 死亡事件分发（世界击杀自此与脚本 KillUnit 走同一链，
    /// DotA 死亡系统看得见兵线阵亡）。回调错误原样上抛（同时间泵）
    pub fn sync_world_deaths(&mut self, deaths: Vec<sim::WorldDeath>) -> Result<(), ExecError> {
        sim::sync_world_deaths(self, deaths)
    }

    /// 覆盖英雄 XP 门槛表（3.5 换表接缝，兑现 2.4a 的单点设计）：
    /// need = 升到 2..=25 级所需累计 XP（war3mapMisc.txt 的 NeedHeroXP
    /// 口径，24 值）——写入 thresholds[2..=25]；不足 24 值余位保留默认，
    /// 超出忽略。DotA 6.83d 实证值 200,500,…,32400（misc 语料锁）
    pub fn set_hero_xp_thresholds(&mut self, need: &[i32]) {
        self.hero.set_thresholds(need);
    }

    /// 推进游戏时钟并执行到期回调（宿主每 tick 调一次；dt 就近量化到整数
    /// 微秒，建议固定步长）。非有限/负 dt 报错且不改状态；零 dt 仍泵已到期作业。
    /// 回调内错误原样上抛——比如 handler 里
    /// 整数除零，宿主收到的是带行号的 `ExecError`，而不是静默吞掉
    pub fn advance_clock(&mut self, dt: f32) -> Result<(), ExecError> {
        if !dt.is_finite() || dt < 0.0 {
            return Err(ExecError {
                line: 0,
                kind: ExecErrorKind::InvalidTimeStep,
            });
        }
        for job in self.sched.advance(dt) {
            match job.kind {
                FireKind::Handler { timer, code } => {
                    let Some(code) = code else { continue }; // null handler：只走钟不调代码
                    self.sched.push_firing(Firing {
                        timer: Some(timer),
                        ..Default::default()
                    });
                    let r = self.call_code(&code, 0);
                    self.sched.pop_firing();
                    r?;
                }
                FireKind::Trigger { trigger, timer } => {
                    self.sched.push_firing(Firing {
                        timer,
                        trigger: Some(trigger),
                        ..Default::default()
                    });
                    let r = triggers::fire(self, trigger);
                    self.sched.pop_firing();
                    r?;
                }
                // 引擎侧延迟伤害：落地时取圈快照逐单位走伤害链（无 Firing
                // 上下文——不是脚本回调；受击/阈值/死亡各自带上下文）
                FireKind::Damage {
                    source,
                    x,
                    y,
                    radius,
                    amount,
                } => damage::apply_point(self, source, x, y, radius, amount)?,
            }
        }
        Ok(())
    }

    /// 游戏时钟（秒）。1.26 无 GetGameTime native，时钟只归宿主读
    pub fn game_time(&self) -> f32 {
        self.sched.game_time()
    }

    /// 施法五相位事件分发（宿主施法管线入口——w3sim/桥检测到施法时调）。
    /// 单位级与玩家单位级双通道（码表见 events::SPELL_PHASE_CODES），
    /// 注册者动作内 GetSpell* 族 / GetTriggerUnit / GetTriggerEventId 全可见；
    /// 单位不在表（已移除）= 空转零事件
    pub fn fire_spell_event(
        &mut self,
        unit: Handle,
        phase: events::SpellPhase,
        ctx: events::SpellCtx,
    ) -> Result<(), ExecError> {
        events::fire_unit_spell(self, unit, phase, ctx)
    }

    /// 玩家聊天事件分发（宿主聊天管线入口——服务端/桥收到玩家指令时调）。
    /// 按注册序触发该玩家命中的注册（exact 全等 / 非 exact 前缀）；
    /// 动作内 GetEventPlayerChatString（实敲全串）/ GetEventPlayerChatStringMatched
    /// （注册串，官方注释语义）/ GetTriggerPlayer 可见
    /// 玩家单位选中事件（英雄进场链）：宿主模拟「玩家选中了单位」——
    /// DotA 选英雄入口（EVENT_PLAYER_UNIT_SELECTED = ConvertPlayerUnitEvent(24)，
    /// 6.83d 在选择圈单位上注册）。动作内 GetTriggerUnit/GetTriggerPlayer 可见
    pub fn fire_player_unit_selected(
        &mut self,
        player: Handle,
        unit: Handle,
    ) -> Result<(), ExecError> {
        events::fire_player_unit_selected(self, player, unit)
    }

    pub fn fire_player_chat(&mut self, player: Handle, message: &str) -> Result<(), ExecError> {
        chat::fire_player_chat(self, player, message)
    }

    /// 设置规范视点槽（ADR-0009）：此后 GetLocalPlayer 返回该槽玩家。
    /// 视点槽是**初始化参数**而非运行态（同 RNG 种子纪律）——不进逐
    /// tick 世界哈希，换视点 = 换初始化参数的另一次规范执行；
    /// 越界钳到末位有效槽（15）。DotA 泵建议槽 1（WO，令宿主同步门点火）
    pub fn set_local_player(&mut self, slot: usize) {
        self.players.set_local(slot);
    }

    /// 槽位真值注入（2.6 宿主面）：会话/装载层按真实开局布局注入——
    /// GetPlayerSlotState 自此答真值；未注入 = 独立 VM 默认 PLAYING 保持
    /// 兼容（corpus 探针锚定）。越界槽忽略
    pub fn set_player_slot_state(&mut self, slot: usize, state: players::SlotState) {
        self.players.set_slot_state(slot, state.code());
    }

    /// 控制器真值注入（2.6 宿主面）：同上——未注入默认 USER
    pub fn set_player_control(&mut self, slot: usize, control: players::PlayerControl) {
        self.players.set_controller(slot, control.code());
    }

    /// 槽位状态读回（2.6 宿主观测面）：胶水/会话层核对注入效果。
    /// 初始化参数族的只读面——不进 tick 哈希（ADR-0009 决策 2 同族）；
    /// 越界槽答默认 Playing（与未注入一致）
    pub fn player_slot_state(&self, slot: usize) -> players::SlotState {
        players::SlotState::from_code(self.players.slot_state_code(slot))
    }

    /// 控制器读回（2.6 宿主观测面）：SetPlayerController 写侧回灌的
    /// 观测点（server 所有权闸消费归后续刀，无消费方不预铺）；
    /// 越界槽答默认 User
    pub fn player_control(&self, slot: usize) -> players::PlayerControl {
        players::PlayerControl::from_code(self.players.controller_code(slot))
    }

    /// 注入 item 名册（3.4 ItemData 消费面）：4CC → 名字/等级/ITEM_TYPE
    /// 码/旗标，整批替换。与视点槽同纪律——初始化参数，不进逐 tick
    /// 世界哈希。未知 4CC 不入册：GetItemName/Level 按档回空/0，
    /// GetItemType 回 ITEM_TYPE_UNKNOWN(7)
    pub fn set_item_catalog(&mut self, entries: impl IntoIterator<Item = (i32, item::ItemInfo)>) {
        self.item.set_catalog(entries);
    }

    /// 名字两表注入（183 刀）：unitId → `Name=` 与 unitId → `Propernames=`
    /// 名册——桥从 `UnitCatalog` 侧表搬运（VM 不持有 objdata，构建图隔离
    /// 同 item_catalog）。初始化参数族，不进 tick 哈希；应在 config/main 前调。
    /// 空表 = 无目录（GetUnitName/GetObjectName/GetHeroProperName 答空串）
    pub fn set_unit_names(
        &mut self,
        names: impl IntoIterator<Item = (i32, String)>,
        proper_names: impl IntoIterator<Item = (i32, Vec<String>)>,
    ) {
        self.units.set_names(
            names.into_iter().collect(),
            proper_names.into_iter().collect(),
        );
    }

    /// Aamk 族技能阶梯注入（属性加点刀）：4CC → 逐级累计三围
    /// `(agi, int, str)`——桥从 `AbilityCatalog` 的 `hero_stats` 侧表
    /// 搬运（空洞已在目录层内插抹平）。学/忘/升降级的技能三围层重算
    /// 按此表；初始化参数族，不进 tick 哈希；应在 config/main 前调。
    /// 空表 = 无 Aamk 消费面（技能层恒零，GetHeroStr 分臂退化为装备两层）
    pub fn set_ability_stats(&mut self, entries: Vec<AbilityLadderEntry>) {
        self.hero.set_ability_stats(entries);
    }

    /// 地图边界注入（192 刀 QP1 进场地基）：playable 取 w3i 相机边界、
    /// entire = playable 外扩 pad（边界带，假设档）。初始化参数族——
    /// 不进 tick 哈希（ADR-0009）；config 前调（InitMapRects 要拿到真值）
    pub fn set_map_bounds(&mut self, minx: f32, miny: f32, maxx: f32, maxy: f32, pad: f32) {
        let a = self.alloc_handle();
        let b = self.alloc_handle();
        self.geom
            .set_map_bounds(move || a, move || b, (minx, miny, maxx, maxy), pad);
    }

    /// 相机边界注入（192 刀 QP1 进场地基）：Blizzard.j InitMapRects 的
    /// bj_mapInitialPlayableArea 源——GetCameraBound* 族自此返回真值。
    /// 初始化参数族——不进 tick 哈希（ADR-0009）；config 前调
    pub fn set_camera_bounds(&mut self, minx: f32, miny: f32, maxx: f32, maxy: f32) {
        self.camera.bounds = Some((minx, miny, maxx, maxy));
    }

    /// 物品补货表注入（3.4 商店库存消费）：itemId → 补货秒（桥从
    /// ItemData.stock_regen[istr] 组装）。初始化参数族——不进 tick 哈希
    /// （ADR-0009）；应与 item_catalog 同期（config/main 前）调
    pub fn set_stock_restock(&mut self, entries: impl IntoIterator<Item = (i32, u32)>) {
        self.cosmetic.stock_restock = entries.into_iter().collect();
    }

    /// 库存补货拍（宿主每泵一调，桥 ScriptedGame::step 已挂）：物品表
    /// cur<max 条目按补货表计时 +1；单位表不补（脚本自管实证）
    pub fn tick_stock(&mut self) {
        self.cosmetic.tick_stock();
    }

    /// 物品库存全量枚举（宿主观测面，3.14 商店面）：有上架的每个单位 →
    /// `[(item 4CC, cur, max)]`（句柄序确定）。单位表走
    /// [`Self::shops_stock_units`]（4CC 值域重叠，两表分开枚举）
    pub fn shops_stock(&self) -> Vec<ShopStock> {
        self.cosmetic
            .stock_items
            .iter()
            .map(|(shop, m)| (*shop, m.iter().map(|(id, e)| (*id, e.cur, e.max)).collect()))
            .collect()
    }

    /// 单位库存全量枚举（宿主观测面，180 刀静态货架）：AddUnitToStock
    /// 运行时上架 + Sellunits 出生素都在 `stock_units`——酒馆英雄货架
    /// 的客户端下行源。形同 [`Self::shops_stock`]
    pub fn shops_stock_units(&self) -> Vec<ShopStock> {
        self.cosmetic
            .stock_units
            .iter()
            .map(|(shop, m)| (*shop, m.iter().map(|(id, e)| (*id, e.cur, e.max)).collect()))
            .collect()
    }

    /// 计分板读面（客户端壳，162 刀）：handle 序首个 display=true 板
    /// （DotA Tab 榜）；无显示中的板 = None
    pub fn multiboard_view(&self) -> Option<multiboard::BoardView> {
        self.multiboard.displayed_view()
    }

    /// 库存读回（宿主观测面，slot_ledger 先例）：物品/单位两张表按序查。
    /// 无条目 = None（未上架）
    pub fn stock_level(&self, unit: Handle, id: i32) -> Option<i32> {
        let entry = self
            .cosmetic
            .stock_items
            .get(&unit)
            .and_then(|m| m.get(&id))
            .or_else(|| {
                self.cosmetic
                    .stock_units
                    .get(&unit)
                    .and_then(|m| m.get(&id))
            })?;
        Some(entry.cur)
    }

    pub(crate) fn burn(&mut self, line: u32) -> Result<(), ExecError> {
        if self.fuel == 0 {
            return Err(ExecError {
                line,
                kind: ExecErrorKind::OutOfFuel,
            });
        }
        self.fuel -= 1;
        self.stats.fuel_used += 1;
        Ok(())
    }

    /// 常规句柄分配（creator 型 native 共用；从 1 起，0 是引擎 null）
    pub(crate) fn alloc_handle(&mut self) -> crate::value::Handle {
        self.next_handle += 1;
        crate::value::Handle(self.next_handle)
    }

    pub(crate) fn call_function(
        &mut self,
        f: &'a FuncDecl,
        args: &[Value],
    ) -> Result<Value, ExecError> {
        self.burn(f.line)?;
        let mut frame = exec::Frame::new();
        for (p, v) in f.sig.params.iter().zip(args) {
            frame
                .scalars
                .push((p.name.clone().unwrap_or_default(), v.clone()));
        }
        // 局部按声明顺序入帧：初始化式可见先前的局部（类型检查已保证合法）
        for l in &f.locals {
            let kind = Kind::from_ty(&l.ty);
            if l.array {
                frame.arrays.push((
                    l.name.clone(),
                    ArraySlot {
                        kind,
                        elems: HashMap::new(),
                    },
                ));
            } else {
                let v = match &l.init {
                    Some(e) => self.eval(e, &mut frame)?,
                    None => kind.default(),
                };
                frame.scalars.push((l.name.clone(), v));
            }
        }
        let ret_kind = f
            .sig
            .returns
            .as_deref()
            .map_or(Kind::Nothing, Kind::from_ty);
        match self.exec_stmts(&f.body, &mut frame)? {
            exec::Flow::Return(Some(v)) => Ok(exec::zero_on_mismatch(ret_kind, v)),
            exec::Flow::Return(None) | exec::Flow::Normal => Ok(ret_kind.default()),
            exec::Flow::Exit => Err(ExecError {
                line: f.line,
                kind: ExecErrorKind::ExitOutsideLoop,
            }),
        }
    }

    /// 调用分发：用户函数 → 计时器域 → 触发器域 → 事件域 → chat 域 →
    /// 状态域 → 分类域 → 组域 → 力域 → 玩家域 → hashtable 域 → multiboard
    /// 域 → leaderboard 域 → quest 域 → sound 域 → hero 属性域 → 模拟桥域（backend 在场时）→
    /// 伤害域 → ability 记账域 → 单位域 → 几何域 → region 域 → RNG 域 →
    /// 签名注册表（纯/桩）
    pub(crate) fn dispatch_call(
        &mut self,
        name: &str,
        args: &[Value],
        line: u32,
    ) -> Result<Value, ExecError> {
        if let Some(&f) = self.funcs.get(name) {
            return self.call_function(f, args);
        }
        self.burn(line)?;
        self.stats.native_calls += 1;
        if let Some(r) = timers::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = triggers::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = events::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = orderev::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = chat::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = states::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = classify::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = groups::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = forces::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = startloc::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = players::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = hashtable::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = multiboard::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = leaderboard::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = quest::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = sound::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = hero::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = gamecache::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = item::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = sim::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = env::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = camera::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = cosmetic::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = fog::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = damage::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = abilities::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = units::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = geometry::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = regions::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = inrange::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        if let Some(r) = rng::native(self, name, args, line) {
            self.natives.touch(name);
            return r;
        }
        match self.natives.call(name, args, &mut self.next_handle) {
            Some(v) => Ok(v),
            None => Err(ExecError {
                line,
                kind: ExecErrorKind::UnknownFunction(name.to_string()),
            }),
        }
    }
}
