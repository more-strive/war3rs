//! 场景推导回归（原 scene.rs 内嵌测试随 §4.1 拆分迁出，行为零变化）。

use super::renderer::FLOAT_LIFE;
use super::*;
use crate::color::{SELF_OUTLINE, TEAM_COLORS};
use crate::terrain::BakeOptions;
use w3formats::w3e::Terrain;
use w3proto::{ClientView, EntityState, GameEvent, ServerMsg, Snapshot};

fn terrain() -> Terrain {
    use w3formats::w3e::TilePoint;
    let n = 33usize; // 32 地块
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

fn opts() -> BakeOptions {
    BakeOptions {
        px_per_tile: 2,
        shading: false,
    }
}

fn ent(id: u32, kind: EntityKind, team: u8, x: i16, y: i16, hp: u32) -> EntityState {
    EntityState {
        id,
        kind,
        team,
        x,
        y,
        hp,
        max_hp: 100,
        mana: 0,
        max_mana: 0,
        ghost: false,
        illusion: false,
        action: Default::default(),
        facing: 255,
    }
}

fn view_with(tick: u32, ents: Vec<EntityState>, events: Vec<GameEvent>) -> ClientView {
    let mut v = ClientView::new();
    v.apply(&w3proto::ServerMsg::Snapshot(Snapshot {
        tick,
        entities: ents,
        events,
    }));
    v
}

fn renderer() -> Renderer {
    let t = terrain();
    let mut r = Renderer::new(&t, [1280.0, 720.0], opts());
    // 视野缩到 2048 世界单位宽，便于测剔除
    r.camera = Camera::new([2048.0, 2048.0], 0.625);
    r
}

/// 幻象位传导（切片④）：视图 illusion=true → scene 实体带位（渲染
/// alpha 消费依据）；且**可点选**（与 ghost 不同——镜像是真单位）
#[test]
fn illusion_flag_flows_to_scene_and_stays_clickable() {
    let mut r = renderer();
    let mut ill = ent(9, EntityKind::Hero, 1, 2048, 2048, 100);
    ill.illusion = true;
    let mut ghost_ent = ent(11, EntityKind::Ancient, 0, 2000, 2100, 100);
    ghost_ent.ghost = true;
    let v = view_with(10, vec![ill, ghost_ent], vec![]);
    let s = r.update(&v, 0.0);
    assert!(s.entity(9).unwrap().illusion, "幻象位须进 scene");
    assert!(!s.entity(9).unwrap().ghost);
    assert!(s.entity(11).unwrap().ghost, "对照：残影位独立");
    // 点选：幻象可点（真单位）；残影不可点（记忆）——正交语义的行为锁
    let p_ill = s
        .pick(s.entity(9).unwrap().screen)
        .expect("幻象可点选/可下达攻击");
    assert_eq!(p_ill, 9);
    assert!(
        s.pick(s.entity(11).unwrap().screen).is_none(),
        "残影不可点（既有语义不回归）"
    );
}

#[test]
fn scene_contains_visible_entities_sorted_by_id() {
    let mut r = renderer();
    let v = view_with(
        10,
        vec![
            ent(7, EntityKind::Melee, 1, 2048, 2048, 100),
            ent(3, EntityKind::Hero, 0, 2100, 2000, 50),
            ent(5, EntityKind::Ancient, 0, 2000, 2100, 100),
        ],
        vec![],
    );
    let s = r.update(&v, 0.0);
    let ids: Vec<_> = s.entities.iter().map(|e| e.id).collect();
    assert_eq!(ids, vec![3, 5, 7], "按 id 升序，出图才可复现");
}

#[test]
fn offscreen_entities_are_culled_but_counted() {
    let mut r = renderer();
    let v = view_with(
        10,
        vec![
            ent(1, EntityKind::Hero, 0, 2048, 2048, 100),
            ent(2, EntityKind::Hero, 1, 4000, 4000, 100), // 视野外
        ],
        vec![],
    );
    let s = r.update(&v, 0.0);
    assert_eq!(s.entities.len(), 1);
    assert_eq!(s.culled, 1);
    assert!(s.entity(2).is_none());
}

#[test]
fn self_hero_gets_gold_outline() {
    let mut r = renderer();
    r.hero = Some(3);
    r.follow_hero = false;
    let v = view_with(
        10,
        vec![
            ent(3, EntityKind::Hero, 0, 2048, 2048, 100),
            ent(4, EntityKind::Hero, 0, 2100, 2050, 100),
        ],
        vec![],
    );
    let s = r.update(&v, 0.0);
    assert_eq!(s.entity(3).unwrap().outline, Some(SELF_OUTLINE));
    assert!(s.entity(4).unwrap().outline.is_none());
    assert!(s.entity(3).unwrap().is_self);
}

#[test]
fn hp_fraction_is_clamped() {
    let mut r = renderer();
    let mut over = ent(1, EntityKind::Melee, 0, 2048, 2048, 500);
    over.max_hp = 100;
    let mut zero = ent(2, EntityKind::Melee, 0, 2050, 2048, 0);
    zero.max_hp = 0; // 除零保护
    let s = r.update(&view_with(10, vec![over, zero], vec![]), 0.0);
    assert_eq!(s.entity(1).unwrap().hp_frac, 1.0);
    assert_eq!(s.entity(2).unwrap().hp_frac, 0.0);
}

#[test]
fn damage_event_spawns_float_and_flash() {
    let mut r = renderer();
    let v = view_with(
        10,
        vec![ent(1, EntityKind::Hero, 0, 2048, 2048, 100)],
        vec![GameEvent::Damage {
            source: 0,
            target: 1,
            amount: 37,
        }],
    );
    let s = r.update(&v, 0.0);
    assert_eq!(s.floats.len(), 1);
    assert_eq!(s.floats[0].text, "-37");
    assert!(s.entity(1).unwrap().flash > 0.9);
}

#[test]
fn repeated_frames_of_same_tick_do_not_duplicate_floats() {
    // 关键帧重发时事件会被再送一遍，飘字不能叠两遍
    let mut r = renderer();
    let v = view_with(
        10,
        vec![ent(1, EntityKind::Hero, 0, 2048, 2048, 100)],
        vec![GameEvent::Damage {
            source: 0,
            target: 1,
            amount: 10,
        }],
    );
    r.update(&v, 0.0);
    r.update(&v, 0.0);
    r.update(&v, 0.0);
    let s = r.update(&v, 0.0);
    assert_eq!(s.floats.len(), 1, "同一 tick 只该有一条飘字");
}

#[test]
fn floats_rise_and_expire() {
    let mut r = renderer();
    let v = view_with(
        10,
        vec![ent(1, EntityKind::Hero, 0, 2048, 2048, 100)],
        vec![GameEvent::Damage {
            source: 0,
            target: 1,
            amount: 5,
        }],
    );
    let first = r.update(&v, 0.0);
    let y0 = first.floats[0].screen[1];
    let mid = r.tick_effects(&v, FLOAT_LIFE * 0.5);
    assert_eq!(mid.floats.len(), 1);
    assert!(mid.floats[0].screen[1] < y0, "飘字应向上（屏幕 y 减小）");
    let gone = r.tick_effects(&v, FLOAT_LIFE);
    assert!(gone.floats.is_empty(), "超时应消散");
}

#[test]
fn camera_follows_hero_over_frames() {
    let mut r = renderer();
    r.hero = Some(1);
    let start = r.camera.center;
    let v = view_with(
        10,
        vec![ent(1, EntityKind::Hero, 0, 3000, 3000, 100)],
        vec![],
    );
    for _ in 0..120 {
        r.update(&v, 1.0 / 60.0);
    }
    assert!((r.camera.center[0] - start[0]).abs() > 10.0, "相机应当移动");
    // 逐帧收敛到英雄附近（受视野夹取影响，允许半个视野的偏差）
    assert!((r.camera.center[0] - 3000.0).abs() < 400.0);
}

#[test]
fn dead_hero_does_not_teleport_camera_to_map_center() {
    let mut r = renderer();
    r.hero = Some(1);
    r.snap_to([1000.0, 1000.0]);
    let before = r.camera.center;
    // 英雄不在快照里（阵亡被清理）：镜头应原地不动
    let v = view_with(11, vec![], vec![]);
    for _ in 0..30 {
        r.update(&v, 1.0 / 60.0);
    }
    assert_eq!(r.camera.center, before);
}

#[test]
fn pick_window_camera_anchors_near_tavern_not_midpoint() {
    // S2 选人期锚 v2（220 冒烟回归锁）：hero=None → 锚在距英雄店最近的
    // 己单位。DotA 座位 9 实证形态：西北 2 酒馆代理 + 东侧信使横跨全图
    // ——质心落两簇中点的无人区（旧版实病），v2 必须落到酒馆旁的代理
    let mut r = renderer();
    let mut v = view_with(
        10,
        vec![
            ent(5, EntityKind::Script, 0, 300, 3000, 100), // 酒馆代理（近店）
            ent(6, EntityKind::Script, 0, 400, 3100, 100), // 酒馆代理（近店）
            ent(7, EntityKind::Script, 0, 3800, 500, 100), // 信使（远簇）
            ent(30, EntityKind::Ancient, 2, 350, 3100, 100), // 酒馆
        ],
        vec![],
    );
    v.units = vec![5, 6, 7];
    v.shops.insert(
        30,
        vec![w3proto::ShopEntry {
            item: i32::from_be_bytes(*b"E00A"),
            price: 250,
            stock: 1,
            max: 1,
            name: "Anti-Mage".into(),
        }],
    );
    for _ in 0..120 {
        r.update(&v, 1.0 / 60.0);
    }
    // 收敛到近店代理簇：x=350 低于视野钳制下限（1024 = 2048 视野宽的
    // 半宽），镜头贴左缘（视窗仍覆盖代理簇）；y 直达代理带。质心
    // (1500,2200) 与信使 (3800,500) 都不是目标
    assert_eq!(
        r.camera.center[0], 1024.0,
        "镜头应贴左缘钳制（实到 {:?}）",
        r.camera.center
    );
    assert!(
        (r.camera.center[1] - 3050.0).abs() < 300.0,
        "镜头应收敛到酒馆旁代理 y（实到 {:?}）",
        r.camera.center
    );
}

#[test]
fn item_only_shops_do_not_anchor() {
    // 物品店（条目无 name——218 起物品面空串）不构成选人锚：镜头原地。
    // 锚语义 = 「去能选英雄的地方」，不是「去任意商店」
    let mut r = renderer();
    let before = r.camera.center;
    let mut v = view_with(
        10,
        vec![
            ent(5, EntityKind::Script, 0, 3000, 3000, 100),
            ent(30, EntityKind::Ancient, 2, 3100, 3100, 100),
        ],
        vec![],
    );
    v.units = vec![5];
    v.shops.insert(
        30,
        vec![w3proto::ShopEntry {
            item: i32::from_be_bytes(*b"cklg"),
            price: 90,
            stock: 2,
            max: 4,
            name: String::new(),
        }],
    );
    for _ in 0..60 {
        r.update(&v, 1.0 / 60.0);
    }
    assert_eq!(r.camera.center, before, "无英雄店不该给锚");
}

#[test]
fn no_units_no_hero_camera_stays_put() {
    // 无英雄且 PlayerUnits 空（未到/观察位）：镜头原地——不飞地图中心
    let mut r = renderer();
    let before = r.camera.center;
    let v = view_with(
        10,
        vec![ent(9, EntityKind::Script, 0, 3000, 3000, 100)],
        vec![],
    );
    for _ in 0..60 {
        r.update(&v, 1.0 / 60.0);
    }
    assert_eq!(r.camera.center, before);
}

#[test]
fn absent_hero_camera_ignores_units_anchor() {
    // 英雄已认领但离场（迷雾/阵亡）：不切锚到选人代理——离场纪律保持
    let mut r = renderer();
    r.hero = Some(1);
    r.snap_to([1000.0, 1000.0]);
    let before = r.camera.center;
    let mut v = view_with(
        11,
        vec![
            ent(5, EntityKind::Script, 0, 3000, 3000, 100),
            ent(30, EntityKind::Ancient, 2, 3100, 3100, 100),
        ],
        vec![],
    );
    v.units = vec![5];
    v.shops.insert(
        30,
        vec![w3proto::ShopEntry {
            item: i32::from_be_bytes(*b"E00A"),
            price: 250,
            stock: 1,
            max: 1,
            name: "Anti-Mage".into(),
        }],
    );
    for _ in 0..60 {
        r.update(&v, 1.0 / 60.0);
    }
    assert_eq!(r.camera.center, before, "英雄离场镜头应原地不动");
}

#[test]
fn shop_entities_render_bigger_with_bronze_outline() {
    // 223 余量①：商店实体（view.shops 含 id）体积 ×1.8 + 青铜描边
    // ——选人期玩家能认出「哪栋可点」；体积进 pick 半径，点击同涨
    let mut r = renderer();
    let mut v = view_with(
        10,
        vec![
            ent(5, EntityKind::Script, 2, 2000, 2000, 100), // 店
            ent(6, EntityKind::Script, 2, 2400, 2000, 100), // 同类同队非店对照
        ],
        vec![],
    );
    v.shops.insert(
        5,
        vec![w3proto::ShopEntry {
            item: i32::from_be_bytes(*b"E00A"),
            price: 250,
            stock: 1,
            max: 1,
            name: "Anti-Mage".into(),
        }],
    );
    let s = r.update(&v, 0.0);
    let shop = s.entity(5).expect("店应在场景");
    let unit = s.entity(6).expect("对照单位应在场景");
    assert_eq!(
        shop.outline,
        Some(crate::color::SHOP_OUTLINE),
        "店应带青铜描边"
    );
    assert_eq!(unit.outline, None, "非店无描边");
    assert_eq!(shop.fill, crate::color::SHOP_FILL, "店画结构色不画队伍色");
    // 对照单位 team=2（中立）渲染钳到最后一档队伍色
    assert_eq!(
        unit.fill,
        crate::color::TEAM_COLORS[crate::color::TEAM_COLORS.len() - 1],
        "单位保持队伍色"
    );
    assert!(
        shop.size_px > unit.size_px * 1.5,
        "店体积应显著大于同款单位（{:.0} vs {:.0}）",
        shop.size_px,
        unit.size_px
    );
}

#[test]
fn panel_claims_hero_when_handshake_had_none() {
    // S2 购后英雄自推：握手 hero=None（酒馆选人链）→ 面板到即认领面板
    // 主并开局选中（与握手英雄同款体验）
    let mut r = renderer();
    assert_eq!(r.hero, None);
    let mut v = view_with(
        10,
        vec![ent(7, EntityKind::Hero, 0, 1000, 1000, 100)],
        vec![],
    );
    v.apply(&w3proto::ServerMsg::HeroPanel(w3proto::HeroPanel {
        hero: 7,
        skill_points: 1,
        abilities: vec![],
        items: vec![],
        stats: (18, 24, 15),
        mana_costs: vec![],
        // 尾追四件（333 数据半边）默认档
        ..Default::default()
    }));
    let s = r.update(&v, 0.0);
    assert_eq!(r.hero, Some(7), "面板主即自推英雄");
    assert_eq!(r.selection, vec![7], "认领即开局选中");
    assert_eq!(s.hero, Some(7), "场景携带自推英雄");
    // 认领不回退：面板消失（死亡期无下行）不清空 hero
    let v2 = view_with(
        11,
        vec![ent(7, EntityKind::Hero, 0, 1200, 1200, 100)],
        vec![],
    );
    r.update(&v2, 0.0);
    assert_eq!(r.hero, Some(7));
}

#[test]
fn game_over_flag_reaches_scene() {
    let mut r = renderer();
    let mut v = view_with(10, vec![], vec![]);
    v.apply(&w3proto::ServerMsg::GameOver { winner: 1 });
    let s = r.update(&v, 0.0);
    assert_eq!(s.game_over, Some(1));
}

#[test]
fn sprite_size_scales_with_zoom() {
    let mut r = renderer();
    r.follow_hero = false;
    let v = view_with(
        10,
        vec![ent(1, EntityKind::Hero, 0, 2048, 2048, 100)],
        vec![],
    );
    let a = r.update(&v, 0.0).entity(1).unwrap().size_px;
    r.camera.scale *= 2.0;
    let b = r.update(&v, 0.0).entity(1).unwrap().size_px;
    assert!((b - a * 2.0).abs() < 1e-3, "{a} → {b}");
}

#[test]
fn ghosts_are_dimmed_unflashing_and_unpickable() {
    let mut r = renderer();
    let mut foe = ent(5, EntityKind::Ancient, 1, 2400, 2048, 100);
    foe.ghost = true;
    let v = view_with(
        10,
        vec![ent(3, EntityKind::Hero, 0, 2048, 2048, 100), foe],
        vec![],
    );
    let s = r.update(&v, 0.0);
    let ghost = s.entity(5).unwrap();
    assert!(ghost.ghost);
    // 压向石灰色：残影的填充色必须与实况阵营色不同
    assert_ne!(ghost.fill, TEAM_COLORS[1]);
    // 闪烁表里就算有它也显示不出：残影不参与"此刻"的任何动画
    r.flash.insert(5, 1.0);
    let s = r.update(&v, 0.0);
    assert_eq!(s.entity(5).unwrap().flash, 0.0);
    assert_eq!(s.entity(3).unwrap().flash, 0.0);
    // 点在残影正中也选不中
    assert_eq!(s.pick(ghost.screen), None);
}

#[test]
fn art_table_maps_kinds_to_stable_indices() {
    let mut r = renderer();
    // 乱序塞入，BTreeMap 落位后下标仍按 (kind, team) 有序
    r.set_art(EntityKind::Melee, 1, art_tex(1));
    r.set_art(EntityKind::Ancient, 1, art_tex(2));
    r.set_art(EntityKind::Hero, 0, art_tex(3));
    let v = view_with(
        10,
        vec![
            ent(3, EntityKind::Hero, 0, 2048, 2048, 100),
            ent(5, EntityKind::Melee, 1, 2100, 2100, 100),
            ent(7, EntityKind::Melee, 0, 2000, 2000, 100), // 无美术：英雄方小兵没配图
        ],
        vec![],
    );
    let s = r.update(&v, 0.0);
    // (Ancient,1)=0, (Hero,0)=1, (Melee,1)=2 —— 与塞入顺序无关
    assert_eq!(s.arts.len(), 3);
    assert_eq!(s.entity(3).unwrap().art, Some(1));
    assert_eq!(s.entity(5).unwrap().art, Some(2));
    assert_eq!(s.entity(7).unwrap().art, None, "没配图的单位回退色块");
    // 索引能取回对应贴图（值 = 贴图灰度标号）
    let hero_tex = s.entity(3).unwrap().art.unwrap() as usize;
    assert_eq!(s.arts[hero_tex].rgba[1], 3);
}

/// 2×2 单色贴图，G 通道带标号便于断言
fn art_tex(tag: u8) -> w3formats::blp::Texture {
    w3formats::blp::Texture {
        width: 2,
        height: 2,
        rgba: [255u8, tag, 255, 255].repeat(4),
    }
}

#[test]
fn scene_is_deterministic_for_same_input() {
    let mk = || {
        let mut r = renderer();
        r.hero = Some(1);
        let v = view_with(
            10,
            vec![
                ent(1, EntityKind::Hero, 0, 2048, 2048, 80),
                ent(2, EntityKind::Melee, 1, 2100, 2100, 30),
            ],
            vec![GameEvent::Damage {
                source: 1,
                target: 2,
                amount: 12,
            }],
        );
        r.update(&v, 1.0 / 60.0)
    };
    assert_eq!(mk(), mk());
}

/// 幻象半透明（切片④收尾）：fill alpha ×0.55；ghost 残影压**色**、
/// 幻象压**透明**——正交可叠加（两者同框各施各的）
#[test]
fn illusions_are_translucent_and_orthogonal_to_ghost() {
    let mut r = renderer();
    let mut ill = ent(7, EntityKind::Hero, 0, 2048, 2048, 100);
    ill.illusion = true;
    let mut foe = ent(9, EntityKind::Hero, 1, 2400, 2048, 100);
    foe.illusion = true;
    foe.ghost = true; // 同框：迷雾残影 + 幻象正交
    let plain = ent(3, EntityKind::Hero, 0, 1800, 2048, 100);
    let s = r.update(&view_with(10, vec![ill, foe, plain], vec![]), 0.0);
    let base_a = TEAM_COLORS[0].a as f32;
    let mine = s.entity(7).unwrap();
    assert!(
        (mine.fill.a as f32 - base_a * 0.55).abs() < 1.0,
        "幻象 alpha ×0.55：{} vs {}",
        mine.fill.a,
        base_a
    );
    assert_eq!(mine.fill.r, TEAM_COLORS[0].r, "色不压（ghost 才压色）");
    let ghosted = s.entity(9).unwrap();
    assert_ne!(ghosted.fill, TEAM_COLORS[1], "ghost 仍压色（正交叠加）");
    assert!(ghosted.fill.a != 255, "幻象侧 alpha 缩放仍生效（叠加态）");
    assert_eq!(s.entity(3).unwrap().fill.a, 255, "常实体不透明");
}

/// 地面物品层（G4 交互腿）：ClientView.ground_items → Scene 投影 +
/// ground_item_at 命中面 + 栅格像素证据（物品独立摆放：屏位中心必是
/// 金色方块——压单位层之下但周边空地显形）
#[test]
fn ground_items_project_hit_and_raster() {
    use crate::color::GROUND_ITEM;
    use crate::Raster;
    use w3proto::{GroundItemEntry, GroundItems};
    // 单位在中心，物品独立摆（互不遮挡——像素证据干净）
    let mut v = view_with(
        1,
        vec![ent(1, EntityKind::Hero, 0, 2048, 2048, 600)],
        vec![],
    );
    v.apply(&ServerMsg::GroundItems(GroundItems {
        entries: vec![GroundItemEntry {
            id: 90_017,
            code: i32::from_be_bytes(*b"rde1"),
            x: 1848,
            y: 2048,
        }],
    }));
    let mut r = renderer();
    let scene = r.update(&v, 0.0);
    assert_eq!(scene.ground_items.len(), 1, "地面物品投影进场景");
    let g = &scene.ground_items[0];
    assert_eq!(g.id, 90_017);
    assert_eq!(g.world, [1848.0, 2048.0]);
    // 命中面：屏位 ±(8+3)slop 内点得中，远处不中
    assert!(scene.ground_item_at(g.screen).is_some(), "正中命中");
    assert!(scene
        .ground_item_at([g.screen[0] + 9.0, g.screen[1]])
        .is_some());
    assert!(
        scene
            .ground_item_at([g.screen[0] + 400.0, g.screen[1]])
            .is_none(),
        "远点不命中"
    );
    // 栅格像素证据：物品屏位中心 = 金色（Raster::render 消费同一 Scene
    // ——离线 PNG 与窗口侧同源）
    let img = Raster::render(&scene);
    assert_eq!(
        img.pixel(g.screen[0] as u32, g.screen[1] as u32),
        GROUND_ITEM
    );
}

/// 破坏物可点层（G2 客户端点树腿）：ClientView.destructibles 存活位 →
/// Scene 投影 + `destructible_at` 命中面 + 三条纪律——死者不入表（死树
/// 按空地处理）、视野外不投（DotA 3.6k 棵树不全量投影）、同点多树取最
/// 上层（与 `pick` 同一遮挡序：y 大者更南，同 y 取 id 大者）。
///
/// **不参与光栅化**：本层只为命中/落点服务，2D 出图像素基线零变化
/// （3D 窗的树由 `app/terrain3d` 画）
#[test]
fn destructibles_project_hit_and_skip_dead() {
    use w3proto::{Destructables, DestructibleEntry};
    let mut v = view_with(
        1,
        vec![ent(1, EntityKind::Hero, 0, 2048, 2080, 600)],
        vec![],
    );
    let entry = |id: u32, x: i16, y: i16, alive: bool| DestructibleEntry {
        id,
        kind: i32::from_be_bytes(*b"ATtr"),
        variation: 0,
        x,
        y,
        z: 0,
        hp: 50,
        alive,
    };
    v.apply(&ServerMsg::Destructables(Destructables {
        entries: vec![
            entry(1533, 1948, 2048, true),  // 左：活树
            entry(1534, 2148, 2048, true),  // 右：活树
            entry(1535, 2048, 2048, false), // 死树：不入表
            entry(1536, 9000, 9000, true),  // 视野外：cull 不投
            entry(1537, 2048, 2300, true),  // 同点双树（叠放）
            entry(1538, 2048, 2300, true),
        ],
    }));
    let scene = renderer().update(&v, 0.0);

    let ids: Vec<u32> = scene.destructibles.iter().map(|d| d.id).collect();
    assert_eq!(ids, vec![1533, 1534, 1537, 1538], "存活位/视野内/ id 序");
    assert!(scene
        .destructibles
        .iter()
        .all(|d| d.kind == i32::from_be_bytes(*b"ATtr")));

    // 命中：屏位正中必中；半径 = 体积半(64×0.625/2=20) + slop(3)
    let left = scene.destructibles[0].clone();
    assert_eq!(left.size_px, 64.0 * 0.625, "体积随相机缩放");
    assert_eq!(scene.destructible_at(left.screen).map(|d| d.id), Some(1533));
    assert_eq!(
        scene
            .destructible_at([left.screen[0] + 22.0, left.screen[1]])
            .map(|d| d.id),
        Some(1533),
        "半体积 + slop 内仍命中"
    );
    assert!(
        scene
            .destructible_at([left.screen[0] - 40.0, left.screen[1]])
            .is_none(),
        "半径外不命中"
    );
    // 死树位置 = 空地（中心那棵已倒，左右两棵都够不着）
    assert!(
        scene.destructible_at([640.0, 360.0]).is_none(),
        "死树不可点"
    );

    // 同点叠放：id 大者（后画）在最上层
    let stacked = scene
        .destructibles
        .iter()
        .find(|d| d.id == 1537)
        .unwrap()
        .screen;
    assert_eq!(
        scene.destructible_at(stacked).map(|d| d.id),
        Some(1538),
        "同点多树取最上层"
    );
}
