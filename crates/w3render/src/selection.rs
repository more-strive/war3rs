//! 多选与编队（S6-W1）：框选命中、加减选、同类选、编队表、发令集合。
//!
//! 与 [`crate::input`] 同一纪律——**纯几何/纯数据、零 Bevy 依赖**，
//! 默认 `cargo test`（无 window 特性）就能锁死「框住谁、加选谁、召回谁」。
//! 窗口侧（[`crate::app::input`]）只做键鼠状态机接线。
//!
//! 选择语义：`selection: Vec<EntityId>` 空即无选，**首个是领队**（HUD
//! 详情/施法代表——原版多选时施法只对子组首领发，v1 领队即首个）。

use crate::scene::Scene;
use w3proto::EntityId;

/// 拖框阈值（物理像素）：按下到抬起位移超过它才算框选，否则按点击结算。
/// 手持鼠标的微颤不该把一次点选偷换成框选——原版同理。
pub const MARQUEE_DRAG_PX: f32 = 6.0;

/// 双击判定窗口（秒）：两次点中同一单位间隔在此内 = 双击选同类。
pub const DOUBLE_CLICK_SECS: f32 = 0.4;

/// 编队数量（数字键 1-9/0 → 槽 0..=9）
pub const GROUP_COUNT: usize = 10;

/// 编队表：`groups[n]` = 数字键 `n+1`（第 10 键为 0）绑定的单位集合。
/// 组内容是建队/加队时刻的选择快照——单位之后离场/阵亡不在本地清除
/// （客户端没有可靠的死亡信号；服务器对死单位令回拒，与 demo 发令
/// 同径），召回时原样恢复。
pub type Groups = [Vec<EntityId>; GROUP_COUNT];

/// 框选命中：屏幕矩形（物理像素、任意对角序）与单位外接方块**相交**的
/// 己方单位（残影除外），id 升序（`Scene::entities` 天然序）。
///
/// 「己方」= 与本地视点同队（[`Scene::is_enemy_of_me`] 的反向同源约定）；
/// me 未知（观战/未收到 Welcome）→ 空手而归：观战没有指挥权，原版观战
/// 同样框不动单位。判据是**相交**而非中心 containment：大体型建筑中心
/// 可能不在框内但图形已擦到框边——原版擦边即选。
pub fn marquee_hits(scene: &Scene, a: [f32; 2], b: [f32; 2]) -> Vec<EntityId> {
    let Some(team) = scene.my_team() else {
        return Vec::new();
    };
    let (x0, x1) = if a[0] <= b[0] {
        (a[0], b[0])
    } else {
        (b[0], a[0])
    };
    let (y0, y1) = if a[1] <= b[1] {
        (a[1], b[1])
    } else {
        (b[1], a[1])
    };
    scene
        .entities
        .iter()
        .filter(|s| !s.ghost && s.team == team)
        .filter(|s| {
            let half = s.size_px * 0.5;
            s.screen[0] + half >= x0
                && s.screen[0] - half <= x1
                && s.screen[1] + half >= y0
                && s.screen[1] - half <= y1
        })
        .map(|s| s.id)
        .collect()
}

/// Shift+点选：命中单位在集合内 → 移除；不在 → 追加。领队（首个）不动——
/// 原版加选不换领队，只有清空重选才换。
pub fn shift_click(sel: &mut Vec<EntityId>, id: EntityId) {
    if let Some(pos) = sel.iter().position(|&x| x == id) {
        sel.remove(pos);
    } else {
        sel.push(id);
    }
}

/// Ctrl+点选：只加不减、去重（shift_click 的加入臂）——原版 Ctrl+点
/// 是临时并入选，不像 Shift 会切掉已有成员。
pub fn ctrl_click(sel: &mut Vec<EntityId>, id: EntityId) {
    if !sel.contains(&id) {
        sel.push(id);
    }
}

/// Tab 子组切换（S6-W1c）：把选择集合按 `kind_of`（渲染 kind）**首现序**
/// 分组，返回下一组（wrap）。<2 组 = `None`（单类选择/空选无子组可切
/// ——调用方保持既有行为）；组内成员保持选择集合原序（id 升序框选
/// 天然序/加选追加序）。
///
/// 「首现序」= 选择集合里的出现序，不是 EntityKind 枚举序——循环顺序
/// 跟玩家框选/加选的构成一致，切一圈回到起点。原版按子组循环的正宗
/// 语义（子组=同类型单位集合），v1 以渲染 kind 为类型判据（与
/// [`same_kind_on_screen`] 同口径）。
pub fn cycle_subgroup(
    selection: &[EntityId],
    kind_of: impl Fn(EntityId) -> Option<u8>,
) -> Option<Vec<EntityId>> {
    // 组序 = kind 首现序；组内 = 选择集合原序
    let mut order: Vec<u8> = Vec::new();
    let mut groups: Vec<Vec<EntityId>> = Vec::new();
    for &id in selection {
        let Some(k) = kind_of(id) else {
            continue; // 不在场（视野外）的单位不入子组循环——无 kind 可判
        };
        match order.iter().position(|&x| x == k) {
            Some(i) => groups[i].push(id),
            None => {
                order.push(k);
                groups.push(vec![id]);
            }
        }
    }
    if groups.len() < 2 {
        return None;
    }
    // 当前组 = 领队（首成员）所在组；切到下一组（wrap）
    let first = selection.first().copied()?;
    let cur = kind_of(first)?;
    let idx = order.iter().position(|&x| x == cur)?;
    let next = (idx + 1) % groups.len();
    Some(std::mem::take(&mut groups[next]))
}

/// 双击选同类：视口内与 `seed` 同 `EntityKind` 的己方单位全收（含 seed）。
/// 原版双击 = 屏幕上同类型一次全选；v1 以渲染 kind 为「同类」判据
/// （建筑同 kind 也收，原版同理）。
pub fn same_kind_on_screen(scene: &Scene, seed: EntityId, viewport: [f32; 2]) -> Vec<EntityId> {
    let Some(team) = scene.my_team() else {
        return Vec::new();
    };
    let Some(kind) = scene.entity(seed).map(|s| s.kind) else {
        return Vec::new();
    };
    scene
        .entities
        .iter()
        .filter(|s| !s.ghost && s.team == team && s.kind == kind)
        .filter(|s| {
            (0.0..=viewport[0]).contains(&s.screen[0]) && (0.0..=viewport[1]).contains(&s.screen[1])
        })
        .map(|s| s.id)
        .collect()
}

/// Ctrl+数字 建队：当前选择快照。空选择 = **无操作**（不清既有组——
/// 手滑 Ctrl+数字 不该抹掉一队兵；原版同判，假设档记源码待真机核对）。
pub fn assign_group(groups: &mut Groups, idx: usize, sel: &[EntityId]) {
    if !sel.is_empty() {
        groups[idx] = sel.to_vec();
    }
}

/// Shift+Ctrl+数字 加队：去重并入（保持既有序 + 新成员追加序）。
pub fn append_group(groups: &mut Groups, idx: usize, sel: &[EntityId]) {
    for &id in sel {
        if !groups[idx].contains(&id) {
            groups[idx].push(id);
        }
    }
}

/// 发令集合：`selection` 中属于本玩家的活体单位（[`w3proto::ClientView::units`]
/// 下行面即「本玩家己方单位」）；无己方选择时退到自英雄——单选时代的
/// 语义保持（选中敌方单位是「看」不是「指挥」，本地滤掉比让服务器
/// 拒一圈更诚实；观战两者皆空 → 空批不发）。
pub fn command_units(
    selection: &[EntityId],
    mine: &[EntityId],
    hero: Option<EntityId>,
) -> Vec<EntityId> {
    let owned: Vec<EntityId> = selection
        .iter()
        .copied()
        .filter(|id| mine.contains(id))
        .collect();
    if owned.is_empty() {
        hero.into_iter().collect()
    } else {
        owned
    }
}

/// 施法代表（子组首领语义，W1 余量）：多选时施法/用物品只对领队发——
/// 原版多选施法 = 当前子组首领**单发**（与 [`command_units`] 的全体
/// 受令正交：移动/攻击是群体令、施法是首领令）。领队 = 选择集合首个
/// **己方**单位；无己方选择退自 hero；观战 → None。
pub fn cast_leader(
    selection: &[EntityId],
    mine: &[EntityId],
    hero: Option<EntityId>,
) -> Option<EntityId> {
    selection
        .iter()
        .copied()
        .find(|id| mine.contains(id))
        .or(hero)
}

#[cfg(test)]
mod tests;
