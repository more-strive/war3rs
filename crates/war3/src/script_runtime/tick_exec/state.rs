//! 执行域对象维护、事件上下文及科技树计数。

use std::collections::BTreeMap;

use crate::math::softfloat::{int_to_f32, soft_add, soft_mul};
use crate::world_runtime::unit_attrs::unit_flags_5c;
use crate::world_runtime::world_sim_sub::prmaps_patrol::PatrolError;

use super::{
    AgentPtrPair, CtxSlot3, DialogButtonRecord, FireTarget, GroupRecord, LocationRecord,
    TechTreeRecord, TickExecCore, TimedTextRecord, TriggerJournalEntry, TriggerJournalOp,
    UnitPositionSource, UnitRecord, DIALOG_BUTTON_HANDLE_BASE,
};

impl TickExecCore {
    /// 世界单位集计数（removed=false 行——RemoveUnit 承载旗后口径；引擎
    /// 对应面=句柄表活性，写方⑨沿留=记录形注记）。
    pub fn world_unit_count(&self) -> usize {
        self.units.values().filter(|u| !u.removed).count()
    }

    /// 落世界放置账本读面（第三源实体仓——ScriptUnit 路径；U-B6）。
    /// 每调用每实例（活性剔除不发生：removed 旗只动记录面——移除写方⑨
    /// 沿留，账本=落世界时点事实）。
    pub fn world_store(&self) -> &crate::entity_store::EntityStore {
        &self.world_store
    }

    /// 单位句柄→落世界实体锚（U-B6 落世界边读面；未登记/域外 None）。
    pub fn world_entity_of(&self, handle: i32) -> Option<crate::world_entities::EntityId> {
        self.unit_entity.get(&handle).copied()
    }

    /// 位置读穿源装配（增补六 C20；入口对账站调用，幂等覆盖同一个共享源）。
    pub fn set_unit_position_source(&mut self, src: Option<std::rc::Rc<dyn UnitPositionSource>>) {
        self.unit_position_source = src;
    }

    /// 单位现行世界位——**位置消费方的唯一取位函数**（增补六 C20）：在提供者
    /// 管理下的单位（接过行走订单）由提供者现位作答（`FUN_6f03d790` 的读穿：
    /// `pos(now)·32+下界`）；其余（未在管：未挂接／未接行走订单／已摘除）回退
    /// 单位记录的放置事实。句柄无记录＝`None`。
    pub fn unit_position(&self, handle: i32) -> Option<[f32; 2]> {
        let rec = self.units.get(&handle)?;
        if let (Some(src), Some(entity)) =
            (&self.unit_position_source, self.unit_entity.get(&handle))
        {
            if let Some(p) = src.unit_position(*entity) {
                return Some(p);
            }
        }
        Some([rec.x, rec.y])
    }

    /// 放置链第⑤步「终值写回描述块」（增补六事实 AL／契约 C22：放置体
    /// `FUN_6f635de0` 末 `*a2=pt.x; *a3=pt.y`——0x6f635ebc／0x6f635ec2）：
    /// 钳制后的放置位才是单位位置的来源。句柄无记录＝零效果。
    pub fn write_back_unit_position(&mut self, handle: i32, pos: [f32; 2]) {
        if let Some(rec) = self.units.get_mut(&handle) {
            rec.x = pos[0];
            rec.y = pos[1];
        }
    }

    /// E-0314 Q4: CUnit's widget life reads the same current value as unit state 0.
    pub(crate) fn unit_widget_life(&self, handle: i32) -> Option<f32> {
        let unit = self.units.get(&handle)?;
        Some(if unit.removed {
            0.0
        } else {
            unit.states.get(&0).copied().unwrap_or(0.0)
        })
    }

    /// E-0240/E-0314: the two current-life setters share CUnit's vt+0x124.
    pub(crate) fn set_unit_widget_life(&mut self, handle: i32, value: f32) -> bool {
        use crate::world_runtime::receive_damage::{life_set, LifeStat};

        let Some(unit) = self.units.get_mut(&handle) else {
            return false;
        };
        if !unit.removed {
            let old = unit.states.get(&0).copied().unwrap_or(0.0);
            let max = unit.states.get(&1).copied().unwrap_or(f32::INFINITY);
            let mut life = LifeStat::new(old, 0.0, max);
            unit.states.insert(0, life_set(&mut life, value).written);
        }
        true
    }

    /// Location 产生侧单一源（E-0253 §5：AGILE 借出→{+0x24,+0x28} 写→
    /// `FUN_6f2651d0(obj,1)` 注册——Location/GetUnitLoc/GetStartLocationLoc
    /// 三产生站同构）。
    pub(crate) fn create_location(&mut self, x: f32, y: f32) -> i32 {
        let h = self.next_location_handle;
        self.next_location_handle = self.next_location_handle.wrapping_add(1);
        self.locations.insert(
            h,
            LocationRecord {
                x,
                y,
                destroy_requested: false,
            },
        );
        h
    }

    /// location 句柄解析（FUN_6f1d0010 产品近似=句柄域判别——W-④ 同法；
    /// 域外=None ⇒ 读侧 0.0f/写侧静默）。
    pub(super) fn location_of(&self, handle: i32) -> Option<LocationRecord> {
        self.locations.get(&handle).copied()
    }

    /// CreateUnit 世界成型体单一源（E-0211Y 三段+E-0253 §3 工厂调用面：
    /// 玩家解析失败返 null 短路→工厂 FUN_6f630f20→`FUN_6f2651d0(unit,0)`
    /// 注册。CreateUnit/CreateUnitAtLoc 两产生站共用）。**落世界边（W2
    /// 线D=U-B6）**：句柄记录面同步登记第三源实体（ScriptUnit 源——放置
    /// 事实五域原值；账本=[`Self::world_store`]）。
    pub(super) fn create_unit_world(
        &mut self,
        owner_slot: Option<i32>,
        unit_id: i32,
        x: f32,
        y: f32,
        face: f32,
    ) -> i32 {
        let Some(owner) = owner_slot else {
            return 0;
        };
        let h = self.next_unit_handle;
        self.next_unit_handle += 1;
        let hero = if crate::world_runtime::hero::is_hero_unit_id(unit_id as u32) {
            let setup = self
                .hero_setup_table
                .as_ref()
                .and_then(|t| t.get(unit_id as u32));
            Some(match setup {
                Some(profile) => crate::world_runtime::hero::HeroState::from_setup(profile),
                None => crate::world_runtime::hero::HeroState::default(),
            })
        } else {
            None
        };
        let mut unit = UnitRecord {
            owner,
            unit_id,
            x,
            y,
            face,
            hero,
            ..UnitRecord::default()
        };
        // E-0264: 0x6f66c9ae reads the type flag, then 0x6f66c9ba ORs bit 16.
        if self
            .structure_shadow_types
            .is_building(&unit_id.to_be_bytes())
        {
            unit.flags_5c |= unit_flags_5c::STRUCTURE;
        }
        // E-0336: initialization of CAbilityRoot sets bit 27 at 0x6f4192eb.
        let initial_aroo = self
            .unit_init_table
            .as_ref()
            .is_some_and(|table| table.is_rooted(unit_id as u32));
        if initial_aroo {
            unit.flags_5c |= unit_flags_5c::ROOTED;
        }
        // E-0229/E-0250: 0x6f64d530 scales HP by the owner's handicap and
        // 0x6f6350d0/de install max life before writing the same value as current life.
        // Hero attribute installation (E-0308) has a separate pending initialization path.
        let spawn_life = self.unit_spawn_hp.get(&unit_id.to_be_bytes()).and_then(|&hp| {
            unit.hero.is_none().then(|| {
                let handicap = self.player_trig_geom.players.get_handicap(owner);
                soft_add(soft_mul(int_to_f32(hp), handicap), 0.5).floor()
            })
        });
        if let Some(life) = spawn_life {
            unit.states.insert(1, life);
        }
        self.units.insert(h, unit);
        if let Some(life) = spawn_life {
            self.set_unit_widget_life(h, life);
        }
        // 可选旗创建期供给（2026-12-18 R525 落码＝e0328 缺口 C；2026-12-18
        // E-0278 R529 定谳④勘正后重述）：引擎创建漏斗
        // `FUN_6f65a140→FUN_6f88e130` 尾段 `push 1; call FUN_6f6608c0(unit,1)`
        // （站 0x6f88e1e0/e2）走订单记录链——CUnit 构造句柄对 −1/−1
        // （0x6f643998/0x6f6439a2）→掩码 −1→链关 je 出口＝解析体零调用零
        // 写站 no-op＝**引擎创建链不置可选旗**（R525「净效果置位＝引擎等价」
        // 主张退役）。真供给机制（类型表装载期／运行期 slot40 触发语境）＝
        // R529 沿留⑤未取证——本置位＝产品显式缺省承载（非引擎等价声明；
        // 单位可点选＝引擎可观察事实，供给源换装归沿留⑤取证窗）。
        // 门 flags_5c&4/0x100＝R525 形沿守（这两位创建期为 0）。
        if let Some(rec) = self.units.get_mut(&h) {
            if rec.flags_5c & 0x4 == 0 && rec.flags_5c & 0x100 == 0 {
                rec.flags_20 |= 2;
            }
        }
        let entity = self.world_store.instantiate_script_unit(
            unit_id,
            crate::world_entities::ScriptUnitFacts {
                handle: h,
                owner,
                x,
                y,
                face,
            },
        );
        self.unit_entity.insert(h, entity);
        #[cfg(feature = "render")]
        self.initialize_structure_shadow(h, initial_aroo);
        h
    }

    #[cfg(feature = "render")]
    fn initialize_structure_shadow(&mut self, handle: i32, initial_aroo: bool) {
        let unit = &self.units[&handle];
        let (building, name) = self.structure_shadow_types.fields(&unit.unit_id.to_be_bytes());
        let Some(name) = name.and_then(|bytes| std::str::from_utf8(bytes).ok()) else {
            return;
        };
        if !building {
            return;
        }
        let position = self.unit_position(handle).expect("newly registered unit");
        if let Some(shadows) = &mut self.structure_shadows {
            shadows.initialize_unit(handle, name, unit.flags_5c, initial_aroo, position);
        }
    }

    pub(crate) fn show_unit_world(&mut self, handle: i32, show: bool) {
        use crate::world_runtime::unit_attrs::appearance;

        #[cfg(feature = "render")]
        let was_hidden = self.unit_is_hidden_for_shadow(handle);
        appearance::show_unit(&mut self.unit_attrs, handle, show);
        #[cfg(feature = "render")]
        if was_hidden != self.unit_is_hidden_for_shadow(handle) {
            self.set_structure_shadow_visible(handle, show);
        }
    }

    #[cfg(feature = "render")]
    fn unit_is_hidden_for_shadow(&self, handle: i32) -> bool {
        use crate::world_runtime::unit_attrs::unit_field_bits::FLAGS_20_HIDDEN;

        self.unit_attrs
            .record(handle)
            .is_some_and(|record| record.flags_20 & FLAGS_20_HIDDEN != 0)
    }

    #[cfg(feature = "render")]
    fn set_structure_shadow_visible(&mut self, handle: i32, show: bool) {
        use crate::world_runtime::unit_attrs::unit_flags_5c::DECAY_GUARD_100;

        // E-0264/E-0259: both visibility slots skip 6f67c700 when bit 8 is set.
        let Some(unit) = self.units.get(&handle) else {
            return;
        };
        if unit.flags_5c & DECAY_GUARD_100 != 0 {
            return;
        }
        let Some(position) = self.unit_position(handle) else {
            return;
        };
        let initial_aroo = self
            .unit_init_table
            .as_ref()
            .is_some_and(|table| table.is_rooted(unit.unit_id as u32));
        if let Some(shadows) = &mut self.structure_shadows {
            shadows.set_unit_visible(handle, show, unit.flags_5c, initial_aroo, position);
        }
    }

    /// 折叠域读（+0x4cc MinY/+0x4d0 MinX/+0x4d4 MaxY/+0x4d8 MaxX——布局钉定
    /// E-0211x）：显式输入 `camera_bound_folds` 优先；`SetCameraBounds` 运行期
    /// 折叠在档（E-0213 `FUN_6f345420`＋E-0211v `FUN_6f347ae0`/`FUN_6f347b80`
    /// 变换链定谳，R419 消费）→ 边界在档时返折叠四值；两者缺席=0.0（管理器
    /// ctor 初值未证 W-⑤ 维持）。
    pub(super) fn camera_fold(&self, idx: usize) -> f32 {
        if let Some(f) = self.camera_bound_folds.map(|f| f[idx]) {
            return f;
        }
        match (idx, self.camera_fog.camera.boundary) {
            (0, Some(b)) => b.y_min,
            (1, Some(b)) => b.x_min,
            (2, Some(b)) => b.y_max,
            (3, Some(b)) => b.x_max,
            _ => 0.0,
        }
    }

    /// rect 四读（E-0245 事实面C：+0x24 minY/+0x28 minX/+0x2c maxY/+0x30
    /// maxX——句柄解析失败四读恒返 0.0f）。
    pub(super) fn rect_field(&self, handle: i32, which: usize) -> f32 {
        self.rects
            .get(&handle)
            .map(|r| match which {
                0 => r.min_y,
                1 => r.min_x,
                2 => r.max_y,
                _ => r.max_x,
            })
            .unwrap_or(0.0)
    }

    /// 触发器事件 journal（只读视图——seq 单调；tick_runtime 世界 journal
    /// 的执行域细粒度配对）。
    pub fn trigger_journal(&self) -> &[TriggerJournalEntry] {
        &self.journal
    }

    /// GameStateEvent 专属登记只读视图（E-0269 增补 JGAP-EV Q1 副作用验收
    /// 观察面：①型门拒前后零新增）。
    pub fn game_state_subscriptions(
        &self,
    ) -> &[crate::script_runtime::variable_events::GameStateEventSubscription] {
        self.game_state_events.subscriptions()
    }

    /// 清空 journal（长跑压面用；状态域不动）。
    pub fn clear_trigger_journal(&mut self) {
        self.journal.clear();
    }

    /// 落档一 edge（本模块内私有——domain 与桥共用）。
    pub(super) fn journal_push(&mut self, op: TriggerJournalOp) {
        let seq = self.journal.len() as u32 + 1;
        self.journal.push(TriggerJournalEntry { seq, op });
    }

    pub(super) fn alloc_timer_handle(&mut self) -> i32 {
        let h = self.next_timer_handle;
        self.next_timer_handle += 1;
        h
    }

    pub(super) fn next_node_seq(&mut self) -> u32 {
        let s = self.next_seq;
        self.next_seq += 1;
        s
    }

    /// 族1 当前时刻（TimerStart/注册的 due 基——引擎=注册时读族时刻）。
    pub(super) fn family_now(&self) -> f32 {
        self.timer_domain.families[0].now_040
    }

    /// ctx 槽 5 读回面（fire 期间=Some(源句柄)）。
    pub fn ctx_slot5(&self) -> Option<i32> {
        self.ctx_slot5
    }

    /// JASS 流状态注入（宿主/测试固定口径）。引擎写方只有 init 与 step：进程
    /// 启动 `init(0x69707365)`（＝缺省态）、`SetRandomSeed`、开局补料（后置）。
    pub fn set_rng_state(&mut self, value: i32, index_word: u32) {
        self.rng = crate::script_runtime::jass_rng::JassRng::new(value, index_word);
    }

    /// ctx 槽 10 读面（枚举窗观察）。
    pub fn ctx_slot10(&self) -> Option<i32> {
        self.ctx_slot10
    }

    /// ctx 槽 11 读面（ForForce 枚举窗观察）。
    pub fn ctx_slot11(&self) -> Option<i32> {
        self.ctx_slot11
    }

    /// RNG 当前值读面（步进对账——测试/宿主观察）。
    pub fn rng_debug_value(&self) -> i32 {
        self.rng.value()
    }

    /// RNG 当前索引字读面（`SetRandomSeed` K-5 打包对账）。
    pub fn rng_debug_index_word(&self) -> u32 {
        self.rng.index_word()
    }

    /// 单位类型旗标域直注（IsUnitType case3/4 测试/宿主面——写方=objdb
    /// 集成沿留 U-D1）。
    pub fn set_unit_type_flags(&mut self, unit: i32, flags: u32) {
        if let Some(rec) = self.units.get_mut(&unit) {
            rec.type_flags_1fc = flags;
        }
    }

    /// +0x5c 旗标域直注（IsUnitType case0 排除位/case2 STRUCTURE 位）。
    pub fn set_unit_flags_5c(&mut self, unit: i32, flags: u32) {
        if let Some(rec) = self.units.get_mut(&unit) {
            rec.flags_5c = flags;
        }
    }

    /// +0x248 分类位掩码直注（IsUnitType 分类组测试面）。
    pub fn set_unit_class_bits(&mut self, unit: i32, bits: u32) {
        if let Some(rec) = self.units.get_mut(&unit) {
            rec.class_bits_248 = bits;
        }
    }

    /// 单位可选旗直注（E-0278 12-17 第四刀写方＝CUnit::SetSelectable
    /// `FUN_6f67a8c0` 的产品面：参数非 0 `or [esi+0x20],2` @0x6f67a8cc／
    /// 0 `and [esi+0x20],0xfffffffd` @0x6f67a8d5；`vt+0x190`/`0x6f35a200`
    /// 副作用＝沿留注记）。宿主/测试显式供给形（先例
    /// [`Self::set_unit_class_bits`]）；运行期供给＝创建漏斗
    /// [`Self::create_unit_world`]（FUN_6f88e130 尾段同净效果）。
    pub fn set_unit_selectable(&mut self, unit: i32, on: bool) {
        if let Some(rec) = self.units.get_mut(&unit) {
            if on {
                rec.flags_20 |= 2;
            } else {
                rec.flags_20 &= !2;
            }
        }
    }

    /// fire 窗口 ctx 对（键+源）注入（GetTrainedUnit/GetSoldUnit 消费面
    /// ——宿主/测试显式供给；引擎=fire 核窗口置位）。
    /// ctx 槽 3 注入（GetTriggerPlayer/GetWinningPlayer 读面——三态模型
    /// [`CtxSlot3::Pushed`]：激发核/PEVT 通知窗压栈的显式供给形；E-0211
    /// 增补Z-2 C12，2026-12-06。空槽＝缺省 [`CtxSlot3::Empty`] 无需注入）。
    pub fn set_ctx_slot3(&mut self, player: i32) {
        self.ctx_slot3 = CtxSlot3::Pushed(player);
    }

    /// ctx 槽 11 注入（GetEnumPlayer 宿主面——ForForce 跳板体未档）。
    pub fn set_ctx_slot11(&mut self, player: i32) {
        self.ctx_slot11 = Some(player);
    }

    pub fn set_event_ctx(&mut self, key: u32, source: i32) {
        self.ctx_event_key = Some(key);
        self.ctx_event_source = Some(source);
    }

    /// 死亡 fire 窗口击杀源槽注入（`GetKillingUnit` 匹配臂读侧——E-0318
    /// R444/R447 契约：发射侧 killer 句柄直读；宿主/测试显式供给形，
    /// 发射窗=emit_unit_death 置、收口清）。
    pub fn set_event_ctx_killer(&mut self, killer: Option<i32>) {
        self.ctx_event_killer = killer;
    }

    /// ctx 事件数据 `[+0x20]` 载荷注入（E-0278 面③：锦标赛双读键门后的
    /// 返值域——`mov eax,[eax+0x20]`；与 set_event_ctx 同窗）。
    pub fn set_event_ctx_field20(&mut self, value: i32) {
        self.ctx_event_field20 = Some(value);
    }

    /// 作弊门 flags 字节注入（E-0278 面④：bit0x80=NoVictory/bit0x40=
    /// NoDefeat；写方未证=显式输入，缺省 0=双作弊门关）。
    pub fn set_cheat_flags(&mut self, flags: u8) {
        self.cheat_flags = flags;
    }

    /// 科技树登记注入（E-0278 增补二 R10：GetOrAdd 分类门=配置键读
    /// FUN_6f327020()[+0xb4]→bit4 结构族/能力表 FUN_6f66ec30→bit8——
    /// 分类器键值面未转录=宿主显式供给；生灭接线=FUN_6f211a10/21d400/
    /// 20b240 形的 add/remove 入口）。
    pub fn techtree_register(&mut self, slot: i32, fourcc: i32, flags: u32) {
        let reg = self
            .tech_trees
            .entry(slot)
            .or_default()
            .regs
            .entry(fourcc)
            .or_default();
        reg.flags = flags;
    }

    /// 科技树增登记（FUN_6f211a10 形）。
    pub fn techtree_add(&mut self, slot: i32, fourcc: i32, complete: bool) {
        if let Some(tree) = self.tech_trees.get_mut(&slot) {
            tree.add_unit(fourcc, complete);
        }
    }

    /// 科技树删登记（FUN_6f21d400 形）。
    pub fn techtree_remove(&mut self, slot: i32, fourcc: i32) {
        if let Some(tree) = self.tech_trees.get_mut(&slot) {
            tree.remove_unit(fourcc);
        }
    }

    /// 科技树读面（计数器四域——B8/e2e 观测）。
    pub fn tech_tree(&self, slot: i32) -> Option<&TechTreeRecord> {
        self.tech_trees.get(&slot)
    }

    /// 类型名登记（E-0278m：FUN_6f1c2870 objdb 名查面的显式供给——
    /// objdb 快照 U-D1 未集成的宿主注入域）。
    pub fn typed_unit_name_register(&mut self, name: &str, fourcc: i32) {
        self.typed_unit_names.insert(name.to_string(), fourcc);
    }

    /// 锦标赛分走查逐单位「双 stat」贡献显式注入（E-0278 未决②定谳：visitor
    /// FUN_6f24d610 累加 `FUN_6f66a020()`＋`FUN_6f671380()`——两体未入档＝
    /// 依赖接口显式输入沿留，语义不猜；`GetTournamentScore` 走查消费，缺行=0
    /// 贡献）。
    pub fn tournament_unit_stat_register(&mut self, unit: i32, stat_a: i32, stat_b: i32) {
        self.tournament_unit_stats.insert(unit, (stat_a, stat_b));
    }

    // ===== E-0328 M2-W 桥辅助面 =====

    /// 非 AI 剩余六族域只读视图。
    pub fn misc_ui_flow(&self) -> &crate::world_runtime::misc_ui_flow::MiscUiFlowState {
        &self.misc_ui_flow
    }

    /// 非 AI 剩余六族域可变视图。
    pub fn misc_ui_flow_mut(&mut self) -> &mut crate::world_runtime::misc_ui_flow::MiscUiFlowState {
        &mut self.misc_ui_flow
    }

    /// 非联网门（`0x6f30e910()==0`，`CNetSession+0x2288 ∈ {'LOOP','NONE'}`）。
    ///
    /// 会话域无网络会话模型——按「单机」承载（与 `map_host.local_slot` 缺省面一致）；
    /// 联机同步域归 U-M1，宿主可用 [`Self::set_multiplayer`] 显式覆盖。
    pub(crate) fn session_not_networked(&self) -> bool {
        !self.multiplayer
    }

    /// 联机门显式注入（`IsUnitSelected` 本地表回落/`DisplayLoadDialog`/`ReloadGame`/
    /// `SaveGame` 共用）。
    pub fn set_multiplayer(&mut self, on: bool) {
        self.multiplayer = on;
    }

    /// 非录像回放门（`0x6f30e9a0()==0`；`DisplayLoadDialog`/`SaveGame` 与非联网门并用）。
    pub(crate) fn session_not_replay(&self) -> bool {
        !self.replay
    }

    /// 录像回放门显式注入。
    pub fn set_replay(&mut self, on: bool) {
        self.replay = on;
    }

    /// fire 窗口 ctx 对（键+源）读面（E-0328 事件取值/存读档事件窗门共用）。
    pub(crate) fn event_ctx_pair(&self) -> (Option<u32>, Option<i32>) {
        (self.ctx_event_key, self.ctx_event_source)
    }

    /// 事件数据字段 `[evt+0x20]` 读面（`GetClickedDialog` 同窗——与 E-0278 面③
    /// 锦标赛双读同一字段，`ctx_event_source` 是 `CScriptEvent+0x10` 源句柄，异域）。
    pub(crate) fn event_ctx_field20(&self) -> Option<i32> {
        self.ctx_event_field20
    }

    /// 事件数据字段 `[evt+0x2c]` 读面（`GetClickedButton`/`GetResearched`）。
    ///
    /// 双源归一口径：`[+0x2c]` 既是单字载荷（dialog/科技 id），又是 CAgentPtr
    /// 对的低字（E-0328 增补二 Q1：`GetAttacker`/`GetRescuer` 的单位级交互方）。
    /// **对被置时以对低字为准**——`set_event_ctx_agent_2c` 同时写 `[+0x2c]`，
    /// 故两读面恒同值。
    pub(crate) fn event_ctx_field2c(&self) -> Option<i32> {
        self.ctx_event_agent_2c
            .map(|p| p.lo)
            .or(self.ctx_event_field2c)
    }

    /// 事件数据 `[evt+0x2c/+0x30]` CAgentPtr 对读面（E-0328 增补二 Q1：单位级
    /// 交互方——键 `0x8023e`/`0x8023f` 臂）。
    pub(crate) fn event_ctx_agent_2c(&self) -> Option<AgentPtrPair> {
        self.ctx_event_agent_2c
    }

    /// 事件数据 `[evt+0x38/+0x3c]` CAgentPtr 对读面（E-0328 增补二 Q1：玩家级
    /// 交互方——键 `0x80212`/`0x80213` 臂）。
    pub(crate) fn event_ctx_agent_38(&self) -> Option<AgentPtrPair> {
        self.ctx_event_agent_38
    }

    /// 事件数据字段 `[evt+0x44]` 读面（`GetResearched`）。
    pub(crate) fn event_ctx_field44(&self) -> Option<i32> {
        self.ctx_event_field44
    }

    /// ctx 事件数据 `[+0x2c]` 载荷注入（与 `set_event_ctx` 同窗）。
    ///
    /// 单字注入**不造伴字**：清掉可能残留的对，避免新低字配旧伴字而让
    /// `(lo & hi) == -1` 判空失真。
    pub fn set_event_ctx_field2c(&mut self, value: i32) {
        self.ctx_event_field2c = Some(value);
        self.ctx_event_agent_2c = None;
    }

    /// ctx 事件数据 `[+0x2c/+0x30]` CAgentPtr 对注入（E-0328 增补二 Q1；
    /// 低字同步进 `[+0x2c]` 单字读面，读面恒同值）。
    pub fn set_event_ctx_agent_2c(&mut self, lo: i32, hi: i32) {
        let pair = AgentPtrPair::new(lo, hi);
        self.ctx_event_agent_2c = Some(pair);
        self.ctx_event_field2c = Some(pair.lo);
    }

    /// ctx 事件数据 `[+0x38/+0x3c]` CAgentPtr 对注入（E-0328 增补二 Q1）。
    pub fn set_event_ctx_agent_38(&mut self, lo: i32, hi: i32) {
        self.ctx_event_agent_38 = Some(AgentPtrPair::new(lo, hi));
    }

    /// 事件数据两对 CAgentPtr 的整窗清空（fire 收口；`[+0x2c]` 单字面一并清）。
    pub(crate) fn clear_event_ctx_agent_pairs(&mut self) {
        self.ctx_event_agent_2c = None;
        self.ctx_event_agent_38 = None;
    }

    /// 事件窗口收口（清键＋源槽＋击杀源槽＋两对 CAgentPtr；fire 核回收位
    /// `FUN_6f2662e0` 对应面）。宿主/测试模拟窗口关闭用。
    pub fn clear_event_ctx(&mut self) {
        self.ctx_event_key = None;
        self.ctx_event_source = None;
        self.ctx_event_killer = None;
        self.ctx_event_field20 = None;
        self.ctx_event_field2c = None;
        self.ctx_event_field44 = None;
        self.ctx_event_agent_2c = None;
        self.ctx_event_agent_38 = None;
    }

    /// 仅清 `[+0x38/+0x3c]` 对（单位级键窗口——玩家级载荷不填，取读必 0）。
    pub(crate) fn clear_event_ctx_agent_38(&mut self) {
        self.ctx_event_agent_38 = None;
    }

    /// ctx 事件数据 `[+0x44]` 载荷注入（与 `set_event_ctx` 同窗）。
    pub fn set_event_ctx_field44(&mut self, value: i32) {
        self.ctx_event_field44 = Some(value);
    }

    /// `DialogClear`：清 `tick_exec.dialogs` 的按钮链表（E-0278 核 0x6f20bed0）。
    pub(crate) fn dialog_clear_buttons(&mut self, dialog: i32) {
        if let Some(rec) = self.dialogs.get_mut(&dialog) {
            rec.buttons.clear();
        }
    }

    /// `IsTimerDialogDisplayed` 读面（`tick_exec.timer_dialogs` 侧）。
    pub(crate) fn timer_dialog_displayed(&self, handle: i32) -> Option<bool> {
        self.timer_dialogs.get(&handle).and_then(|r| r.displayed)
    }

    /// Waygate 槽位（`'Awrp'` 能力 `[abil+0x6c]` 句柄，合法域 `1..=255`）。
    ///
    /// 能力记录域=`UnitRecord.abilities`（键=fourCC）；值=permanent 计数，
    /// 不含 `[abil+0x6c]` 槽句柄。槽句柄由宿主经 [`Self::set_waygate_slot`] 显式注入
    /// （能力实例槽域归 E-0310 域；本域只按合法域门读取）。
    pub(crate) fn waygate_slot(&self, unit: i32) -> Option<i32> {
        let rec = self.units.get(&unit)?;
        if rec.removed {
            return None;
        }
        // `'Awrp'` 能力在册？在册才允许查槽（0x6f46f440 FindAbility）——
        // 「无能力实例」面返 None。
        let awrp = crate::world_runtime::misc_ui_flow::FOURCC_AWRP as i32;
        if !rec.abilities.contains_key(&awrp) {
            return None;
        }
        let slot = self.waygate_slots.get(&unit).copied()?;
        crate::world_runtime::misc_ui_flow::WaygateTable::slot_ok(slot).then_some(slot)
    }

    /// Waygate 能力槽句柄显式注入（能力实例 `[abil+0x6c]` 域——宿主/桥注入面）。
    pub fn set_waygate_slot(&mut self, unit: i32, slot: i32) {
        self.waygate_slots.insert(unit, slot);
    }

    /// `WaygateActivate` 同步单位能力 bit `0xb`（`0x6f1112c0` 侧写）。
    pub(crate) fn set_waygate_ability_bit(&mut self, unit: i32, on: bool) {
        if let Some(rec) = self.units.get_mut(&unit) {
            if on {
                rec.flags_5c |= 1 << 0xb;
            } else {
                rec.flags_5c &= !(1 << 0xb);
            }
        }
    }

    /// 作弊命令已知集合注入（`Cheat 0x6fbe3c8c` 静态命令表的产品面；表内容未逐条
    /// 转录，缺省空＝全未命中——不猜表内容）。首个消费者＝SM 控制台命令族 11 名
    /// （`audio::sm_console::register_console_commands`＝重建体 `FUN_6f339df0`
    /// 注册原语 `FUN_6f179ce0` 11 站的名集合注入形，E-0279 增补⑱）。
    ///
    /// **原语语义（E-0279 增补⑲① 定谳，2026-12-12 AUDIO-EV7 体级）**：注册链
    /// ＝`FUN_6f179ce0`（53B，9 压参经 STORM.DLL `Ordinal_580` thunk 取哈希二元组
    /// →`FUN_6f179d50` 写表体 259B）→ **主表 `0x6fbe3c8c` GetOrAdd**
    /// （`FUN_6f178730`）；**注册键＝`Storm!#580(名串,0,0,0)` 64 位哈希高^低**
    /// （确定性哈希，非时间戳）⇒ **同名重复注册＝同键命中旧节点＝写表体全域覆写**
    /// （`+0x24` X 槽快拷贝重新分配）；同回调不同名＝不同键→多节点共存
    /// （增补⑲①「重复注册行为定谳」）。产品集合语义（同名＝在册一次）与该形
    /// 一致，无差异面。
    pub fn register_cheat_command(&mut self, cmd: &str) {
        self.cheat_commands.insert(cmd.to_string());
    }

    /// 作弊命令已知集合移除（注销原语 `FUN_6f179e60` 的产品面——拆除体
    /// `FUN_6f33d380` 11 站 `0x6f33d3b6..d41a` 同序注销，E-0279 增补⑱①；SM 族
    /// 承载＝`audio::sm_console::unregister_console_commands`）。
    ///
    /// **原语自身语义（E-0279 增补⑲① 定谳，2026-12-12 AUDIO-EV7 体级；本注
    /// 取代旧「未取证＝沿留」句）**：`FUN_6f179e60`（100B）遍历主表链头
    /// `DAT_6fbe3c98`（next=`[节点+DAT_6fbe3c90 基+4]`），**匹配键＝
    /// `[节点+0x40]==ECX`＝回调指针（非名串）**；命中→第二表清理
    /// `FUN_6f179980`→主表双链摘除 `FUN_6f17a2a0`→虚调 `[主表对象 *0x6fbe3c8c+0]`
    /// 释放节点→续遍历（**摘除全部匹配节点**）；**未注册注销＝零命中零操作
    /// 静默返（无告警无副作用）** ⇒ 注销幂等，产品 `BTreeSet::remove` 同语义。
    /// 差异面（如实保留，不抹平）：引擎匹配键＝回调指针域（同回调双名在引擎
    /// 侧一次注销全摘）、产品承载＝名串集合（同回调双名不可区分）——增补⑲①
    /// 「名集合承载不可区分面」在档。
    pub fn unregister_cheat_command(&mut self, cmd: &str) {
        self.cheat_commands.remove(cmd);
    }

    /// `PreloadGen` GetTickCount 注入钟（`0x6f154d30` thunk 的产品显式输入面——
    /// E-0221 2026-12-07 增补：`PreloadGenStart` 存 `[mgr+0xC]`、`PreloadGenEnd`
    /// 写支内取时。缺省 `None`＝宿主未接线，`PreloadGenStart`/`PreloadGenEnd`
    /// 非空名结构化拒；测试/宿主显式注入以固定计时）。
    pub fn set_preload_clock_ms(&mut self, ms: u32) {
        self.preload_clock_ms = Some(ms);
    }

    /// 单位可选旗（`byte[unit+0x20] & 2`——`SelectUnit` 加选门）。
    pub(crate) fn unit_selectable_flag(&self, unit: i32) -> bool {
        // `byte[unit+0x20]` bit1＝[`UnitRecord::flags_20`]（E-0328 §2.1 读方＋
        // E-0278 第四刀写方；2026-12-18 本刀勘正承载域——旧 `class_bits_248
        // & 2`＝非同域站位，`+0x248` 是分类位域，+0x20 首字段域专字段承接）。
        // 运行期供给＝创建漏斗（FUN_6f88e130 尾段，`create_unit_world`）＋
        // SetSelectable 直注（`set_unit_selectable`）。
        self.units
            .get(&unit)
            .map(|r| r.flags_20 & 2 != 0)
            .unwrap_or(false)
    }

    /// 消息区单条投递（`DisplayTextToPlayer` 与既有 `DisplayTimedTextToPlayer` 同入
    /// `timed_texts`——消息区单一真相；E-0328 M2-W 续作）。
    pub(crate) fn timed_text_push(&mut self, rec: TimedTextRecord) {
        self.timed_texts.push(rec);
    }

    /// `ClearTextMessages`：清空消息区（`[CGameUI+0x3e8]->0x6f0c2340`）。
    pub(crate) fn timed_texts_clear(&mut self) {
        self.timed_texts.clear();
    }

    /// `DestroyFilter`：移除 `filterfuncs` 记录（`0x6f26c5f0` 释放体）；返是否在册。
    pub(crate) fn filterfunc_remove(&mut self, handle: i32) -> bool {
        self.filterfuncs.remove(&handle).is_some()
    }

    /// 荒地格集写（E-0328 `SetBlight` 圆域/`SetBlightPoint` 单格；复用 E-0327
    /// `geom_region.blight_cells` 与共享寻路格网 `bit 0x20` 写核——单一真相，
    /// **不**经 `apply_blight_rect`：那是 `SetBlightRect` 专属写日志）。
    ///
    /// `cells`＝128 格整数坐标 `(gx, gy)`（BLIGHT-W2 R160 C-B3 后＝
    /// `grid_cell_of`/对齐形换算）；`mask`＝玩家掩码 u16（核链 value 实参——
    /// R160 C-B2 `FUN_6f2332d0/6f2334f0` per-cell 值语义：置位 `|=mask` 多玩家
    /// 位共存／清除 `&=0x8000` 清全部玩家位〔bit15 保留、产品恒 0＝空掩码删
    /// 条目〕）＋该格 4×4 通行子格高字节 `0x20` 位写。返写入格数。
    pub(crate) fn apply_blight_cells(
        &mut self,
        cells: impl Iterator<Item = (i32, i32)>,
        add: bool,
        mask: u16,
    ) -> usize {
        let step = crate::world_runtime::player_trig_geom::geom_region::BLIGHT_STEP;
        let mut written = 0usize;
        for (gx, gy) in cells {
            if add {
                *self
                    .player_trig_geom
                    .geom
                    .blight_cells
                    .entry((gx, gy))
                    .or_insert(0) |= mask;
            } else if let Some(e) = self.player_trig_geom.geom.blight_cells.get_mut(&(gx, gy)) {
                *e &= 0x8000;
                if *e == 0 {
                    self.player_trig_geom.geom.blight_cells.remove(&(gx, gy));
                }
            }
            // `[min_y, min_x, max_y, max_x]`（`CRect` 布局）＝整格半开区间。
            let aligned = [
                gy as f32 * step,
                gx as f32 * step,
                (gy + 1) as f32 * step,
                (gx + 1) as f32 * step,
            ];
            crate::script_runtime::player_trig_geom_natives::apply_blight_pathing_bit(
                self, aligned, add,
            );
            written += 1;
        }
        written
    }

    /// 类型树子关系登记（config+0x16c/+0x170 域的显式供给）。
    pub fn typed_children_register(&mut self, fourcc: i32, children: &[i32]) {
        self.typed_children.insert(fourcc, children.to_vec());
    }

    /// 第二族关系登记（config+0x178/+0x17c 域的显式供给）。
    pub fn typed_second_family_register(&mut self, fourcc: i32, items: &[i32]) {
        self.typed_second_family.insert(fourcc, items.to_vec());
    }

    /// 字面量串表快照接线（编译产物 symtab——桥内串 id 解析面）。
    pub fn set_literal_strings(&mut self, names: &[String]) {
        self.literal_strings = names.to_vec();
    }

    /// FUN_6f215f40（E-0278m asm 定谳）：类型树递归计数。per 节点计数
    /// =旗选 reg 域之和——bit0→[+0x1c]（互斥基值）else bit4→[+0x28]；
    /// bit1→+= [+0x20]；bit2→+= [+0x24]；子项（config+0x16c/+0x170 列）
    /// 同旗递归（bit5=停子递归）；bit3→第二族（config+0x178/+0x17c）
    /// 逐项旗|2 递归；返回=子树和（EAX=ESI 累加）。
    /// 节点 `[+0x28]` 值由 `node_28` 供给（`None`＝该节点无 `[+0x28]` 域记录）。
    fn typed_count(
        &self,
        slot: i32,
        fourcc: i32,
        flags: u32,
        node_28: impl Fn(&Self, i32, i32) -> Option<i32> + Copy,
    ) -> i32 {
        let mut total = 0i32;
        let reg = self
            .tech_trees
            .get(&slot)
            .and_then(|tree| tree.regs.get(&fourcc));
        let val_28 = node_28(self, slot, fourcc);
        if reg.is_some() || val_28.is_some() {
            if flags & 1 != 0 {
                total += reg.map_or(0, |r| r.active_1c);
            } else if flags & 0x10 != 0 {
                total += val_28.unwrap_or(0);
            }
            if flags & 2 != 0 {
                total += reg.map_or(0, |r| r.queued_20);
            }
            if flags & 4 != 0 {
                total += reg.map_or(0, |r| r.other_24);
            }
        }
        if flags & 0x20 == 0 {
            if let Some(children) = self.typed_children.get(&fourcc) {
                for child in children {
                    total += self.typed_count(slot, *child, flags, node_28);
                }
            }
        }
        if flags & 8 != 0 {
            if let Some(items) = self.typed_second_family.get(&fourcc) {
                for item in items {
                    total += self.typed_count(slot, *item, flags | 2, node_28);
                }
            }
        }
        total
    }

    pub(super) fn typed_unit_count(&self, slot: i32, fourcc: i32, flags: u32) -> i32 {
        self.typed_count(slot, fourcc, flags, |c, s, f| {
            c.tech_trees
                .get(&s)
                .and_then(|t| t.regs.get(&f))
                .map(|r| r.total_28)
        })
    }

    /// 科技树递归计数（E-0328 `GetPlayerTechCount`/`SetPlayerTechResearched` 的
    /// `FUN_6f2486d0 → FUN_6f215f40`）：节点 `[+0x28]`＝`tech_levels` 已研究等级，
    /// 依赖表/第二族复用宿主注入的 `typed_children`/`typed_second_family`。
    pub(crate) fn tech_tree_count(&self, slot: i32, tech: i32, flags: u32) -> i32 {
        self.typed_count(slot, tech, flags, |c, s, f| {
            c.tech_levels.get(&(s, f)).copied()
        })
    }

    /// dialog 按钮登记（E-0278 面①：AddButton/AddQuitButton 共核——
    /// 解析 miss=0 句柄静默返；quit/计分旗按 AddQuitButton 形）。
    pub(super) fn dialog_add_button(
        &mut self,
        dialog: i32,
        hotkey: i32,
        quit: bool,
        score_flag: Option<bool>,
    ) -> i32 {
        let Some(rec) = self.dialogs.get_mut(&dialog) else {
            return 0;
        };
        rec.buttons.push(DialogButtonRecord {
            hotkey,
            quit,
            score_flag,
        });
        let idx = rec.buttons.len() - 1;
        let bh = DIALOG_BUTTON_HANDLE_BASE.wrapping_add(self.next_button_handle);
        self.next_button_handle += 1;
        self.dialog_buttons.insert(bh, (dialog, idx));
        bh
    }

    /// 玩家观察者标志注入（IsPlayerObserver 显式输入面）。
    pub fn set_player_observer(&mut self, slot: i32, observer: bool) {
        self.player_observers.insert(slot, observer);
    }

    /// 组容器读面（枚举结果对账）。
    pub fn group_members(&self, group: i32) -> Option<&[i32]> {
        self.groups.get(&group).map(|g| g.members.as_slice())
    }

    /// 组容器读面（E-0292 勘误对齐 w36 R16——destroy_requested 审计）。
    pub fn groups(&self) -> &BTreeMap<i32, GroupRecord> {
        &self.groups
    }

    /// 族1 订阅目标对账面。
    pub fn fire_target(&self, seq: u32) -> Option<FireTarget> {
        self.targets.get(&seq).copied()
    }

    /// fire 窗口当前事件键读面（`GetManipulatedItem` 跳表分路用；与
    /// [`TickExecCore::ctx_event_key`] 同窗同置同清）。
    pub(crate) fn event_ctx_key(&self) -> Option<u32> {
        self.ctx_event_key
    }

    // ===== E-0269 增补（JGAP-EV）Q4 owner 写原语消费面（2026-12-07 JGAP-Q4-W） =====

    /// SetUnitOwner 所有权转移站登记面读视图（每次跨主转移恰一条；同主快路
    /// 零登记——emu E6a 零副作用口径）。
    pub fn owner_transfers(&self) -> &[super::native::units::OwnerTransferRecord] {
        &self.owner_transfers
    }

    /// 本机槽 `[host+0x28]` u16 显式注入（Q4 ⑨门；载体分立见
    /// [`TickExecCore`] 字段注——与 `map_host.local_slot`(+0x2a) 不混同）。
    pub fn set_local_slot_host28(&mut self, slot: Option<i32>) {
        self.local_slot_host28 = slot;
    }

    /// 本机槽 `[host+0x28]` 读面。
    pub fn local_slot_host28(&self) -> Option<i32> {
        self.local_slot_host28
    }

    /// `[player+0x80]` food made 掩码格读面（缺省 0——AGILE 格引擎写方沿留）。
    pub fn player_food_made_cell(&self, slot: i32) -> i32 {
        self.player_food_made_cells.get(&slot).copied().unwrap_or(0)
    }

    /// `[player+0x80]` 格显式注入（测试/宿主预置；引擎写方=会话域沿留）。
    pub fn set_player_food_made_cell(&mut self, slot: i32, value: i32) {
        self.player_food_made_cells.insert(slot, value);
    }

    /// `[player+0x248]` 掩码上限格读面（缺省 0；Q4 ⑥⑧ 无符号 max 维护门）。
    pub fn player_food_made_cap(&self, slot: i32) -> i32 {
        self.player_food_made_caps.get(&slot).copied().unwrap_or(0)
    }

    /// `[player+0x248]` 上限格显式注入（测试/宿主预置）。
    pub fn set_player_food_made_cap(&mut self, slot: i32, value: i32) {
        self.player_food_made_caps.insert(slot, value);
    }

    /// Q4 ⑤′ 能力记录 `[rec+0xe0]` 型别顶替显式注入（vt+0x368 门命中面；
    /// 缺省无顶替=基型 [unit+0x30]）。
    pub fn set_owner_transfer_type_override(&mut self, unit: i32, type_id: i32) {
        self.owner_transfer_type_override.insert(unit, type_id);
    }

    // ===== E-0278 增补（JGAP-EV）Q6 AI guard 域消费面（2026-12-07 JGAP-Q5-W） =====

    /// 玩家域 guard 链读面（`[玩家+0x2d4/0x2d8]` 双掩码对＋FUN_6f044150
    /// 首取实体；键=玩家槽）。
    pub fn guard_chain(&self, slot: i32) -> Option<super::native::units::GuardChainRecord> {
        self.guard_chains.get(&slot).copied()
    }

    /// 玩家域 guard 链显式供给（引擎写方=AI guard 域本体沿留）。
    pub fn set_guard_chain(&mut self, slot: i32, chain: super::native::units::GuardChainRecord) {
        self.guard_chains.insert(slot, chain);
    }

    /// FUN_6f6698f0 单位侧实体显式注入（深体未逐＝缺省 0 miss）。
    pub fn set_unit_side_entity(&mut self, unit: i32, entity: i32) {
        self.unit_side_entities.insert(unit, entity);
    }

    /// 单位侧实体子链显式注入（`[ebx+0x30/0x34]` 门＋FUN_6f8aa520 站实参）。
    pub fn set_unit_side_subchain(
        &mut self,
        unit: i32,
        chain: super::native::units::GuardChainRecord,
    ) {
        self.unit_side_subchains.insert(unit, chain);
    }

    /// FUN_6f5c6050(1,0,1,1) 构造键显式注入（体未逐＝e0253 未决②沿留；
    /// 缺省 None=FUN_6f46f440 miss）。
    pub fn set_guard_ability_key(&mut self, key: Option<i32>) {
        self.guard_ability_key = key;
    }

    /// FUN_6f88e130 门③ vt+0x114 返值 bit0x10 显式注入（缺省 false 门通过）。
    pub fn set_vt114_flag10(&mut self, unit: i32, flag: bool) {
        self.vt114_flag10.insert(unit, flag);
    }

    /// FUN_6f893810 guard 注册站登记面读视图（emu E9a/E9b 对拍面）。
    pub fn guard_registrations(&self) -> &[super::native::units::GuardRegistrationRecord] {
        &self.guard_registrations
    }

    /// FUN_6f6608c0 选区掩码走查站登记面读视图（emu E8 对拍面）。
    pub fn guard_flags_walks(&self) -> &[super::native::units::GuardFlagsWalkRecord] {
        &self.guard_flags_walks
    }

    /// FUN_6f88e130 刷新/招募站登记面读视图（门序＋广播序承载）。
    pub fn guard_refreshes(&self) -> &[super::native::units::GuardRefreshRecord] {
        &self.guard_refreshes
    }

    /// `[unit+0x5c]` 旗标域读面（Q6 门②/置位站对拍；无记录=None）。
    pub fn unit_flags_5c(&self, unit: i32) -> Option<u32> {
        self.units.get(&unit).map(|r| r.flags_5c)
    }

    /// `[能力+0x20]` 能力成员旗域读面（FUN_6f6608c0 走查写站对拍；缺省 0）。
    pub fn ability_flag_20(&self, unit: i32, ability: i32) -> u32 {
        self.units
            .get(&unit)
            .and_then(|r| r.ability_flags_20.get(&ability).copied())
            .unwrap_or(0)
    }

    // ===== 族4 PrMaps Optimizer 巡检域（GAME-TICK-W R226 接线面） =====

    /// 族4 变更旗置位（tile id→组/位；`[this+0x98]` 位图写面）。引擎写方＝
    /// E-0267 注册侧（rect→空间写）沿留＝**宿主/测试显式输入面**——族4 fire
    /// 即消费（[`Self::prmaps_patrol`] 分发器走查后逐 dword 清零＝一次性变更
    /// 旗，WS8）。组号超出位图界＝结构化拒（与分发器 [`PatrolError::
    /// GroupOutOfRange`] 同界——调用方保持 `[this+0xa8]` 组数与位图长度
    /// 一致）。
    pub fn prmaps_mark_dirty_tile(&mut self, flat_id: u32) -> Result<(), PatrolError> {
        let group = flat_id >> 5;
        if group as usize >= self.prmaps_patrol.bitmap_098.len() {
            return Err(PatrolError::GroupOutOfRange(group));
        }
        self.prmaps_patrol.bitmap_098[group as usize] |= 1 << (flat_id & 31);
        Ok(())
    }
}
