//! 多选/编队纯逻辑回归（S6-W1）。
//!
//! 夹具走 [`crate::scene::Renderer`] 全链（terrain 烘焙 + view 泵）——
//! `Sprite::screen` 由相机投影而来，手拼容易跟真实投影漂移。

use super::*;
use crate::scene::Renderer;
use crate::terrain::BakeOptions;
use w3formats::w3e::{Terrain, TilePoint};
use w3proto::{ClientView, EntityKind, EntityState, Snapshot};

fn terrain() -> Terrain {
    let n = 33usize;
    let cells = vec![
        TilePoint {
            ground_height: 0x2000,
            water_raw: 0,
            texture_flags: 0,
            variations: 0,
            layer_cliff: 0,
        };
        n * n
    ];
    Terrain {
        format_version: 11,
        base_tileset: b'A',
        custom_tileset: false,
        ground_tilesets: vec![*b"Adrt"],
        cliff_tilesets: vec![],
        width: n,
        height: n,
        offset_left: 0.0,
        offset_bottom: 0.0,
        cells,
    }
}

fn ent(id: u32, kind: EntityKind, team: u8, x: i16, y: i16) -> EntityState {
    EntityState {
        id,
        kind,
        team,
        x,
        y,
        hp: 100,
        max_hp: 100,
        mana: 0,
        max_mana: 0,
        ghost: false,
        illusion: false,
        action: Default::default(),
        facing: 255,
    }
}

fn scene_with(me: Option<u8>, ents: Vec<EntityState>) -> crate::scene::Scene {
    let t = terrain();
    let mut r = Renderer::new(
        &t,
        [1280.0, 720.0],
        BakeOptions {
            px_per_tile: 2,
            shading: false,
        },
    );
    // 实体群在 (2000..2200, 2000) 一带：相机对准该处（scene/tests.rs
    // renderer() 同款 0.625 视野，保证 screen 坐标落在视口内）
    r.camera = crate::camera::Camera::new([2048.0, 2048.0], 0.625);
    r.me = me;
    let mut v = ClientView::new();
    v.apply(&w3proto::ServerMsg::Snapshot(Snapshot {
        tick: 10,
        entities: ents,
        events: vec![],
    }));
    r.update(&v, 0.0)
}

/// 取实体的屏幕坐标（marquee 断言用锚点）
fn screen_of(s: &crate::scene::Scene, id: u32) -> [f32; 2] {
    s.entity(id).map(|e| e.screen).unwrap_or([f32::NAN; 2])
}

#[test]
fn marquee_collects_own_team_only_and_excludes_ghost() {
    // 我 = P0（西队 0）；单位 1/2 己方、3 敌方、4 己方残影
    let mut ghost = ent(4, EntityKind::Melee, 0, 2040, 2040);
    ghost.ghost = true;
    let s = scene_with(
        Some(0),
        vec![
            ent(1, EntityKind::Melee, 0, 2000, 2000),
            ent(2, EntityKind::Melee, 0, 2100, 2000),
            ent(3, EntityKind::Melee, 1, 2050, 2000),
            ghost,
        ],
    );
    // 把 1/2/3/4 的屏幕位置都罩进一个大框（对角序反过来也行）
    let p1 = screen_of(&s, 1);
    let p2 = screen_of(&s, 2);
    let a = [p1[0] - 40.0, p1[1] - 40.0];
    let b = [p2[0] + 40.0, p2[1] + 40.0];
    assert_eq!(marquee_hits(&s, a, b), vec![1, 2], "只收己方活体，id 升序");
    // 对角乱序（b 在左上）同结果
    assert_eq!(marquee_hits(&s, b, a), vec![1, 2]);
}

#[test]
fn marquee_requires_overlap_not_center() {
    // 大体型单位（Ancient）中心在框外、外接方块擦到框边 → 仍命中
    let s = scene_with(Some(0), vec![ent(7, EntityKind::Ancient, 0, 2048, 2048)]);
    let p = screen_of(&s, 7);
    let size = s.entity(7).unwrap().size_px;
    let half = size * 0.5;
    // 框只覆盖单位左边缘一条带（中心在框右侧外）
    let a = [p[0] - half - 5.0, p[1] - 10.0];
    let b = [p[0] - half + 5.0, p[1] + 10.0];
    assert!(half > 5.0, "夹具前提：Ancient 足够大");
    assert_eq!(marquee_hits(&s, a, b), vec![7], "擦边即选（外接方块相交）");
    // 完全不相关的远框不命中
    let far = [p[0] - half - 500.0, p[1] - 500.0];
    let far2 = [p[0] - half - 400.0, p[1] - 400.0];
    assert!(marquee_hits(&s, far, far2).is_empty());
}

#[test]
fn marquee_is_empty_for_spectator() {
    // me 未知（观战）：框选无指挥权，原版观战同样框不动
    let s = scene_with(None, vec![ent(1, EntityKind::Melee, 0, 2000, 2000)]);
    let p = screen_of(&s, 1);
    assert!(marquee_hits(&s, [p[0] - 50.0, p[1] - 50.0], [p[0] + 50.0, p[1] + 50.0]).is_empty());
}

#[test]
fn shift_click_toggles_without_demoting_leader() {
    let mut sel = vec![1u32, 2];
    shift_click(&mut sel, 3);
    assert_eq!(sel, vec![1, 2, 3], "加选追加尾部，领队不动");
    shift_click(&mut sel, 2);
    assert_eq!(sel, vec![1, 3], "再点已选成员 = 移除");
    shift_click(&mut sel, 1);
    assert_eq!(sel, vec![3], "移除领队后下一个顶上");
}

#[test]
fn ctrl_click_only_adds() {
    let mut sel = vec![1u32];
    ctrl_click(&mut sel, 1);
    assert_eq!(sel, vec![1], "重复 Ctrl+点 去重不膨胀");
    ctrl_click(&mut sel, 5);
    assert_eq!(sel, vec![1, 5], "只加不减");
}

#[test]
fn same_kind_collects_own_kind_on_viewport() {
    // 己方两个 Melee + 一个 Hero + 敌方 Melee：双击己方 Melee 只收己方 Melee
    let s = scene_with(
        Some(0),
        vec![
            ent(1, EntityKind::Melee, 0, 2000, 2000),
            ent(2, EntityKind::Melee, 0, 2100, 2000),
            ent(3, EntityKind::Hero, 0, 2050, 2050),
            ent(4, EntityKind::Melee, 1, 2200, 2000),
        ],
    );
    let got = same_kind_on_screen(&s, 1, [1280.0, 720.0]);
    assert_eq!(got, vec![1, 2], "同 kind 己方全收，敌我/异类不入");
    // seed 不在场（已离场）→ 空（不猜同类）
    assert!(same_kind_on_screen(&s, 99, [1280.0, 720.0]).is_empty());
}

#[test]
fn groups_assign_append_and_isolation() {
    let mut g: Groups = Default::default();
    assign_group(&mut g, 0, &[1, 2]);
    assert_eq!(g[0], vec![1, 2]);
    // 空选择建队 = 无操作（不抹既有组）
    assign_group(&mut g, 0, &[]);
    assert_eq!(g[0], vec![1, 2]);
    // Shift+Ctrl 加队去重并入
    append_group(&mut g, 0, &[2, 3]);
    assert_eq!(g[0], vec![1, 2, 3]);
    // 组间隔离
    assign_group(&mut g, 9, &[7]);
    assert_eq!(g[9], vec![7]);
    assert_eq!(g[1].len(), 0);
}

#[test]
fn command_units_filters_ownership_and_falls_back_to_hero() {
    // selection 混敌我：只保留 mine 里的
    let got = command_units(&[1, 2, 3], &[2, 3], Some(9));
    assert_eq!(got, vec![2, 3]);
    // 全非己方（选中敌方看血量）→ 退到 hero（单选时代语义）
    let got = command_units(&[5, 6], &[2], Some(9));
    assert_eq!(got, vec![9]);
    // 空选择 → hero；观战（无 hero）→ 空
    assert_eq!(command_units(&[], &[2], Some(9)), vec![9]);
    assert!(command_units(&[], &[], None).is_empty());
    assert!(command_units(&[5], &[], None).is_empty());
}

#[test]
fn cast_leader_picks_first_owned_else_hero() {
    // 混选：首个**己方**成员是领队（敌方排在首位也跳过）
    assert_eq!(cast_leader(&[5, 2, 3], &[2, 3], Some(9)), Some(2));
    // 己方在前：直接首领
    assert_eq!(cast_leader(&[1, 2], &[1, 2], Some(9)), Some(1));
    // 全敌 → hero；空选 → hero；观战（全空）→ None
    assert_eq!(cast_leader(&[5], &[2], Some(9)), Some(9));
    assert_eq!(cast_leader(&[], &[2], Some(9)), Some(9));
    assert_eq!(cast_leader(&[5], &[], None), None);
}

#[test]
fn cycle_subgroup_wraps_by_kind_first_seen_order() {
    use w3proto::EntityKind as K;
    // kind 映射：Hero=1、Melee=2、Ancient=3；99 不在场
    let kinds = |id: u32| match id {
        1..=9 => Some(match id {
            1..=3 => 1,
            4 | 5 => 2,
            _ => 3,
        }),
        _ => None,
    };
    let _ = K::Hero; // 防 unused（判据走 u8 表）
                     // 选择集合 [hero, melee, ancient, ...]：首现序 Hero→Melee→Ancient
    let sel = vec![1u32, 4, 6];
    // 领队 Hero(1) → 下一组 = Melee [4]
    assert_eq!(cycle_subgroup(&sel, kinds), Some(vec![4]));
    // 从 Melee 出发 → Ancient [6]
    assert_eq!(cycle_subgroup(&[4u32, 6], kinds), Some(vec![6]));
    // 从 Ancient 出发 → wrap 回 Hero 组 [1]
    assert_eq!(cycle_subgroup(&[6u32, 1], kinds), Some(vec![1]));
    // 组内保持选择集合原序
    assert_eq!(cycle_subgroup(&[2u32, 4, 5], kinds), Some(vec![4, 5]));
    // <2 组 = None（纯英雄队/空选）
    assert_eq!(cycle_subgroup(&[1u32, 3], kinds), None);
    assert_eq!(cycle_subgroup(&[], kinds), None);
    // 领队不在场（视野外）→ None（无 cur 组可定位）
    assert_eq!(cycle_subgroup(&[99u32, 1, 4], kinds), None);
}
