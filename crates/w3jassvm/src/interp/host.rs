//! `Interp` 的宿主注入与观测面（第二百四十刀拆模块，123 刀 host 先例）：
//! 会话/装载层向 VM 注入真值的 `set_*` 家族与观测读回——与解释器核心
//! （exec/natives/interp.rs 主体）按职责分文件。纯搬家零语义。

use super::item; // ItemInfo（interp.rs 内 mod item）
use super::multiboard;
use super::players;
use super::Interp;
use crate::value::Handle;

use super::{AbilityLadderEntry, ShopStock};

impl Interp<'_> {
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

    /// 破坏物句柄映射注入（G2 宿主面）：`count` 条预置破坏物（doo 种子）
    /// 逐条分配 VM 句柄——种子序 = 世界 id 确定性，桥侧先注 world
    /// （seed_destructibles）再调本面，两侧同序对齐。返回句柄表（G3+
    /// 下行/事件面消费；本刀只建映射供 KillDestructable/GetWidgetLife
    /// 寻址）。空表/零计数 = 无预置树（合成局常态，零成本）
    pub fn inject_destructables(&mut self, count: usize) -> Vec<crate::value::Handle> {
        (0..count as u32)
            .map(|world_id| {
                let h = self.alloc_handle();
                self.sim.destruct_of.insert(h.0, world_id);
                h
            })
            .collect()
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
}
