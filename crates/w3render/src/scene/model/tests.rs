//! `scene::model` 的单测：序列挑选 / 时刻推算 / 朝向换算 / 逐实体记账。
//!
//! 合成序列表就够——这里测的是「名字怎么匹配、时间怎么走」，与几何无关。
//! 真模型上的验证在 `w3cli` 的 3D 出图（`render --3d`）。

use super::*;
use w3assets::mdx::sequences::Extent;
use w3proto::{EntityState, FACING_KEEP, TICK_RATE_HZ};

/// 一条序列（`Extent` 对匹配无意义，填零）
fn seq(name: &str, start: u32, end: u32) -> Sequence {
    Sequence {
        name: name.to_string(),
        start,
        end,
        move_speed: 0.0,
        flags: 0,
        rarity: 0.0,
        sync_point: 0,
        extent: Extent {
            min: [0.0; 3],
            max: [0.0; 3],
            radius: 0.0,
        },
    }
}

/// 只带序列表的 `Mdx`（其余 chunk 空）
fn mdx_of(sequences: Vec<Sequence>) -> Mdx {
    Mdx {
        version: 800,
        header_offset: 0,
        chunks: Vec::new(),
        sequences,
        textures: Vec::new(),
        global_sequences: Vec::new(),
        pivots: Vec::new(),
        nodes: Vec::new(),
        geosets: Vec::new(),
        geoset_anims: Vec::new(),
        materials: Vec::new(),
        particles: Vec::new(),
        ribbons: Vec::new(),
        events: Vec::new(),
        texture_anims: Vec::new(),
        trailing: 0,
    }
}

/// 战场上的一个单位
fn ent(id: EntityId, action: ActionCode, facing: u8) -> EntityState {
    EntityState {
        id,
        kind: EntityKind::Melee,
        team: 0,
        x: 0,
        y: 0,
        hp: 100,
        max_hp: 100,
        mana: 0,
        max_mana: 0,
        ghost: false,
        illusion: false,
        action,
        facing,
    }
}

fn bank_with(sequences: Vec<Sequence>) -> Bank {
    let mut b = Bank::default();
    b.insert(EntityKind::Melee, 0, mdx_of(sequences), Vec::new());
    b
}

fn view_of(tick: u32, entities: Vec<EntityState>) -> ClientView {
    let mut v = ClientView::new();
    v.tick = tick;
    for e in entities {
        v.entities.insert(e.id, e);
    }
    v
}

#[test]
fn exact_name_beats_numbered_variant() {
    let s = [
        seq("Stand - 2", 0, 500),
        seq("Stand", 500, 1500),
        seq("Walk", 1500, 2200),
    ];
    let p = pick_in(&s, Act::Stand).unwrap();
    assert_eq!(p.index, 1, "有精确的 Stand 就不该用 Stand - 2");
    assert_eq!((p.start, p.duration), (500, 1000));
    assert!(p.looping, "站立是循环的");
}

#[test]
fn numbered_variants_are_reached_by_prefix() {
    // 真语料里 `Attack - 1` 这种写法很常见；只有它时也必须能打
    let s = [seq("Attack - 1", 0, 700), seq("Stand", 700, 1700)];
    let p = pick_in(&s, Act::Attack).unwrap();
    assert_eq!(p.index, 0);
    assert_eq!(p.duration, 700);
    assert!(!p.looping, "攻击是一次动作，停在收势帧");
}

#[test]
fn cast_falls_back_to_stand_when_model_has_no_spell() {
    // 战3 的施法序列叫 Spell / Spell Throw，不叫 Cast。没有就是没有——
    // 播站立比播"上一个动作的残留"诚实
    let s = [seq("Stand", 0, 1000)];
    let p = pick_in(&s, Act::Cast).unwrap();
    assert_eq!(p.index, 0);
    assert!(p.looping, "退化到站立后应按站立的方式循环");
}

#[test]
fn empty_sequence_table_yields_nothing() {
    assert!(pick_in(&[], Act::Walk).is_none());
}

#[test]
fn looping_wraps_and_single_shot_clamps() {
    let walk = SeqPick {
        index: 0,
        start: 1500,
        duration: 700,
        looping: true,
    };
    assert_eq!(walk.time_at(0), 1500.0);
    assert_eq!(walk.time_at(699), 2199.0);
    assert_eq!(walk.time_at(700), 1500.0, "循环要绕回来");
    assert_eq!(walk.time_at(1450), 1500.0 + 50.0);

    let attack = SeqPick {
        index: 1,
        start: 0,
        duration: 700,
        looping: false,
    };
    assert_eq!(
        attack.time_at(5000),
        700.0,
        "一次性动作钳在末帧，不能跳回起点"
    );
}

#[test]
fn zero_duration_does_not_divide_by_zero() {
    let p = SeqPick {
        index: 0,
        start: 42,
        duration: 0,
        looping: true,
    };
    assert_eq!(p.time_at(999), 42.0);
}

#[test]
fn facing_buckets_turn_into_yaw_and_keep_is_not_a_direction() {
    assert_eq!(yaw_of(0), Some(0.0));
    assert!((yaw_of(4).unwrap() - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    assert!((yaw_of(8).unwrap() - std::f32::consts::PI).abs() < 1e-6);
    assert_eq!(yaw_of(FACING_KEEP), None, "哨兵不是'朝东'");
    // 溢出桶按 16 取模，不 panic 也不指到歪处
    assert_eq!(yaw_of(20), yaw_of(4));
}

#[test]
fn action_change_restarts_the_clock() {
    let bank = bank_with(vec![seq("Stand", 0, 1000), seq("Walk", 1000, 1700)]);
    let mut a = Animator::new();

    // tick 0..10 站着：动作起点不会被推着走
    for tick in [0u32, 5, 10] {
        let v = view_of(tick, vec![ent(1, ActionCode::Stand, 0)]);
        a.update(&v, &bank);
    }
    let v = view_of(10, vec![ent(1, ActionCode::Stand, 0)]);
    let u = a.units(&v, &bank, &terrain());
    assert_eq!(u.len(), 1);
    // tick 0 起就在站，到 tick 10 走了 10 拍 = 500ms（循环不会因为"没换动作"而重置）
    assert_eq!(u[0].time, Some(500.0));

    // tick 11 切成 Walk：起点重置 → 采样回到 walk 区间首帧
    let v = view_of(11, vec![ent(1, ActionCode::Walk, 0)]);
    a.update(&v, &bank);
    let u = a.units(&v, &bank, &terrain());
    assert_eq!(u[0].act, Act::Walk);
    assert_eq!(u[0].time, Some(1000.0), "切动作当帧就该在新区间第一帧");
}

#[test]
fn walk_advances_fifty_ms_per_tick() {
    let bank = bank_with(vec![seq("Walk", 1000, 1700)]);
    let mut a = Animator::new();
    let v0 = view_of(0, vec![ent(1, ActionCode::Walk, 0)]);
    a.update(&v0, &bank);
    let v3 = view_of(3, vec![ent(1, ActionCode::Walk, 0)]);
    a.update(&v3, &bank);
    let u = a.units(&v3, &bank, &terrain());
    assert_eq!(u[0].time, Some(1000.0 + 3.0 * TICK_MS as f32));
    assert_eq!(TICK_MS, 1000 / TICK_RATE_HZ);
}

#[test]
fn facing_sentinel_keeps_the_last_direction() {
    let bank = bank_with(vec![seq("Stand", 0, 1000)]);
    let mut a = Animator::new();

    let v = view_of(1, vec![ent(1, ActionCode::Stand, 4)]);
    a.update(&v, &bank);
    let yaw = a.units(&v, &bank, &terrain())[0].place.yaw;
    assert!((yaw - std::f32::consts::FRAC_PI_2).abs() < 1e-6);

    // 静止下来的那一帧服务器发保持哨兵：别把单位拧回正东
    let v = view_of(2, vec![ent(1, ActionCode::Stand, FACING_KEEP)]);
    a.update(&v, &bank);
    let yaw = a.units(&v, &bank, &terrain())[0].place.yaw;
    assert!(
        (yaw - std::f32::consts::FRAC_PI_2).abs() < 1e-6,
        "朝向被重置成 {yaw}"
    );
}

#[test]
fn entities_without_a_model_are_skipped() {
    let bank = bank_with(vec![seq("Stand", 0, 1000)]);
    let mut a = Animator::new();
    let mut hero = ent(2, ActionCode::Stand, 0);
    hero.kind = EntityKind::Hero; // 库里没有英雄模型
    let v = view_of(1, vec![ent(1, ActionCode::Stand, 0), hero]);
    a.update(&v, &bank);
    let u = a.units(&v, &bank, &terrain());
    assert_eq!(u.len(), 1, "没有模型的实体交给调用方退回色块");
    assert_eq!(u[0].id, 1);
}

#[test]
fn tracks_are_dropped_when_entities_leave_the_view() {
    let bank = bank_with(vec![seq("Stand", 0, 1000)]);
    let mut a = Animator::new();
    a.update(
        &view_of(
            1,
            vec![ent(1, ActionCode::Stand, 0), ent(2, ActionCode::Stand, 0)],
        ),
        &bank,
    );
    assert_eq!(a.tracks(), 2);
    a.update(&view_of(2, vec![ent(1, ActionCode::Stand, 0)]), &bank);
    assert_eq!(a.tracks(), 1, "离开视野的实体不该把这张表越攒越长");
}

/// 2×2 格点、高度 0/8/16/24 的地形（世界 128×128）
fn terrain() -> Terrain {
    use w3formats::w3e::TilePoint;
    let cell = |h: i16| TilePoint {
        ground_height: 0x2000 + h,
        water_raw: 0,
        texture_flags: 0,
        variations: 0,
        // 层 2 = 零层基准（三源定案 (layer−2)×128）——绝对值从 0 起
        layer_cliff: 2,
    };
    Terrain {
        format_version: 11,
        base_tileset: b'L',
        custom_tileset: false,
        ground_tilesets: vec![*b"Ldrt"],
        cliff_tilesets: vec![],
        width: 2,
        height: 2,
        offset_left: 0.0,
        offset_bottom: 0.0,
        cells: vec![cell(0), cell(256), cell(512), cell(768)],
    }
}

#[test]
fn unit_stands_on_interpolated_ground() {
    // ground_height 的 1/4 是世界单位（三源定案口径）：+256 raw = +64
    let t = terrain();
    assert_eq!(ground_z(&t, 0.0, 0.0), 0.0);
    assert!(
        (ground_z(&t, 64.0, 0.0) - 32.0).abs() < 1e-4,
        "东边半格 = 两角均值"
    );
    assert!(
        (ground_z(&t, 128.0, 128.0) - 192.0).abs() < 1e-4,
        "东南角 = 最高格点"
    );

    let bank = bank_with(vec![seq("Stand", 0, 1000)]);
    let mut a = Animator::new();
    let mut e = ent(1, ActionCode::Stand, 0);
    (e.x, e.y) = (64, 64);
    let v = view_of(1, vec![e]);
    a.update(&v, &bank);
    let z = a.units(&v, &bank, &t)[0].place.at[2];
    assert!((z - 96.0).abs() < 1e-4, "网格中心应是四面平均，实测 {z}");
}

#[test]
fn bank_reports_which_kinds_have_no_model() {
    let mut b = Bank::default();
    assert!(b.is_empty());
    b.mark_missing(EntityKind::Hero, 1);
    b.mark_missing(EntityKind::Hero, 1);
    assert_eq!(b.missing(), &[(EntityKind::Hero, 1)], "同一档只记一次");
    assert!(b.get(EntityKind::Hero, 1).is_none());
}

/// R3.3 取型解析：rawcode 命中优先于 (kind,team) 档；缺席/0/未装载落兜底
#[test]
fn resolve_prefers_rawcode_layer_over_kind_fallback() {
    let mut b = Bank::default();
    b.insert(
        EntityKind::Hero,
        0,
        mdx_of(vec![seq("Stand", 0, 800)]),
        Vec::new(),
    );
    let mk_typed = |name: &str| mdx_of(vec![seq(name, 0, 800)]);
    let hamg = u32::from_be_bytes(*b"Hamg");
    b.insert_typed(hamg, 0, mk_typed("Stand - Hero"), Vec::new());

    // 命中：rawcode 档胜出（序列名可区分——units 走的是同一条 resolve）
    let m = b.resolve(Some(hamg), EntityKind::Hero, 0).unwrap();
    assert_eq!(m.mdx.sequences[0].name, "Stand - Hero");
    // 缺席/0：落 (kind,team) 兜底（131 前的行为逐位不变）
    let m = b.resolve(None, EntityKind::Hero, 0).unwrap();
    assert_eq!(m.mdx.sequences[0].name, "Stand");
    let m = b.resolve(Some(0), EntityKind::Hero, 0).unwrap();
    assert_eq!(m.mdx.sequences[0].name, "Stand");
    // 未装载的 rawcode：也落兜底（惰性装载没跟上的帧不丢单位）
    let m = b.resolve(Some(0xdead_beef), EntityKind::Hero, 0).unwrap();
    assert_eq!(m.mdx.sequences[0].name, "Stand");
    // 队伍维度：typed 只入了队 0，队 1 落兜底（队伍色按队解的语义）
    assert!(b.resolve(Some(hamg), EntityKind::Hero, 1).is_none());

    // has_typed 查重（惰性装载的"不再装"闸）：命中队 0/队 1/缺档三种
    assert!(b.has_typed(hamg));
    b.insert_typed(hamg, 1, mk_typed("Stand - Hero B"), Vec::new());
    assert!(b.has_typed(hamg));
    b.mark_missing_typed(0x1234_5678);
    assert!(b.has_typed(0x1234_5678), "缺档也算已知——不再重试");
    assert!(!b.has_typed(0x9999_9999));
}

/// Animator 端到端吃 rawcode：同一帧两个同 kind 英雄走两个模型
#[test]
fn animator_draws_per_entity_models_via_rawcode() {
    let mut b = Bank::default();
    b.insert(
        EntityKind::Hero,
        0,
        mdx_of(vec![seq("Stand", 0, 800)]),
        Vec::new(),
    );
    // ent() 夹具是 Melee kind——无 rawcode 的对照单位走 Melee 兜底档
    b.insert(
        EntityKind::Melee,
        0,
        mdx_of(vec![seq("Stand", 0, 800)]),
        Vec::new(),
    );
    let mk = |name: &str| mdx_of(vec![seq(name, 0, 800)]);
    let (hamg, hmkg) = (u32::from_be_bytes(*b"Hamg"), u32::from_be_bytes(*b"Hmkg"));
    b.insert_typed(hamg, 0, mk("Stand - A"), Vec::new());
    b.insert_typed(hmkg, 0, mk("Stand - B"), Vec::new());

    let mut v = view_of(
        1,
        vec![ent(7, ActionCode::Stand, 0), ent(8, ActionCode::Stand, 0)],
    );
    v.rawcodes.insert(7, hamg);
    v.rawcodes.insert(8, hmkg);

    let mut an = Animator::new();
    an.update(&v, &b);
    let draws = an.units(&v, &b, &terrain());
    let names: Vec<&str> = draws
        .iter()
        .map(|d| d.mdx.sequences[0].name.as_str())
        .collect();
    assert!(
        names.contains(&"Stand - A") && names.contains(&"Stand - B"),
        "两个英雄各用各的模型：{names:?}"
    );
    // 无 rawcode 的实体（合成局）不受影响，走兜底档
    let v2 = view_of(1, vec![ent(9, ActionCode::Stand, 0)]);
    an.update(&v2, &b);
    let draws = an.units(&v2, &b, &terrain());
    assert_eq!(draws[0].mdx.sequences[0].name, "Stand");
}
