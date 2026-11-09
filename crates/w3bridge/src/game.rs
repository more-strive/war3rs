//! 宿主域：[`ScriptedGame`] 的组装面与泵（impl 分域文件——施法面在
//! [`crate::spell`]，本文件是其余全部）。

use w3formats::w3e::Terrain;
use w3jassvm::Interp;
use w3objdata::UnitCatalog;
use w3sim::World;

use crate::backend::{xp::DEFAULT_XP_RANGE, WorldBackend};
use crate::{ScriptedGame, TICK_SECONDS};

mod feeds;

/// 英雄面板提取行：`(玩家槽, 世界 id, 学技余量, 技能册 [(4CC, lv)], 背包 [(槽, 4CC, 充能)])`
/// 英雄面板观测行（HUD 数值面）：桥 → 服务器泵的单体。原为五元组，
/// 第二百二十九刀加三围后结构化（可读 + 后续数值面免再拆签名）
#[derive(Debug)]
pub struct HeroPanelRow {
    pub slot: u8,
    pub hero: u32,
    pub skill_points: i32,
    pub abilities: Vec<(i32, u8)>,
    pub items: Vec<(u8, i32, u8)>,
    /// 三围合成值（基值 + 装备层，S4 数值面）；未建档如实 None
    pub stats: Option<(i32, i32, i32)>,
    /// 技能耗魔（W2 法力门）：槽序对齐 abilities（amcs round）；缺席 0
    pub mana_costs: Vec<i32>,
    /// 战斗属性四件（333 余量·数据半边，2026-11-09）：世界定义活值——
    /// 装备属性折定义=单点真值（EquipStatBonus 注），与战斗数学同源，
    /// 面板不重算防漂移。`(伤害下限, 上限)` 骰面区间；未建档如实 None
    pub damage: Option<(u32, u32)>,
    /// 护甲（定义活值，f32——线侧 ×10 量化一位小数档）；未建档 None
    pub armor: Option<f32>,
    /// 移速（原版 ms 口径：def 每 tick 位移 ÷ TICK_SECONDS round）；
    /// 不含 Entity.speed_bonus 乘法通道（减速/加速现状，显示归消费侧
    /// 记余量）；未建档 None
    pub move_speed: Option<u32>,
    /// 等级（VM `GetHeroLevel` 读面；native 未建档答 0，此处按「英雄
    /// 恒 ≥1」抬 1）
    pub level: u8,
}

/// hero_panels 扫描中间行（341 卫生行：复杂元组 lint 收口——
/// (slot, 世界 id, 伤害骰面区间, 护甲, 移速 ms)，字段义见 hero_panels）
type HeroScanRow = (u8, u32, Option<(u32, u32)>, Option<f32>, Option<u32>);

/// 玩家资源提取行（W5 资源下行数据链）：槽 → 四元资源。桥 → 服务器泵
/// 的单行（HeroPanelRow 同款居所）；VM 记账面单源（引擎购买/脚本赏金/
/// SetPlayerState 合成观测）
#[derive(Debug)]
pub struct PlayerResourceRow {
    pub slot: u8,
    pub gold: i32,
    pub lumber: i32,
    pub food_used: i32,
    pub food_cap: i32,
}

/// 商店目录提取行：`(店铺世界 id, [(4CC, 价, cur, max)])`
/// 一条上架提取（`shop_catalogs` 行元素）：`(4CC, 价, cur, max, 名)`——
/// 名 = units 面 `Name=`（物品面空串）
pub type ShopCatalogItem = (i32, u32, u8, u8, String);
pub type ShopCatalogRow = (u32, Vec<ShopCatalogItem>);

/// 一条技能文本（tooltip 刀下行条目的桥侧行）：serve 泵转换成
/// `w3proto::AbilityTextEntry`（bridge 不依赖 w3proto——构建图物理
/// 隔离，ShopCatalogRow 同款）。`hotkey` = 施法热键单字符（S6 依赖#3
/// 下行半边；源 = AbilityStrings `Hotkey=`，缺席空串）
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AbilityTextRow {
    pub code: i32,
    pub level: u8,
    pub name: String,
    pub tip: String,
    pub ubertip: String,
    pub hotkey: String,
}

impl<'a> ScriptedGame<'a> {
    /// 组装：VM（已 load/init_globals，config/main 由调用方决定）+ 世界。
    /// 世界内容全部由脚本驱动——用 [`World::empty`] 造空场
    pub fn new(vm: Interp<'a>, world: World) -> Self {
        Self::with_unit_data(vm, world, None, UnitCatalog::default())
    }

    /// [`new`] + 挂真图地形：GetTerrainType/GetTerrainVariance/IsPointBlighted
    /// 自此答 w3e 真值（世界仍由脚本驱动；arena 与 w3e 各管各的坐标面）
    pub fn with_terrain(vm: Interp<'a>, world: World, terrain: Terrain) -> Self {
        Self::with_unit_data(vm, world, Some(terrain), UnitCatalog::default())
    }

    /// 挂寻格网格（2.5 收官件）：IsTerrainPathable/SetTerrainPathable 的
    /// WALKABILITY 真值自此走 wpm 口径（CANT_WALK/BORDER 均不可走）+
    /// 写侧覆盖层。None 缺席 = 不设障（trait 默认语义）
    pub fn with_pathing(mut self, grid: crate::PathGrid) -> Self {
        let wire = w3jassvm::PathGridWire {
            width: grid.width,
            height: grid.height,
            cells: grid.cells,
            left: grid.left,
            bottom: grid.bottom,
        };
        self.vm.with_sim_backend(|b| b.set_pathing_grid(wire));
        self
    }

    /// 同时挂载已合并单位数值与可选地形；应在执行 config/main 前调用。
    /// 未在目录内的 rawcode 继续按无数值的 Script 占位，不伪造父本。
    pub fn with_unit_data(
        vm: Interp<'a>,
        world: World,
        terrain: Option<Terrain>,
        units: UnitCatalog,
    ) -> Self {
        Self::with_unit_data_and_layout(vm, world, terrain, units, crate::PlayerLayout::default())
    }

    /// 布局在脚本运行前固定；VM 保留地图原生编号，世界归属使用网络座位。
    pub fn with_unit_data_and_layout(
        vm: Interp<'a>,
        world: World,
        terrain: Option<Terrain>,
        mut units: UnitCatalog,
        player_layout: crate::PlayerLayout,
    ) -> Self {
        assert!(
            world.entities.is_empty() || player_layout == crate::PlayerLayout::default(),
            "自定义玩家布局须在空世界初始化"
        );
        let mut vm = vm;
        // 单位金价侧表（175 刀卖单位链）：ugol 快照——engine_buy_unit
        // 的 cost 参数（VM 无单位目录，桥经侧表喂价；learn_caps 同构）。
        // 须在 units move 进 backend 前取
        let unit_prices = units
            .units
            .iter()
            .map(|(k, v)| (i32::from_be_bytes(*k), v.gold_cost))
            .collect();
        // 名字两表（183 刀）：Name=/Propernames= 侧表快照——VM 不持有对象
        // 目录，桥做数值搬运（item_prices 同先例）。同样须在 units move
        // 进 backend 前取；名字不参与模拟，纯展示面。VM 那份喂
        // GetHeroProperName，桥自留一份供商店目录提取（S2 酒馆货架）
        let unit_names: Vec<(i32, String)> = units
            .names
            .iter()
            .map(|(k, v)| (i32::from_be_bytes(*k), v.clone()))
            .collect();
        let names_table: std::collections::BTreeMap<i32, String> =
            unit_names.iter().cloned().collect();
        let hero_proper: Vec<(i32, Vec<String>)> = units
            .proper_names
            .iter()
            .map(|(k, v)| (i32::from_be_bytes(*k), v.clone()))
            .collect();
        // 世界共享句柄（ADR-0010 D）：backend 与 ScriptedGame 同一实例——
        // 投影读面（world()）与泵（trait 方法内的 borrow_mut）分时段借用
        let world = std::sync::Arc::new(std::sync::Mutex::new(world));
        vm.set_sim_backend(Box::new(WorldBackend {
            player_layout,
            world: std::sync::Arc::clone(&world),
            terrain,
            terrain_edits: std::collections::HashMap::new(),
            blight_edits: std::collections::HashMap::new(),
            terrain_edits_made: 0,
            pathing: None,
            pathable_edits: std::collections::HashMap::new(),
            hero_ai: false,
            hero_of: std::collections::HashMap::new(),
            unit_abilities: std::mem::take(&mut units.abilities),
            true_sight_radius: 0.0,
            crit_profiles: Default::default(),
            item_bonuses: Default::default(),
            born_crit: Default::default(),
            learned_crit: Default::default(),
            units,
            destruct_templates: Default::default(),
            spawns: std::collections::HashMap::new(),
            info: std::collections::HashMap::new(),
            xp_range: DEFAULT_XP_RANGE,
            spawned_total: 0,
            combat_events: 0,
            attr_bonuses: w3jassvm::AttributeBonusesWire::default(),
            step_events: Vec::new(),
            script_events: Vec::new(),
        }));
        vm.set_unit_names(unit_names, hero_proper);
        Self {
            player_layout,
            vm,
            deaths_synced: 0,
            world,
            item_prices: std::collections::BTreeMap::new(),
            item_names: std::collections::BTreeMap::new(),
            dummy_items: std::collections::BTreeMap::new(),
            reincarnation_delays: std::collections::BTreeMap::new(),
            reincarnation_books: std::collections::BTreeMap::new(),
            learn_caps: std::collections::BTreeMap::new(),
            mana_costs: std::collections::BTreeMap::new(),
            unit_prices,
            unit_names: names_table,
            ability_strings: None,
            texts_emitted: std::collections::BTreeSet::new(),
        }
    }

    /// 供玩家输入及 UI 路由使用的同一布局（不更改 VM 的 Player 编号）。
    pub fn player_layout(&self) -> crate::PlayerLayout {
        self.player_layout
    }

    /// 世界只读借用（投影读面，ADR-0010 D）：组局组装层（w3cli serve）
    /// 的 Match 投影源。借用合同：**仅在两拍之间借用，泵内不重入**
    /// （`step` 内部不借用此句柄——借用冲突即 panic，回归测试锁纪律）
    pub fn world(&self) -> std::sync::MutexGuard<'_, World> {
        self.world.lock().expect("世界锁中毒")
    }

    /// 世界共享句柄（ADR-0010：组局组装层把同一实例交给 `Match`——
    /// 类型与 `w3server::Match` 的 `Arc<Mutex<World>>` 统一）
    pub fn world_handle(&self) -> std::sync::Arc<std::sync::Mutex<World>> {
        std::sync::Arc::clone(&self.world)
    }

    /// 取走上一拍世界事件（ADR-0010 A：脚本泵 → Match 投影的供给面）：
    /// wire 在桥内转回 `w3sim::SimEvent`（bridge 依赖两端，类型不出界）。
    /// 须在 [`ScriptedGame::step`] 之后调用（每拍覆盖）
    pub fn take_step_events(&mut self) -> Vec<w3sim::SimEvent> {
        self.vm
            .with_sim_backend(|b| b.take_step_events())
            .unwrap_or_default()
            .into_iter()
            .map(|w| match w.kind {
                0 => w3sim::SimEvent::Damage {
                    source: w.source,
                    target: w.target,
                    amount: w.amount,
                },
                _ => w3sim::SimEvent::Died {
                    unit: w.source,
                    killer: (w.target != 0).then_some(w.target),
                    x: w.x,
                    y: w.y,
                },
            })
            .collect()
    }

    /// 推一个引擎 tick：脚本时钟先行、世界随后、**世界死亡回灌第三拍**
    /// （顺序见 crate 文档——3.5 起死亡同步进规范泵序：世界击杀的 victim
    /// 在同 tick 内翻死 VM 单位并点火死亡触发器）。脚本回调内的执行错误
    /// 原样上抛（同 advance_clock 契约）
    pub fn step(&mut self) -> Result<(), w3jassvm::ExecError> {
        self.vm.sync_world_positions()?;
        self.vm.advance_clock(TICK_SECONDS)?;
        // 商店库存补货拍（3.4）：与触发器无交互的引擎内部态，紧跟时钟
        // 推进（istr 秒 × 20 tick/件，见 cosmetic::tick_stock）
        self.vm.tick_stock();
        let deaths = self
            .vm
            .with_sim_backend(|b| b.advance_with_deaths())
            .unwrap_or_default();
        let hits = self
            .vm
            .with_sim_backend(|b| b.world_damage_events())
            .unwrap_or_default();
        self.vm.sync_world_positions()?;
        self.vm.sync_world_damage(hits)?;
        if !deaths.is_empty() {
            self.deaths_synced += deaths.len() as u64;
            // 复活链裁决（G6 sim 腿）：册里有 AOre 技的死者入重生台账
            // （世界侧快照在清理拍已入账），无者释放——**必须在
            // sync_world_deaths 之前**（映射清理前册可查，见 reincarn.rs）
            self.resolve_reincarnations(&deaths);
            self.vm.sync_world_deaths(deaths)?;
        }
        // 昼夜钟回灌拍（昼夜时钟刀）：世界已推进——TIME_OF_DAY 槽写当前
        // 钟位，GetFloatGameState/GetTimeOfDay 读到推进中的真值（脚本跳钟
        // 在下一拍被世界值覆盖前已落世界——跳变即时、推进按拍）
        if let Some(t) = self.vm.with_sim_backend(|b| b.world_time_of_day()) {
            self.vm.set_world_time_of_day(t);
        }
        // 发令事件回灌拍（141）：世界 apply 是唯一事件源——脚本 Issue 与
        // 网络玩家令同径，本拍合流点火（脚本 Issue 当拍入队、本拍回灌）
        let orders = self
            .vm
            .with_sim_backend(|b| b.order_events())
            .unwrap_or_default();
        for ev in orders {
            self.vm.fire_world_order(ev)?;
        }
        // buff 回灌拍（3.11c）：先于 spell dispatch——Effect handler 里
        // IsUnitType(STUNNED) 读到的已是本拍施加结果（法力先行同款纪律）。
        // 只消费眩晕类（BuffKind::of 白名单）；未识码的效果回灌归后续刀
        let buffs = self
            .vm
            .with_sim_backend(|b| b.buff_events())
            .unwrap_or_default();
        for ev in buffs {
            if w3sim::BuffKind::of(ev.buff) == w3sim::BuffKind::Stun {
                self.vm.set_world_stunned(ev.unit, ev.gained);
            }
        }
        // 购买拍（3.4 购买链）：世界旁路的购买请求走 VM 引擎面
        // （金查扣/库存/入包/SELL_ITEM 事件）。买卖失败如实丢——拒因
        // 回执（客户端 UX）记余量；本拍先通语义链
        let buys = self
            .vm
            .with_sim_backend(|b| b.drain_buy_requests())
            .unwrap_or_default();
        for (buyer, shop, item) in buys {
            if let (Some(b), Some(s)) = (
                self.vm.handle_of_world(buyer),
                self.vm.handle_of_world(shop),
            ) {
                // 卖单位路径（175 刀选人链）：BuyItem 命中 units 库存表
                // 走 engine_buy_unit（金按 ugol 侧表/269 事件/CreateUnit）；
                // 缺价 = 缺数据不放开（i32::MAX 必拒，learn_caps 同纪律）
                if self.vm.shop_sells_unit(s, item) {
                    let cost = self.unit_prices.get(&item).copied().unwrap_or(i32::MAX);
                    self.vm.engine_buy_unit(b, s, item, cost)?;
                } else {
                    self.vm.engine_buy_item(b, s, item)?;
                }
            }
        }
        // 用物品拍（真人操作链第一刀）：世界旁路的用物品请求走 VM 引擎面
        // （槽位 → 物品 → 首技能 → cast_ability，UnitUseItem native 同径）。
        // 拒（空槽/无主动）如实丢——与购买同纪律，拒因回执记余量
        let uses = self
            .vm
            .with_sim_backend(|b| b.drain_use_item_requests())
            .unwrap_or_default();
        for (unit, slot, target, point) in uses {
            if let Some(u) = self.vm.handle_of_world(unit) {
                let t = target.and_then(|t| self.vm.handle_of_world(t));
                // 目标形式点不参与（线格式 0 填充）；点形式才作为落点
                let point = target.is_none().then_some(point);
                self.vm.engine_use_item(u, slot, t, point)?;
            }
        }
        // 吃树拍（真人操作链 G3 交互腿）：世界旁路的吃树请求走 VM 引擎
        // 面（主动闸→杀树→扣充能→回血 v1）。拒（无主动/树已不在）如实
        // 丢——与购买同纪律，拒因回执记余量
        let tree_uses = self
            .vm
            .with_sim_backend(|b| b.drain_use_item_destruct_requests())
            .unwrap_or_default();
        for (unit, slot, tree) in tree_uses {
            if let Some(u) = self.vm.handle_of_world(unit) {
                self.vm.engine_use_item_on_destructable(u, slot, tree)?;
            }
        }
        // 拾取拍（真人操作链 G4 地面物品）：世界旁路的拾取请求走 VM 引擎
        // 面（在地面闸→射程闸→入包）。拒（物品不在/超距/满包）如实丢——
        // 与购买同纪律，拒因回执记余量
        let picks = self
            .vm
            .with_sim_backend(|b| b.drain_pickup_requests())
            .unwrap_or_default();
        for (unit, item) in picks {
            if let Some(u) = self.vm.handle_of_world(unit) {
                self.vm.engine_pickup_item(u, item)?;
            }
        }
        // 槽位交换拍（真人操作链 S6 物品拖拽）：世界旁路的交换请求走 VM
        // 引擎面（界内/双空闸——记账交换，同单位槽位变化零码表重算）。
        // 拒（界外/双空）如实丢——与购买同纪律，拒因回执记余量
        let swaps = self
            .vm
            .with_sim_backend(|b| b.drain_swap_item_requests())
            .unwrap_or_default();
        for (unit, a, b) in swaps {
            if let Some(u) = self.vm.handle_of_world(unit) {
                self.vm.engine_swap_item_slots(u, a, b)?;
            }
        }
        // 丢弃拍（真人操作链 S6 物品拖拽）：世界旁路的丢弃请求走 VM 引擎
        // 面（有物/droppable 闸——detach 同径离包+技能码/三围整表重算，
        // 装备加成即时回收）。拒（空槽/锁定物）如实丢——同上纪律
        let drops = self
            .vm
            .with_sim_backend(|b| b.drain_drop_item_requests())
            .unwrap_or_default();
        for (unit, slot) in drops {
            if let Some(u) = self.vm.handle_of_world(unit) {
                self.vm.engine_drop_item(u, slot)?;
            }
        }
        // 学技能拍（真人操作链第二刀）：世界旁路的学技请求走 VM 引擎面
        // （四闸 + 消点 + IncUnitAbilityLevel，native 同径；闸参数 levels/
        // reqLevel 由本侧目录留档带入——VM 不持有 objdata）。拒（无点/
        // 册外/满级/门槛未到/目录缺行）如实丢——与购买同纪律，拒因回执
        // 记余量
        let learns = self
            .vm
            .with_sim_backend(|b| b.drain_learn_requests())
            .unwrap_or_default();
        for (unit, ability) in learns {
            let Some(&(max_level, req_level)) = self.learn_caps.get(&ability) else {
                continue; // 目录缺行：缺数据不放开（engine_buy_item 同纪律）
            };
            if let Some(h) = self.vm.handle_of_world(unit) {
                self.vm
                    .engine_learn_skill(h, ability, max_level, req_level)?;
            }
        }
        // 第四拍（3.3）：世界施法相位回灌——法力同步先行（handler 读到的
        // GetUnitState(MANA) 已是扣费后值），再按序五相位点火。顺序与
        // 死亡同步同理：世界先走完，脚本在同泵内看到结果
        let spells = self
            .vm
            .with_sim_backend(|b| b.spell_events())
            .unwrap_or_default();
        if !spells.is_empty() {
            crate::spell::dispatch(&mut self.vm, spells)?;
        }
        // 第五拍（终局链 v1）：英雄 AI 决策（每 20 tick 内建；关闭空转）
        self.vm.with_sim_backend(|b| b.hero_ai_step());
        self.vm.with_sim_backend(|b| b.finish_step_events());
        Ok(())
    }

    /// 观测：累计世界死亡同步数（世界击杀 → VM 翻死的次数）——
    /// 兵线真实阵亡/死亡事件点火的 e2e 信号
    pub fn deaths_synced_total(&self) -> u64 {
        self.deaths_synced
    }

    /// 观测透传：世界累计交战事件数（Damage/Died）——coverage/e2e 的
    /// 兵线接触信号
    /// 英雄 AI 开关（DoD 终局链 v1）：开 = 每 20 tick 对每队最早活英雄
    /// 下发 attack-move 至敌方古树（桥 pump 内建；宿主零编排）
    /// 玩家选中单位（英雄进场链）：VM 侧点火 EVENT_PLAYER_UNIT_SELECTED
    /// （DotA 选英雄入口）+ 世界侧英雄册登记（AI 消费）。
    /// 坏柄如实 Err（与 chat 同防御面）
    pub fn select_unit(
        &mut self,
        slot: u8,
        unit: w3jassvm::Handle,
    ) -> Result<(), w3jassvm::ExecError> {
        let player = w3jassvm::Handle(w3jassvm::PLAYER_BASE + u32::from(slot));
        self.vm.fire_player_unit_selected(player, unit)?;
        if let Some(world_id) = self.vm.world_id_of(unit) {
            self.vm
                .with_sim_backend(|b| b.player_selected(slot, world_id));
        }
        Ok(())
    }

    pub fn set_hero_ai(&mut self, on: bool) {
        self.vm.with_sim_backend(|b| b.set_hero_ai(on));
    }

    /// 玩家认领英雄（91 刀 DoD 编排面）：世界归属迁移到该槽——「选人」
    /// 在引擎语境 = 玩家获得英雄所有权（与 DotA 脚本 ZO1 的 SetUnitOwner
    /// 同构；脚本侧选人门未贯通前由宿主演玩家角色，与 -ap/-random 注入
    /// 同一编排性质）。册登记已由 select_unit 落位，本面只补归属腿。
    /// 所有权闸自此对该英雄放行（serve 侧 bot 命令的先决）
    pub fn assign_hero(&mut self, slot: u8, world_id: u32) {
        self.vm
            .with_sim_backend(|b| b.set_unit_owner(world_id, slot));
    }

    /// 玩家资源提取（W5 资源下行数据链）：全槽扫描出行——与
    /// [`Self::hero_panels`] 的「有英雄才出条目」不同，资源栏从 tick 0
    /// 就要在场（选人期也要看开局金币），**含全 0 槽**。&self 纯读
    /// （hero_panels 的 &mut 来自学技余量读，本面无此需求）
    pub fn player_resources(&self) -> Vec<PlayerResourceRow> {
        (0..u8::try_from(w3jassvm::interp::PLAYER_SLOTS).expect("槽数恒在 u8 内"))
            .filter_map(|slot| {
                let (gold, lumber, food_used, food_cap) = self.vm.player_resources(slot)?;
                Some(PlayerResourceRow {
                    slot,
                    gold,
                    lumber,
                    food_used,
                    food_cap,
                })
            })
            .collect()
    }

    /// 活体英雄面板提取（3.14 第二件）：世界扫描 `owner == slot ∧
    /// UnitClass.is_hero`（**复活换 id 免疫**——38 刀语义下 hero_of 类
    /// 台账会失效，owner 是迁移到新体的）→ VM 技能册/背包/学技余量读回
    /// （学技余量经 hero 域 native 臂单源读——`&mut` 由此而来）。
    /// 每槽至多一英雄（id 序首个）；无英雄的槽不出条目
    pub fn hero_panels(&mut self) -> Vec<HeroPanelRow> {
        let world = self.world();
        // (slot, world_id)：id 序扫描定序（§5.5），同槽多英雄取首个
        // (slot, id, 伤害区间, 护甲, 移速)：定义活值在扫描拍一次取走
        // （装备折定义后即战斗真值——面板与 combat/减免数学同源）
        let mut owned: Vec<HeroScanRow> = world
            .entities
            .iter()
            .filter(|e| {
                e.is_alive()
                    && e.unit_definition
                        .is_some_and(|d| d.base.class.is_some_and(|c| c.is_hero))
            })
            .filter_map(|e| {
                let slot = e.owner?;
                let (damage, armor, speed) =
                    e.unit_definition.as_ref().map_or((None, None, None), |d| {
                        (
                            Some((d.base.damage, d.damage_max)),
                            Some(d.armor),
                            Some((d.base.speed / crate::TICK_SECONDS).round() as u32),
                        )
                    });
                Some((slot, e.id, damage, armor, speed))
            })
            .collect();
        drop(world);
        // f32 无 Ord——显式 (slot, id) 键序（id 唯一破并列，确定性同旧整序）
        owned.sort_unstable_by_key(|&(slot, id, ..)| (slot, id));
        owned.dedup_by_key(|(slot, ..)| *slot);
        owned
            .into_iter()
            .filter_map(|(slot, id, damage, armor, speed)| {
                let h = self.vm.handle_of_world(id)?;
                Some(HeroPanelRow {
                    slot,
                    hero: id,
                    skill_points: self.vm.hero_skill_points(h),
                    abilities: self.vm.ability_book(h),
                    items: self.vm.inventory_of(h),
                    stats: self.vm.hero_stats(h),
                    mana_costs: self.hero_mana_costs(h),
                    damage,
                    armor,
                    move_speed: speed,
                    level: self.vm.hero_level(h).clamp(1, i32::from(u8::MAX)) as u8,
                })
            })
            .collect()
    }

    /// 技能文本供给（tooltip 刀下行，Pump::ability_texts 的数据源）：
    /// hero_panels 同款活体扫描——全部在册玩家英雄的在册技能，查
    /// AbilityStrings 侧表取 `Name=`/`Tip=`/`Ubertip=`（按当前级；缺席
    /// 列 = 空串）。**泵侧增量**：texts_emitted 去重，只报未发过的
    /// `(code, level)`——升级换级号自然补发新级。侧表缺席（未挂
    /// with_ability_strings）= 恒空（HUD 回退 4CC）
    pub fn ability_texts(&mut self) -> Vec<AbilityTextRow> {
        let Some(strings) = self.ability_strings.as_ref() else {
            return Vec::new();
        };
        let strings = strings.clone();
        let world = self.world();
        // (slot, world_id)：hero_panels 同款 id 序扫描（本供给无玩家
        // 归属——全英雄集合，文本册全局共享）
        let mut owned: Vec<u32> = world
            .entities
            .iter()
            .filter(|e| {
                e.is_alive()
                    && e.unit_definition
                        .is_some_and(|d| d.base.class.is_some_and(|c| c.is_hero))
            })
            .map(|e| e.id)
            .collect();
        drop(world);
        owned.sort_unstable();
        let mut out: Vec<AbilityTextRow> = Vec::new();
        for id in owned {
            let Some(h) = self.vm.handle_of_world(id) else {
                continue;
            };
            for (code, level) in self.vm.ability_book(h) {
                if level == 0 || !self.texts_emitted.insert((code, level)) {
                    continue;
                }
                let key: [u8; 4] = code.to_be_bytes();
                out.push(AbilityTextRow {
                    code,
                    level,
                    name: strings.name(key).unwrap_or_default().to_string(),
                    tip: strings.tip(key, u32::from(level)).unwrap_or_default(),
                    ubertip: strings.ubertip(key, u32::from(level)).unwrap_or_default(),
                    // 施法热键（S6 依赖#3）：等级无关，随首个 (code, level)
                    // 增量发出即到——消费端按 code 索引（W2 命令卡/tooltip）
                    hotkey: strings.hotkey(key).unwrap_or_default().to_string(),
                });
            }
        }
        out
    }

    /// 商店目录提取（客户端商店面 v1 + 180 刀单位面）：VM 物品库存表
    /// 全量 + 单位库存表（酒馆 Sellunits 静态货架/脚本上架）→
    /// `(店铺世界 id, [(4CC, 价, cur, max, 名)])`——同一店铺两源合并。
    /// 价目：物品走 item_prices（igol）、单位走 unit_prices（ugol）。
    /// 名（S2 酒馆货架）：units 面查 unit_names（`Name=`），物品面空串
    /// （物品名归 S3 数据源刀）；缺名如实空串——客户端回退 4CC。
    /// 桥接外的店（纯 VM 记账）不出条目——客户端买不到未落世界的
    /// 东西，如实缺席
    pub fn shop_catalogs(&self) -> Vec<ShopCatalogRow> {
        let mut rows: std::collections::BTreeMap<u32, Vec<ShopCatalogItem>> =
            std::collections::BTreeMap::new();
        let price = |item: i32, unit_table: bool| -> u32 {
            if unit_table {
                self.unit_prices.get(&item).copied().unwrap_or(0).max(0) as u32
            } else {
                self.item_prices.get(&item).copied().unwrap_or(0)
            }
        };
        for (source, unit_table) in [
            (self.vm.shops_stock(), false),
            (self.vm.shops_stock_units(), true),
        ] {
            for (shop, entries) in source {
                let Some(id) = self.vm.world_id_of(shop) else {
                    continue;
                };
                let out = rows.entry(id).or_default();
                out.extend(entries.into_iter().map(|(item, cur, max)| {
                    let name = if unit_table {
                        // S3 物品名：货架 dummy（h0XX）先映射真物品再取名；
                        // 普通单位（酒馆英雄）走单位名。映射缺席如实回退
                        // 单位名/空串——客户端 4CC 降级口径不变
                        match self.dummy_items.get(&item) {
                            Some(&real) => self.item_names.get(&real).cloned().unwrap_or_default(),
                            None => self.unit_names.get(&item).cloned().unwrap_or_default(),
                        }
                    } else {
                        // 物品面（VM 物品库存）：真物品名（218 的「物品名
                        // 归 S3」在此兑现）；缺名空串回退 4CC
                        self.item_names.get(&item).cloned().unwrap_or_default()
                    };
                    (
                        item,
                        price(item, unit_table),
                        cur.clamp(0, 255) as u8,
                        max.clamp(0, 255) as u8,
                        name,
                    )
                }));
            }
        }
        rows.into_iter().collect()
    }

    /// 本玩家的活体己方单位提取（酒馆选人链）：`(网络座位, [世界 id])`——
    /// hero_panels 同款活体扫描去 is_hero 门（选人期 buyer 是非英雄代理
    /// 单位）。id 序（§5.5）；容量 64（w3proto::PLAYER_UNITS_CAP——桥不依赖
    /// w3proto，同值副本记档）截断
    pub fn player_units(&mut self) -> Vec<(u8, Vec<u32>)> {
        let world = self.world();
        let mut owned: Vec<(u8, u32)> = world
            .entities
            .iter()
            .filter(|e| e.is_alive())
            .filter_map(|e| e.owner.map(|slot| (slot, e.id)))
            .collect();
        drop(world);
        owned.sort_unstable();
        let mut out: Vec<(u8, Vec<u32>)> = Vec::new();
        for (slot, id) in owned {
            match out.last_mut() {
                Some((s, ids)) if *s == slot => {
                    if ids.len() < 64 {
                        ids.push(id);
                    }
                }
                _ => out.push((slot, vec![id])),
            }
        }
        out
    }

    /// 计分板提取（客户端壳，162 刀）：VM 显示中的板直通——脚本建板/
    /// 填格/Dispay 之后，客户端拿到的就是脚本写进去的那张表
    pub fn scoreboard(&self) -> Option<w3jassvm::BoardView> {
        self.vm.multiboard_view()
    }

    /// 世界判胜读面（古树（Ancient kind）死亡后置位——终局链 v1）
    pub fn winner(&mut self) -> Option<u8> {
        self.vm.with_sim_backend(|b| b.world_winner()).flatten()
    }

    /// 世界终位哈希（DoD 长泵双跑的确定性断言面）
    pub fn world_hash(&mut self) -> u64 {
        self.vm.with_sim_backend(|b| b.world_hash()).unwrap_or(0)
    }

    pub fn combat_events_total(&mut self) -> u64 {
        self.vm
            .with_sim_backend(|b| b.combat_events_total())
            .unwrap_or(0)
    }

    /// 观测透传：离出生点超 4 格（128 单位）的单位数——兵线开拔信号
    pub fn units_displaced_total(&mut self) -> u64 {
        self.vm
            .with_sim_backend(|b| b.units_displaced_total())
            .unwrap_or(0)
    }

    /// 观测透传：累计单位出生数（不随移除清位）——「造了又移除」的
    /// dummy 周期（真图倒计时中期计时器）在 bridged 计数上不可见，
    /// 出生流量是唯一诚实信号
    /// 写侧地形态累计格数（2.5 恢复链 e2e 观测面）
    pub fn terrain_edits_total(&mut self) -> u64 {
        self.vm
            .with_sim_backend(|b| b.terrain_edits_total())
            .unwrap_or(0)
    }

    pub fn units_spawned_total(&mut self) -> u64 {
        self.vm
            .with_sim_backend(|b| b.units_spawned_total())
            .unwrap_or(0)
    }

    /// 执行脚本入口（config/main）——backend 在位，期间的 CreateUnit
    /// 同步落世界。main 应在 step 泵开始前调完
    pub fn call(&mut self, name: &str) -> Result<w3jassvm::Value, w3jassvm::ExecError> {
        self.vm.call(name)
    }

    /// 设置规范视点槽（ADR-0009 的桥侧透传，第二十八刀留言缝）：此后
    /// GetLocalPlayer 答该槽玩家——真图宿主同步门（==WO）与 gamecache
    /// Sync 链路自此点火。DotA 泵建议槽 1（WO）。应在 config/main 前调
    pub fn set_local_player(&mut self, slot: usize) {
        self.vm.set_local_player(slot);
    }

    /// 槽位/控制器真值注入（2.6）：会话开局布局——DotA 12 人局 =
    /// 0..=11 Playing/User、12..=15 Empty/None。应与 misc/local_player
    /// 同期（config 前）调；未注入走独立 VM 默认
    pub fn set_player_slot_state(&mut self, slot: usize, state: w3jassvm::SlotState) {
        self.vm.set_player_slot_state(slot, state);
    }

    pub fn set_player_control(&mut self, slot: usize, control: w3jassvm::PlayerControl) {
        self.vm.set_player_control(slot, control);
    }

    /// 挂 gameplay constants（`war3mapMisc.txt` → [`w3objdata::MiscData`]，
    /// 3.5）：NeedHeroXP 换 VM 英雄门槛表、HeroExpRange 覆盖引擎分摊圈。
    /// 应在 config/main 前调；缺席键不动默认（门槛 = 标准对战表、
    /// 圈 = melee 1200）
    pub fn apply_misc(&mut self, misc: &w3objdata::MiscData) {
        if let Some(need) = &misc.hero_xp_needed {
            self.vm.set_hero_xp_thresholds(need);
        }
        if let Some(range) = misc.hero_xp_range {
            self.vm.with_sim_backend(|b| b.set_hero_xp_range(range));
        }
        // 第三腿（3.5 三围换算，75 刀数据半边的消费面；96 刀起八键）：
        // 缺席键走原版缺省假设档（AttributeBonusesWire::default）——
        // regen 三键喂世界回复拍/攻速缩放（definition 同点换算）
        let d = w3jassvm::AttributeBonusesWire::default();
        let bonuses = w3jassvm::AttributeBonusesWire {
            str_hit_point: misc.str_hit_point_bonus.unwrap_or(d.str_hit_point),
            int_mana: misc.int_mana_bonus.unwrap_or(d.int_mana),
            agi_defense_base: misc.agi_defense_base.unwrap_or(d.agi_defense_base),
            agi_defense_bonus: misc.agi_defense_bonus.unwrap_or(d.agi_defense_bonus),
            agi_move: misc.agi_move_bonus.unwrap_or(d.agi_move),
            str_regen: misc.str_regen_bonus.unwrap_or(d.str_regen),
            agi_attack_speed: misc.agi_attack_speed_bonus.unwrap_or(d.agi_attack_speed),
            int_regen: misc.int_regen_bonus.unwrap_or(d.int_regen),
        };
        self.vm
            .with_sim_backend(|b| b.set_attribute_bonuses(bonuses));
        // 第四腿（昼夜时钟刀）：日长/夜界三键喂世界钟——缺席键走内建
        // 默认（底表真值 480/6/18，w3sim::DayCycle::default 同源）
        let dc = w3sim::DayCycle::default();
        let day_secs = misc.day_length.unwrap_or(dc.day_secs);
        let dawn = misc.dawn.unwrap_or(dc.dawn);
        let dusk = misc.dusk.unwrap_or(dc.dusk);
        self.vm
            .with_sim_backend(|b| b.set_day_cycle(day_secs, dawn, dusk));
        // 第五腿（fade 真值刀）：InvisSpeed 秒 → tick 量化（ADR-0005 同款；
        // 缺席走世界内建默认 = 底表 0.4s = 8 tick），下限 1 tick 防零值图
        if let Some(secs) = misc.invis_speed {
            let ticks = ((secs / TICK_SECONDS).round() as u32).max(1);
            self.vm.with_sim_backend(|b| b.set_recloak_ticks(ticks));
        }
    }

    /// 玩家聊天注入（模式选择的入口）：按注册序点燃该玩家命中的 chat
    /// 触发器（chat 域第十七刀的点火面）。slot = 玩家槽位 0..=15。
    /// 真图 WO（聊天注册者）实证解析为 Player(1)，但宿主不必预判——
    /// 对全部槽位逐一点火即桩免疫（只有注册者的触发器命中）
    pub fn chat(&mut self, slot: u8, msg: &str) -> Result<(), w3jassvm::ExecError> {
        self.vm
            .fire_player_chat(w3jassvm::Handle(w3jassvm::PLAYER_BASE + slot as u32), msg)
    }

    /// VM 只读访问（统计/桥接观测：`sim_bridged_units`、`global` 等）
    pub fn vm(&self) -> &Interp<'a> {
        &self.vm
    }

    /// VM 可变访问（宿主编排面，第二百零六刀）：学技前提补点等引擎
    /// 宿主 API（`grant_skill_points`）的正门——`vm()` 只读观测、本门
    /// 编排；不绕过桥的泵协议（世界令仍走 `world().apply`）
    pub fn vm_mut(&mut self) -> &mut Interp<'a> {
        &mut self.vm
    }
}

#[cfg(test)]
mod tests;
