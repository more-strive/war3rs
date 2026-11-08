//! 单位 3D 模型运行时（R3 收官）：Bank/Animator/impostor 缓存在窗口侧的宿主。
//!
//! [`super::Viewer`] 持有 `Option<ModelRt>`——`None`（未传 `--models`）时
//! 窗口全走 2D 精灵路径，行为与本刀之前逐位一致（美术是增益不是门槛，
//! ADR-0002 双层纪律）。装载/查表在宿主外（w3cli 的 `watch_models` 层），
//! 本 crate 不碰 MPQ/w3objdata——与 IconProbe/NameProbe 同一探针纪律。
//!
//! # 借用形状
//!
//! [`Animator::units`] 会借走 Bank，而缓存/句柄表又要可变借用——两者不能
//! 同时经 `&mut ModelRt` 出口。所以本模块把每帧动画决策在 [`advance`] 里
//! 落成**自有**的 [`Pose`] 快照（不借任何东西），[`impostor_for`] 单入口
//! 拿快照回 Bank 解模型、光栅/上传缓存句柄——可变借用从头到尾留在这里。

use std::collections::HashMap;
use std::sync::Arc;

use bevy::asset::Assets;
use bevy::image::Image;
use bevy::prelude::Handle;

use w3formats::w3e::Terrain;
use w3proto::{ClientView, EntityId, EntityKind};

use crate::model::ModelTexture;
use crate::scene::model::impostor::{
    self, ImpostorCache, ImpostorKey, ModelProbe, ModelSupply, SelectionRProbe, ShadowWProbe,
};
use crate::scene::model::{Act, Animator, Bank};

/// 一个实体这一帧的动画决策（自有数据——窗口侧不借 Bank/Animator）
pub(crate) struct Pose {
    act: Act,
    time: Option<f32>,
    yaw: f32,
}

/// 窗口侧运行时（主线程，随 Viewer 生命周期）
pub(crate) struct ModelRt {
    bank: Bank,
    animator: Animator,
    poses: HashMap<EntityId, Pose>,
    cache: ImpostorCache,
    /// 键 → GPU 句柄，与 cache 同寿命——LRU 逐出的键同步摘句柄
    handles: HashMap<ImpostorKey, Handle<Image>>,
    /// ground_z（落地高度）需要 w3e；`None`（无图漫游窗）→ 不启用模型层
    terrain: Option<Arc<Terrain>>,
    /// 单位圆影贴图（供给期定死，不进缓存键）；影**宽**走
    /// [`ModelRt::shadow_w_probe`]（逐单位真值，进键）
    shadow: Option<ModelTexture>,
    /// 逐 rawcode 影宽探针（`shadowW` 真值；`None` = 全体无影）
    shadow_w_probe: Option<ShadowWProbe>,
    /// 逐 rawcode 选择圈半径探针（`collision×scale` 真值；`None` = 全体
    /// 走视觉回退——sync 选中盘消费；pub(super) 供 sync 跨模块读）
    pub(crate) selection_r_probe: Option<SelectionRProbe>,
    probe: ModelProbe,
}

/// 由供给建运行时（run() 组装期一次）
pub(super) fn boot(supply: ModelSupply, terrain: Option<Arc<Terrain>>) -> ModelRt {
    let mut bank = Bank::default();
    for (kind, team, mdx, textures) in supply.seeds {
        bank.insert(kind, team, mdx, textures);
    }
    ModelRt {
        bank,
        animator: Animator::new(),
        poses: HashMap::new(),
        cache: ImpostorCache::new(),
        handles: HashMap::new(),
        terrain,
        shadow: supply.shadow,
        shadow_w_probe: supply.shadow_w,
        selection_r_probe: supply.selection_r,
        probe: supply.probe,
    }
}

/// 收帧后推进（pump_frames 内调用）：首见 rawcode 惰性装载 + 动画状态机
/// 步进 + 落姿态快照。无地形（漫游窗）时整个模型层不启用——单位无从落地
pub(super) fn advance(rt: &mut ModelRt, view: &ClientView) {
    if rt.terrain.is_none() {
        return;
    }
    for &id in view.entities.keys() {
        let Some(rc) = view.rawcode(id).filter(|&r| r != 0) else {
            continue;
        };
        if rt.bank.has_typed(rc) {
            continue;
        }
        let mut got = false;
        for team in [0u8, 1u8] {
            if let Some((mdx, textures)) = (rt.probe)(rc, team) {
                rt.bank.insert_typed(rc, team, mdx, textures);
                got = true;
            }
        }
        if !got {
            rt.bank.mark_missing_typed(rc);
        }
    }
    rt.animator.update(view, &rt.bank);
    rt.poses = rt
        .animator
        .poses(view)
        .map(|(id, act, time, yaw)| (id, Pose { act, time, yaw }))
        .collect();
}

/// 模型命中的实体 → impostor GPU 句柄（未命中 `None` → 2D 路径）。
/// 单入口设计：cache/handles 的可变借用留在本模块，调用方只拿句柄
pub(super) fn impostor_for(
    rt: &mut ModelRt,
    view: &ClientView,
    id: EntityId,
    kind: EntityKind,
    team: u8,
    images: &mut Assets<Image>,
) -> Option<Handle<Image>> {
    let pose = rt.poses.get(&id)?;
    let rawcode = view.rawcode(id);
    let (typed, model) = rt.bank.resolve_layer(rawcode, kind, team)?;
    let mref = if typed {
        impostor::ModelRef::Typed(rawcode.unwrap_or(0), team)
    } else {
        impostor::ModelRef::Kind(kind, team)
    };
    // 影宽真值进键（ADR-0015 逐单位影定案）：贴图在 + 探针给出真值才画；
    // 缺任何一环（无 rawcode / 探针缺席 / 该单位影列缺席）= 无影
    let shadow_w = match (rt.shadow.as_ref(), rt.shadow_w_probe.as_ref(), rawcode) {
        (Some(_), Some(probe), Some(rc)) => probe(rc).map(|w| w.round() as u16).unwrap_or(0),
        _ => 0,
    };
    let key = impostor::key(mref, pose.act, pose.time, pose.yaw, shadow_w);
    let shadow = rt.shadow.as_ref();
    canvas_handle(&mut rt.cache, &mut rt.handles, images, &key, || {
        impostor::render(&key, &model.mdx, &model.textures, shadow)
    })
}

/// 「缓存→句柄」共用泵（单位与事件特效共用）：缓存命中零光栅零上传；
/// 未命中调 `render` 光栅入册；LRU 逐出的键同步摘句柄并释放 Assets 图
pub(super) fn canvas_handle(
    cache: &mut ImpostorCache,
    handles: &mut HashMap<ImpostorKey, Handle<Image>>,
    images: &mut Assets<Image>,
    key: &ImpostorKey,
    render: impl FnOnce() -> impostor::Impostor,
) -> Option<Handle<Image>> {
    if cache.get(key).is_none() {
        cache.put(*key, render());
    }
    // LRU 逐出的键同步摘句柄并释放 Assets 里的图
    for gone in cache.take_evicted() {
        if let Some(h) = handles.remove(&gone) {
            images.remove(&h);
        }
    }
    if let Some(h) = handles.get(key) {
        return Some(h.clone());
    }
    let im = cache.get(key)?;
    let handle = images.add(super::tex::impostor_image(im.rgba.clone()));
    handles.insert(*key, handle.clone());
    Some(handle)
}

/// 这个实体本帧会不会画 impostor（268）：与 [`impostor_for`] 同一条解析链
/// （姿态快照在场 ∧ Bank 能解层）——只读无副作用，不装载不缓存。
/// 选中盘/悬停圈据此决定是否把 z 提到自身圆影之上
pub(super) fn is_modeled(
    rt: &ModelRt,
    view: &ClientView,
    id: EntityId,
    kind: EntityKind,
    team: u8,
) -> bool {
    rt.terrain.is_some()
        && rt.poses.contains_key(&id)
        && rt
            .bank
            .resolve_layer(view.rawcode(id), kind, team)
            .is_some()
}
