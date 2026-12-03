//! E-0308 英雄系统 H1–H6 验收测试（对拍 `evidence/summaries/e0308-hero-emu.txt` V1–V6）。

use std::collections::BTreeMap;
use std::path::Path;

use war3::jass::slot_kind;
use war3::mpq::{Archive, CryptTable};
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_runtime::hero::attrs::{
    compute_derived_bonuses, get_hero_agi, get_hero_int, get_hero_str, modify_max_life,
    modify_max_mana, set_hero_agi, set_hero_int, set_hero_str, HeroAttrBonuses, HeroDerivedTargets,
};
use war3::world_runtime::hero::profile::{UnitProfile, FIELD_PROPER_NAMES};
use war3::world_runtime::hero::proper_name::{
    allocate_name, format_proper_name, ordinal_text, read_proper_name, storm_str_cat,
    storm_str_copy, HERO_PROPER_NAME_BUF, PROPER_NAME_DEFAULT,
};
use war3::world_runtime::hero::revive::{
    cache_player_hero_data, revive_hero, PlayerHeroCache, ReviveGateContext, ReviveTraceEvent,
    HERO_EVENT_PLAYER_REVIVE_FINISH, HERO_EVENT_PLAYER_REVIVE_START, HERO_EVENT_UNIT_REVIVE_FINISH,
    HERO_EVENT_UNIT_REVIVE_START,
};
use war3::world_runtime::hero::skills::{
    get_hero_skill_points, get_skill_req_hero_level, select_hero_skill, SkillLearnOutcome,
    HERO_EVENT_PLAYER_SKILL, HERO_EVENT_UNIT_SKILL,
};
use war3::world_runtime::hero::xp::{
    add_hero_xp, get_hero_level, get_hero_xp, get_level_need_xp, set_hero_level, set_hero_xp,
    suspend_hero_xp, unit_strip_hero_level, AddXpOptions, HeroXpTables, MiscGameHeroConstants,
    HERO_EVENT_PLAYER_LEVEL, HERO_EVENT_UNIT_LEVEL,
};
use war3::world_runtime::hero::{
    is_hero_unit_id, HeroAbilitySlot, HeroState, PrimaryAttr, HERO_FLAG_ILLUSION,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn fourcc(s: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*s)
}

#[test]
fn v1_hero_unit_id_and_illusion_gate() {
    // e0308-hero-emu.txt V1 全部 10 组向量
    let cases = [
        (0x4861_6d67_u32, true),  // 'Hamg'
        (0x4161_6161_u32, true),  // 'Aaaa'
        (0x5a7a_7a7a_u32, true),  // 'Zzzz'
        (0x6866_6f6f_u32, false), // 'hfoo'
        (0x4066_6f6f_u32, false), // '@foo'
        (0x5b66_6f6f_u32, false), // '[foo'
        (0x0000_0000_u32, false), // '0000'
        (0x4100_0000_u32, true),  // 'A000'
        (0x5aff_ffff_u32, true),  // 'Zfff'
        (0x6100_0000_u32, false), // 'a000'
    ];
    for (id, expected) in cases {
        assert_eq!(is_hero_unit_id(id), expected, "id=0x{id:08x}");
    }
    assert_eq!(PrimaryAttr::from_slk_str("STR"), PrimaryAttr::Str);
    assert_eq!(PrimaryAttr::from_slk_str("INT"), PrimaryAttr::Int);
    assert_eq!(PrimaryAttr::from_slk_str("AGI"), PrimaryAttr::Agi);
    assert_eq!(PrimaryAttr::from_slk_str("i"), PrimaryAttr::Int);
    assert_eq!(PrimaryAttr::from_slk_str("a"), PrimaryAttr::Agi);
    assert_eq!(PrimaryAttr::from_slk_str("other"), PrimaryAttr::Str);
    assert_eq!(HERO_FLAG_ILLUSION, 0x4000_0000);
}

#[test]
fn v2_xp_tables_default_and_miscgame_corpus() {
    // 1) 默认常量建表（与 War3Patch.mpq Units\MiscGame.txt 一致）
    let tables = HeroXpTables::from_constants(&MiscGameHeroConstants::default());
    assert_eq!(tables.max_hero_level, 10);
    assert_eq!(
        tables.need_hero_xp,
        vec![200, 500, 900, 1400, 2000, 2700, 3500, 4400, 5400, 5400]
    );
    assert_eq!(
        tables.grant_hero_xp,
        vec![100, 120, 160, 220, 300, 400, 500, 600, 700, 800]
    );
    let expected_factor_bits: [u32; 5] = [
        0x3f4c_cccd,
        0x3f33_3334,
        0x3f19_999a,
        0x3f00_0000,
        0x0000_0000,
    ];
    for (i, bits) in expected_factor_bits.iter().enumerate() {
        assert_eq!(
            tables.hero_factor_xp[i].to_bits(),
            *bits,
            "HeroFactorXP[{i}]"
        );
    }
    assert_eq!(tables.max_unit_level, 20);
    assert_eq!(
        tables.grant_normal_xp,
        vec![
            25, 40, 60, 85, 115, 150, 190, 235, 285, 340, 400, 465, 535, 610, 690, 775, 865, 960,
            1060, 1165
        ]
    );

    // AHer_GetLevelNeedXP(k=-1..12)
    let expected_need = [
        (-1, 200),
        (0, 200),
        (1, 200),
        (2, 500),
        (3, 900),
        (4, 1400),
        (5, 2000),
        (6, 2700),
        (7, 3500),
        (8, 4400),
        (9, 5400),
        (10, 5400),
        (11, 5400),
        (12, 5400),
    ];
    for (k, exp) in expected_need {
        assert_eq!(get_level_need_xp(&tables, k), exp, "k={k}");
    }

    // 2) 非整数公式对拍: A=1.25, B=75.5, C=10, base=150, max=8
    let mut custom = MiscGameHeroConstants::default();
    custom.max_hero_level = 8;
    custom.need_hero_xp = vec![150];
    custom.need_hero_xp_formula_a = 1.25;
    custom.need_hero_xp_formula_b = 75.5;
    custom.need_hero_xp_formula_c = 10.0;
    let custom_tables = HeroXpTables::from_constants(&custom);
    assert_eq!(
        custom_tables.need_hero_xp,
        vec![150, 424, 842, 1440, 2263, 3367, 4823, 4823]
    );

    // 3) 真档 War3Patch.mpq Units\MiscGame.txt 解析（若 MPQ 在盘）
    let mpq_path = Path::new(CORPUS).join("War3Patch.mpq");
    if mpq_path.exists() {
        let crypt = CryptTable::new();
        let mut archive = Archive::open(&mpq_path).expect("open War3Patch.mpq");
        let bytes = archive
            .read_file(&crypt, b"Units\\MiscGame.txt")
            .expect("read Units\\MiscGame.txt");
        let text = String::from_utf8_lossy(&bytes);
        let parsed = MiscGameHeroConstants::parse_misc_text(&text, None);
        let parsed_tables = HeroXpTables::from_constants(&parsed);
        assert_eq!(parsed_tables.need_hero_xp, tables.need_hero_xp);
        assert_eq!(parsed_tables.grant_hero_xp, tables.grant_hero_xp);
        assert_eq!(parsed_tables.grant_normal_xp, tables.grant_normal_xp);
        assert_eq!(parsed.hero_ability_level_skip, 2);
        assert_eq!(parsed.str_hit_point_bonus, 25.0);
        assert_eq!(parsed.agi_defense_base, -2.0);
        assert_eq!(parsed.int_mana_bonus, 15.0);

        // war3mapMisc.txt 覆盖测试
        let overridden = MiscGameHeroConstants::parse_misc_text(
            &text,
            Some("[Misc]\nMaxHeroLevel=8\nNeedHeroXP=150\nNeedHeroXPFormulaA=1.25\nNeedHeroXPFormulaB=75.5\nNeedHeroXPFormulaC=10\n"),
        );
        let ov_tables = HeroXpTables::from_constants(&overridden);
        assert_eq!(
            ov_tables.need_hero_xp,
            vec![150, 424, 842, 1440, 2263, 3367, 4823, 4823]
        );
    }
}

#[test]
fn v3_xp_level_suspend_combat_creep_and_strip() {
    let tables = HeroXpTables::from_constants(&MiscGameHeroConstants::default());
    let mut hero = HeroState::new_default(PrimaryAttr::Int, 14, 17, 19, 1.8, 1.0, 3.2);
    hero.ability_slots = [
        HeroAbilitySlot::new(fourcc(b"AHbz"), 3, 1, 0),
        HeroAbilitySlot::new(fourcc(b"AHwe"), 3, 1, 0),
        HeroAbilitySlot::new(fourcc(b"AHab"), 3, 1, 0),
        HeroAbilitySlot::new(fourcc(b"AHmt"), 1, 6, 0),
        HeroAbilitySlot::empty(),
    ];
    hero.skill_points = 1;

    // AddHeroXP 1->10 (+5000 clamp)
    let steps = [
        (100, 1, 100, 1, false),
        (100, 2, 200, 2, true),
        (300, 3, 500, 3, true),
        (400, 4, 900, 4, true),
        (500, 5, 1400, 5, true),
        (600, 6, 2000, 6, true),
        (700, 7, 2700, 7, true),
        (800, 8, 3500, 8, true),
        (900, 9, 4400, 9, true),
        (1000, 10, 5400, 10, true),
        (5000, 10, 5400, 10, false),
    ];
    let learned: BTreeMap<u32, u32> = BTreeMap::new();
    for (add, exp_lv, exp_xp, exp_sp, exp_ev) in steps {
        let out = add_hero_xp(
            &mut hero,
            &tables,
            add as f32,
            AddXpOptions::jass(),
            &learned,
        );
        assert_eq!(get_hero_level(&hero), exp_lv);
        assert_eq!(get_hero_xp(&hero), exp_xp);
        assert_eq!(hero.skill_points, exp_sp);
        assert_eq!(out.leveled_up, exp_ev);
        if exp_ev {
            assert_eq!(
                out.emitted_events,
                vec![HERO_EVENT_PLAYER_LEVEL, HERO_EVENT_UNIT_LEVEL]
            );
        } else {
            assert!(out.emitted_events.is_empty());
        }
    }

    // SuspendXP + SetHeroLevel(1) quirk + SetHeroLevel(5) + SetHeroXP(100/2100)
    let mut h2 = HeroState::new_default(PrimaryAttr::Int, 14, 17, 19, 1.8, 1.0, 3.2);
    suspend_hero_xp(&mut h2, true);
    add_hero_xp(&mut h2, &tables, 500.0, AddXpOptions::jass(), &learned);
    assert_eq!((get_hero_level(&h2), get_hero_xp(&h2)), (1, 0));

    suspend_hero_xp(&mut h2, false);
    set_hero_level(&mut h2, &tables, 1, &learned);
    assert_eq!((get_hero_level(&h2), get_hero_xp(&h2)), (2, 200));

    set_hero_level(&mut h2, &tables, 5, &learned);
    assert_eq!((get_hero_level(&h2), get_hero_xp(&h2)), (5, 1400));

    set_hero_xp(&mut h2, &tables, 100, &learned);
    assert_eq!(get_hero_xp(&h2), 1400);
    set_hero_xp(&mut h2, &tables, 2100, &learned);
    assert_eq!((get_hero_level(&h2), get_hero_xp(&h2)), (6, 2100));

    // Combat XP (raw=1000, handicapXP=0.8, creepFactor=1) -> lv=3, xp=573
    let mut h3 = HeroState::new_default(PrimaryAttr::Int, 14, 17, 19, 1.8, 1.0, 3.2);
    let opts = AddXpOptions {
        apply_player_xp_rate: true,
        player_xp_rate: 0.8,
        apply_creep_factor: true,
    };
    add_hero_xp(&mut h3, &tables, 1000.0, opts, &learned);
    assert_eq!((get_hero_level(&h3), get_hero_xp(&h3)), (3, 573));

    // StripHeroLevel: Lv6 with AHbz=3, AHmt=1, sp=0
    let mut h4 = HeroState::new_default(PrimaryAttr::Int, 14, 17, 19, 1.8, 1.0, 3.2);
    h4.ability_slots = hero.ability_slots;
    h4.level_0based = 5;
    h4.xp = 2000;
    h4.skill_points = 0;
    let mut abils: BTreeMap<u32, u32> = BTreeMap::new();
    abils.insert(fourcc(b"AHbz"), 3);
    abils.insert(fourcc(b"AHmt"), 1);

    assert!(unit_strip_hero_level(&mut h4, &tables, 1, 2, &mut abils));
    assert_eq!((get_hero_level(&h4), get_hero_xp(&h4)), (5, 1400));
    assert!(!abils.contains_key(&fourcc(b"AHmt")));

    assert!(unit_strip_hero_level(&mut h4, &tables, 1, 2, &mut abils));
    assert_eq!((get_hero_level(&h4), get_hero_xp(&h4)), (4, 900));
    assert_eq!(abils.get(&fourcc(b"AHbz")), Some(&2));

    assert!(unit_strip_hero_level(&mut h4, &tables, 1, 2, &mut abils));
    assert_eq!((get_hero_level(&h4), get_hero_xp(&h4)), (3, 500));
    assert_eq!(abils.get(&fourcc(b"AHbz")), Some(&1));

    assert!(unit_strip_hero_level(&mut h4, &tables, 5, 2, &mut abils));
    assert_eq!((get_hero_level(&h4), get_hero_xp(&h4)), (1, 0));

    assert!(!unit_strip_hero_level(&mut h4, &tables, 1, 2, &mut abils));
}

#[test]
fn v4_attributes_and_8_derived_0ulp() {
    let constants = MiscGameHeroConstants::default();
    let bonus = HeroAttrBonuses {
        str_bonus: 6,
        agi_bonus: 3,
        int_bonus: 4,
    };

    // 3 英雄 × 2 等级（Lv1/Lv10），0 ULP 位级对拍 e0308-hero-emu.txt V4
    struct Case {
        prim: PrimaryAttr,
        s0: i32,
        a0: i32,
        i0: i32,
        sp: f32,
        ap: f32,
        ip: f32,
        lv0: i32,
        exp_s: (i32, i32),
        exp_a: (i32, i32),
        exp_i: (i32, i32),
        exp_atk: i32,
        exp_hp10: f32,
        exp_hp07_bits: u32,
        exp_hpr_bits: u32,
        exp_def_bits: u32,
        exp_asp: f32,
        exp_mp: f32,
        exp_mpr: f32,
    }
    let cases = [
        // Hamg Lv1 & Lv10 (SLK: S=14+1.8, A=17+1.0, I=19+3.2)
        Case {
            prim: PrimaryAttr::Int,
            s0: 14,
            a0: 17,
            i0: 19,
            sp: 1.8,
            ap: 1.0,
            ip: 3.2,
            lv0: 0,
            exp_s: (20, 14),
            exp_a: (20, 17),
            exp_i: (23, 19),
            exp_atk: 23,
            exp_hp10: 500.0,
            exp_hp07_bits: 0x43ae_ffff,
            exp_hpr_bits: 0x3f80_0000,
            exp_def_bits: 0x4080_0000,
            exp_asp: 0.40,
            exp_mp: 345.0,
            exp_mpr: 1.15,
        },
        Case {
            prim: PrimaryAttr::Int,
            s0: 14,
            a0: 17,
            i0: 19,
            sp: 1.8,
            ap: 1.0,
            ip: 3.2,
            lv0: 9,
            exp_s: (36, 30),
            exp_a: (29, 26),
            exp_i: (51, 47),
            exp_atk: 51,
            exp_hp10: 900.0,
            exp_hp07_bits: 0x441d_7fff,
            exp_hpr_bits: 0x3fe6_6666,
            exp_def_bits: 0x40d6_6666,
            exp_asp: 0.58,
            exp_mp: 765.0,
            exp_mpr: 2.55,
        },
        // Hpal Lv1 & Lv10 (SLK: S=22+2.7, A=13+1.5, I=17+1.8)
        Case {
            prim: PrimaryAttr::Str,
            s0: 22,
            a0: 13,
            i0: 17,
            sp: 2.7,
            ap: 1.5,
            ip: 1.8,
            lv0: 0,
            exp_s: (28, 22),
            exp_a: (16, 13),
            exp_i: (21, 17),
            exp_atk: 28,
            exp_hp10: 700.0,
            exp_hp07_bits: 0x43f4_ffff,
            exp_hpr_bits: 0x3fb3_3333,
            exp_def_bits: 0x4033_3334,
            exp_asp: 0.32,
            exp_mp: 315.0,
            exp_mpr: 1.05,
        },
        Case {
            prim: PrimaryAttr::Str,
            s0: 22,
            a0: 13,
            i0: 17,
            sp: 2.7,
            ap: 1.5,
            ip: 1.8,
            lv0: 9,
            exp_s: (52, 46),
            exp_a: (29, 26),
            exp_i: (37, 33),
            exp_atk: 52,
            exp_hp10: 1300.0,
            exp_hp07_bits: 0x4463_7fff,
            exp_hpr_bits: 0x4026_6666,
            exp_def_bits: 0x40d6_6666,
            exp_asp: 0.58,
            exp_mp: 555.0,
            exp_mpr: 1.85,
        },
        // Obla Lv1 & Lv10 (SLK: S=18+2.0, A=24+1.75, I=16+2.25)
        Case {
            prim: PrimaryAttr::Agi,
            s0: 18,
            a0: 24,
            i0: 16,
            sp: 2.0,
            ap: 1.75,
            ip: 2.25,
            lv0: 0,
            exp_s: (24, 18),
            exp_a: (27, 24),
            exp_i: (20, 16),
            exp_atk: 27,
            exp_hp10: 600.0,
            exp_hp07_bits: 0x43d1_ffff,
            exp_hpr_bits: 0x3f99_9999,
            exp_def_bits: 0x40c3_3332,
            exp_asp: 0.54,
            exp_mp: 300.0,
            exp_mpr: 1.00,
        },
        Case {
            prim: PrimaryAttr::Agi,
            s0: 18,
            a0: 24,
            i0: 16,
            sp: 2.0,
            ap: 1.75,
            ip: 2.25,
            lv0: 9,
            exp_s: (42, 36),
            exp_a: (42, 39),
            exp_i: (40, 36),
            exp_atk: 42,
            exp_hp10: 1050.0,
            exp_hp07_bits: 0x4437_bfff,
            exp_hpr_bits: 0x4006_6666,
            exp_def_bits: 0x4129_999a,
            exp_asp: 0.84,
            exp_mp: 600.0,
            exp_mpr: 2.00,
        },
    ];

    for c in cases {
        // CAbilityHero 存 base + bonus
        let mut h = HeroState::new_default(
            c.prim,
            c.s0 + bonus.str_bonus,
            c.a0 + bonus.agi_bonus,
            c.i0 + bonus.int_bonus,
            c.sp,
            c.ap,
            c.ip,
        );
        h.level_0based = c.lv0;
        assert_eq!(get_hero_str(&h, true, bonus), c.exp_s.0);
        assert_eq!(get_hero_str(&h, false, bonus), c.exp_s.1);
        assert_eq!(get_hero_agi(&h, true, bonus), c.exp_a.0);
        assert_eq!(get_hero_agi(&h, false, bonus), c.exp_a.1);
        assert_eq!(get_hero_int(&h, true, bonus), c.exp_i.0);
        assert_eq!(get_hero_int(&h, false, bonus), c.exp_i.1);

        let d10 = compute_derived_bonuses(&h, &constants, 1.0);
        let d07 = compute_derived_bonuses(&h, &constants, 0.7);
        assert_eq!(d10.primary_attack_bonus as i32, c.exp_atk);
        assert_eq!(d10.str_max_life_bonus, c.exp_hp10);
        assert_eq!(d07.str_max_life_bonus.to_bits(), c.exp_hp07_bits);
        assert_eq!(d10.str_life_regen_bonus.to_bits(), c.exp_hpr_bits);
        assert_eq!(d10.agi_defense_bonus.to_bits(), c.exp_def_bits);
        assert!((d10.agi_attack_speed_bonus - c.exp_asp).abs() < 1e-4);
        assert_eq!(d10.int_max_mana_bonus, c.exp_mp);
        assert!((d10.int_mana_regen_bonus - c.exp_mpr).abs() < 1e-4);
    }

    // ModifyMaxLife / ModifyMaxMana mode=1/2
    let (mut life, mut max_life) = (300.0_f32, 600.0_f32);
    modify_max_life(&mut life, &mut max_life, 100.0, false, false);
    assert_eq!((life, max_life), (350.0, 700.0));
    modify_max_life(&mut life, &mut max_life, 100.0, true, false);
    assert_eq!((life, max_life), (450.0, 800.0));
    modify_max_life(&mut life, &mut max_life, -500.0, true, false);
    assert_eq!((life, max_life), (1.0, 300.0));

    let (mut mana, mut max_mana) = (100.0_f32, 200.0_f32);
    modify_max_mana(&mut mana, &mut max_mana, 100.0, false);
    assert_eq!((mana, max_mana), (150.0, 300.0));
    modify_max_mana(&mut mana, &mut max_mana, 100.0, true);
    assert_eq!((mana, max_mana), (250.0, 400.0));

    // SetHeroStr(30)/Agi(25)/Int(22) with bonus (+6/+3/+4)
    let mut h = HeroState::new_default(PrimaryAttr::Int, 20, 20, 23, 1.8, 1.0, 3.2);
    let mut targets = HeroDerivedTargets::default();
    set_hero_str(
        &mut h,
        30,
        true,
        bonus,
        &constants,
        1.0,
        false,
        &mut targets,
    );
    set_hero_agi(&mut h, 25, false, bonus, &constants, 1.0, &mut targets);
    set_hero_int(&mut h, 22, true, bonus, &constants, 1.0, &mut targets);
    assert_eq!(
        (
            get_hero_str(&h, false, bonus),
            get_hero_str(&h, true, bonus)
        ),
        (30, 36)
    );
    assert_eq!(
        (
            get_hero_agi(&h, false, bonus),
            get_hero_agi(&h, true, bonus)
        ),
        (25, 28)
    );
    assert_eq!(
        (
            get_hero_int(&h, false, bonus),
            get_hero_int(&h, true, bonus)
        ),
        (22, 26)
    );
}

#[test]
fn v5_skill_req_alias_and_events() {
    let mut hero = HeroState::new_default(PrimaryAttr::Int, 14, 17, 19, 1.8, 1.0, 3.2);
    hero.ability_slots = [
        HeroAbilitySlot::new(fourcc(b"AUfn"), 3, 1, 0),
        HeroAbilitySlot::new(fourcc(b"AUfu"), 3, 1, 0),
        HeroAbilitySlot::new(fourcc(b"AUdr"), 3, 1, 3), // custom skip=3
        HeroAbilitySlot::new(fourcc(b"AUdd"), 1, 6, 0),
        HeroAbilitySlot::empty(),
    ];
    hero.skill_points = 1;

    // AHer_GetSkillReqHeroLevel
    let req_cases = [
        (0, 0, 1),
        (0, 1, 3),
        (0, 2, 5),
        (2, 0, 1),
        (2, 1, 4),
        (2, 2, 7),
        (3, 0, 6),
    ];
    for (slot, cur_lv, exp) in req_cases {
        assert_eq!(get_skill_req_hero_level(&hero, slot, cur_lv, 2), exp);
    }

    let mut learned: BTreeMap<u32, u32> = BTreeMap::new();
    // AUdd@Lv1 blocked
    let r = select_hero_skill(&mut hero, fourcc(b"AUdd"), 2, &mut learned, true);
    assert!(matches!(r, SkillLearnOutcome::Blocked));
    assert_eq!(get_hero_skill_points(&hero), 1);

    // alias 'AUfa' -> 'AUfu' learned
    let r = select_hero_skill(&mut hero, fourcc(b"AUfa"), 2, &mut learned, true);
    assert_eq!(
        r,
        SkillLearnOutcome::Learned {
            resolved_ability_id: fourcc(b"AUfu"),
            new_level: 1,
            emitted_events: vec![HERO_EVENT_PLAYER_SKILL, HERO_EVENT_UNIT_SKILL],
        }
    );
    assert_eq!(get_hero_skill_points(&hero), 0);
    assert_eq!(learned.get(&fourcc(b"AUfu")), Some(&1));

    // sp=0 -> NoSkillPoints
    assert_eq!(
        select_hero_skill(&mut hero, fourcc(b"AUfn"), 2, &mut learned, true),
        SkillLearnOutcome::NoSkillPoints
    );

    // Lv3 upgrade AUfu -> Lv2
    hero.level_0based = 2;
    hero.skill_points = 2;
    let r = select_hero_skill(&mut hero, fourcc(b"AUfu"), 2, &mut learned, true);
    assert_eq!(
        r,
        SkillLearnOutcome::Learned {
            resolved_ability_id: fourcc(b"AUfu"),
            new_level: 2,
            emitted_events: vec![HERO_EVENT_PLAYER_SKILL, HERO_EVENT_UNIT_SKILL],
        }
    );
    assert_eq!(get_hero_skill_points(&hero), 1);

    // unknown 'AHbz' -> UnknownAbility
    assert_eq!(
        select_hero_skill(&mut hero, fourcc(b"AHbz"), 2, &mut learned, true),
        SkillLearnOutcome::UnknownAbility
    );
}

#[test]
fn v6_revive_gates_trace_and_player_hero_cache() {
    let mut revivable_slots = vec![100_i32];
    let mut trace = Vec::new();
    let place = |x: f32, y: f32| (x, y);

    // Gate: alive -> 0
    let mut ctx = ReviveGateContext {
        unit_handle: 100,
        unit_id: fourcc(b"Hamg"),
        flags_5c: 0, // alive
        queued_for_revive: false,
        unit_food_used: 5,
        player_food_used: 0,
        food_ceiling: 100,
        max_life: 650.0,
        mana0: 100.0,
    };
    assert!(revive_hero(
        &mut ctx,
        512.0,
        -256.0,
        true,
        &mut revivable_slots,
        place,
        &mut trace
    )
    .is_none());

    // Gate: queued -> 0
    ctx.flags_5c = 0x100; // dead
    ctx.queued_for_revive = true;
    assert!(revive_hero(
        &mut ctx,
        512.0,
        -256.0,
        true,
        &mut revivable_slots,
        place,
        &mut trace
    )
    .is_none());

    // Gate: food_over -> 0
    ctx.queued_for_revive = false;
    ctx.player_food_used = 98;
    assert!(revive_hero(
        &mut ctx,
        512.0,
        -256.0,
        true,
        &mut revivable_slots,
        place,
        &mut trace
    )
    .is_none());

    // Success
    ctx.player_food_used = 10;
    let res = revive_hero(
        &mut ctx,
        512.0,
        -256.0,
        true,
        &mut revivable_slots,
        place,
        &mut trace,
    )
    .expect("revive ok");
    assert!(revivable_slots.is_empty());
    assert_eq!(res.x, 512.0);
    assert_eq!(res.y, -256.0);
    assert_eq!(res.life, 650.0);
    assert_eq!(res.mana, 100.0);
    assert_eq!(ctx.flags_5c & 0x100, 0);
    assert_eq!(
        trace,
        vec![
            ReviveTraceEvent::Event(HERO_EVENT_PLAYER_REVIVE_START),
            ReviveTraceEvent::Event(HERO_EVENT_UNIT_REVIVE_START),
            ReviveTraceEvent::Placed {
                x: 512.0,
                y: -256.0
            },
            ReviveTraceEvent::Finalized {
                life: 650.0,
                mana: 100.0
            },
            ReviveTraceEvent::Eyecandy,
            ReviveTraceEvent::Event(HERO_EVENT_PLAYER_REVIVE_FINISH),
            ReviveTraceEvent::Event(HERO_EVENT_UNIT_REVIVE_FINISH),
        ]
    );

    // Player_GetHeroList ranking: [20, 30, 50]
    let mut cache = PlayerHeroCache::default();
    let heroes = [
        (50_u32, fourcc(b"Obla"), 3, 600, 20, 20, 21), // score = 3006061
        (30_u32, fourcc(b"Hpal"), 3, 600, 21, 21, 21), // score = 3006063
        (20_u32, fourcc(b"Hamg"), 3, 600, 21, 21, 21), // score = 3006063 (tie -> smaller id 20 first)
    ];
    let ranked = cache_player_hero_data(&mut cache, &heroes);
    let ids: Vec<u32> = ranked.iter().map(|r| r.agent_id).collect();
    assert_eq!(ids, vec![20, 30, 50]);
    assert_eq!(ranked[0].score, 3_006_063);
    assert_eq!(ranked[2].score, 3_006_061);
    assert_eq!(cache.entries.len(), 3);
    assert_eq!(cache.entries[0].type_id, fourcc(b"Hamg"));
}

#[test]
fn jass_bridge_20_hero_natives_e2e() {
    let mut core = TickExecCore::default();
    let int_s = |v: i32| Slot {
        kind: slot_kind::INTEGER,
        value: v,
    };
    let bool_s = |b: bool| Slot {
        kind: slot_kind::BOOLEAN,
        value: if b { 1 } else { 0 },
    };
    let real_s = |f: f32| Slot {
        kind: slot_kind::REAL,
        value: f.to_bits() as i32,
    };
    let h_s = |h: i32| Slot {
        kind: slot_kind::HANDLE,
        value: h,
    };

    // IsHeroUnitId
    assert_eq!(
        core.try_call("IsHeroUnitId", &[int_s(fourcc(b"Hamg") as i32)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        core.try_call("IsHeroUnitId", &[int_s(fourcc(b"hfoo") as i32)])
            .unwrap()
            .value,
        0
    );

    // CreateUnit hero
    let p0 = core.try_call("Player", &[int_s(0)]).unwrap().value;
    let u = core
        .try_call(
            "CreateUnit",
            &[
                h_s(p0),
                int_s(fourcc(b"Hamg") as i32),
                real_s(0.0),
                real_s(0.0),
                real_s(0.0),
            ],
        )
        .unwrap()
        .value;
    assert_eq!(core.try_call("GetHeroLevel", &[h_s(u)]).unwrap().value, 1);
    assert_eq!(core.try_call("GetHeroXP", &[h_s(u)]).unwrap().value, 0);
    assert_eq!(
        core.try_call("GetHeroSkillPoints", &[h_s(u)])
            .unwrap()
            .value,
        1
    );

    // AddHeroXP / SetHeroXP / SuspendHeroXP / SetHeroLevel / UnitStripHeroLevel
    core.try_call("AddHeroXP", &[h_s(u), int_s(200), bool_s(false)])
        .unwrap();
    assert_eq!(core.try_call("GetHeroLevel", &[h_s(u)]).unwrap().value, 2);
    assert_eq!(core.try_call("GetHeroXP", &[h_s(u)]).unwrap().value, 200);

    core.try_call("SuspendHeroXP", &[h_s(u), bool_s(true)])
        .unwrap();
    core.try_call("AddHeroXP", &[h_s(u), int_s(500), bool_s(false)])
        .unwrap();
    assert_eq!(core.try_call("GetHeroXP", &[h_s(u)]).unwrap().value, 200);
    core.try_call("SuspendHeroXP", &[h_s(u), bool_s(false)])
        .unwrap();

    core.try_call("SetHeroXP", &[h_s(u), int_s(500), bool_s(false)])
        .unwrap();
    assert_eq!(core.try_call("GetHeroLevel", &[h_s(u)]).unwrap().value, 3);

    core.try_call("SetHeroLevel", &[h_s(u), int_s(5), bool_s(false)])
        .unwrap();
    assert_eq!(core.try_call("GetHeroLevel", &[h_s(u)]).unwrap().value, 5);
    assert_eq!(core.try_call("GetHeroXP", &[h_s(u)]).unwrap().value, 1400);

    assert_eq!(
        core.try_call("UnitStripHeroLevel", &[h_s(u), int_s(1)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(core.try_call("GetHeroLevel", &[h_s(u)]).unwrap().value, 4);

    // SetHeroStr/Agi/Int + GetHeroStr/Agi/Int
    core.try_call("SetHeroStr", &[h_s(u), int_s(30), bool_s(true)])
        .unwrap();
    core.try_call("SetHeroAgi", &[h_s(u), int_s(25), bool_s(false)])
        .unwrap();
    core.try_call("SetHeroInt", &[h_s(u), int_s(40), bool_s(true)])
        .unwrap();
    assert_eq!(
        core.try_call("GetHeroStr", &[h_s(u), bool_s(false)])
            .unwrap()
            .value,
        30
    );
    assert_eq!(
        core.try_call("GetHeroAgi", &[h_s(u), bool_s(false)])
            .unwrap()
            .value,
        25
    );
    assert_eq!(
        core.try_call("GetHeroInt", &[h_s(u), bool_s(false)])
            .unwrap()
            .value,
        40
    );

    // SelectHeroSkill + ReviveHero + ReviveHeroLoc + CachePlayerHeroData + SetReservedLocalHeroButtons
    core.try_call("SelectHeroSkill", &[h_s(u), int_s(fourcc(b"AHbz") as i32)])
        .unwrap();
    assert_eq!(
        core.try_call(
            "ReviveHero",
            &[h_s(u), real_s(10.0), real_s(20.0), bool_s(true)]
        )
        .unwrap()
        .value,
        0
    ); // alive
    let loc = core
        .try_call("Location", &[real_s(10.0), real_s(20.0)])
        .unwrap()
        .value;
    assert_eq!(
        core.try_call("ReviveHeroLoc", &[h_s(u), h_s(loc), bool_s(true)])
            .unwrap()
            .value,
        0
    );
    core.try_call("CachePlayerHeroData", &[h_s(p0)]).unwrap();
    core.try_call("SetReservedLocalHeroButtons", &[int_s(3)])
        .unwrap();
    assert_eq!(core.reserved_local_hero_buttons(), 3);

    // GetHeroProperName 入桥（E-0308 增补一 U-H1 闭合）——英雄族 21/21。
    core.set_literal_strings(&["Default string".to_string(), "Alice".to_string()]);
    let name = core.try_call("GetHeroProperName", &[h_s(u)]).unwrap();
    assert_eq!(name.kind, slot_kind::STRING);
    assert_eq!(name.value, 0, "无 Propernames 列 → 'Default string'");

    // 装 Profile（H12：按 typeId 缓存、`Propernames` 为字符串列表列）后取第 0 名。
    let mut profile = UnitProfile::new(fourcc(b"Hamg"));
    profile.set_list(FIELD_PROPER_NAMES, vec!["Alice".to_string()]);
    core.domain_tables().profiles.install(profile);
    let name = core.try_call("GetHeroProperName", &[h_s(u)]).unwrap();
    assert_eq!(name.value, 1, "'Alice' 的字面量 id");

    // 非英雄单位 / 幻象 → 0 槽。
    let foot = core
        .try_call(
            "CreateUnit",
            &[
                h_s(p0),
                int_s(fourcc(b"hfoo") as i32),
                real_s(0.0),
                real_s(0.0),
                real_s(0.0),
            ],
        )
        .unwrap()
        .value;
    let null = core.try_call("GetHeroProperName", &[h_s(foot)]).unwrap();
    assert_eq!((null.kind, null.value), (slot_kind::STRING, 0));

    // 结果串不在字面量表 → 结构化拒（驻留体 0x6f1da520 恒等替身）。
    core.set_literal_strings(&[]);
    assert!(core.try_call("GetHeroProperName", &[h_s(u)]).is_err());
}

#[test]
fn h7_proper_name_allocator_and_suffix_chain() {
    let mut core = TickExecCore::default();
    let p0 = core
        .try_call(
            "Player",
            &[Slot {
                kind: slot_kind::INTEGER,
                value: 0,
            }],
        )
        .unwrap()
        .value;
    let u = core
        .try_call(
            "CreateUnit",
            &[
                Slot {
                    kind: slot_kind::HANDLE,
                    value: p0,
                },
                Slot {
                    kind: slot_kind::INTEGER,
                    value: fourcc(b"Hamg") as i32,
                },
                Slot {
                    kind: slot_kind::REAL,
                    value: 0.0f32.to_bits() as i32,
                },
                Slot {
                    kind: slot_kind::REAL,
                    value: 0.0f32.to_bits() as i32,
                },
                Slot {
                    kind: slot_kind::REAL,
                    value: 0.0f32.to_bits() as i32,
                },
            ],
        )
        .unwrap()
        .value;

    // 两名表：A15 向量（rand 0 → Alice、rand 0 → Bob、rand 0xffffffff → Bob II、
    // rand 0 → Alice II、rand 0x55555555 → Alice III）。
    let mut profile = UnitProfile::new(fourcc(b"Hamg"));
    profile.set_list(
        FIELD_PROPER_NAMES,
        vec!["Alice".to_string(), "Bob".to_string()],
    );
    core.domain_tables().profiles.install(profile);
    // (rand, (名下标, 后缀))；后缀＝递增后的使用次数。
    let steps = [
        (0u32, (0u16, 1u16)),
        (0, (1, 1)),
        (0xffff_ffff, (1, 2)),
        (0, (0, 2)),
        (0x5555_5555, (0, 3)),
    ];
    for (rand, expect) in steps {
        assert_eq!(
            core.hero_proper_name_alloc(u, rand),
            Some(expect),
            "rand {rand:#x}"
        );
    }
    // 第 6 次分配：计数 [3,2]，min=2 → rand=0xdeadbeef 落 r=1 并顺延命中 → (1,3)。
    let packed = core.hero_proper_name_alloc(u, 0xdead_beef).expect("alloc");
    assert_eq!(packed, (1, 3));
    // 单片名表（n==1）不抽随机数：恒 (0,1)。
    let mut one = UnitProfile::new(fourcc(b"Hmkg"));
    one.set_list(FIELD_PROPER_NAMES, vec!["Solo".to_string()]);
    core.domain_tables().profiles.install(one);
    let u2 = core
        .try_call(
            "CreateUnit",
            &[
                Slot {
                    kind: slot_kind::HANDLE,
                    value: p0,
                },
                Slot {
                    kind: slot_kind::INTEGER,
                    value: fourcc(b"Hmkg") as i32,
                },
                Slot {
                    kind: slot_kind::REAL,
                    value: 0.0f32.to_bits() as i32,
                },
                Slot {
                    kind: slot_kind::REAL,
                    value: 0.0f32.to_bits() as i32,
                },
                Slot {
                    kind: slot_kind::REAL,
                    value: 0.0f32.to_bits() as i32,
                },
            ],
        )
        .unwrap()
        .value;
    // n<=1 → 分配器直接返 0（不抽随机数、后缀 0）。
    assert_eq!(core.hero_proper_name_alloc(u2, 0xdead_beef), Some((0, 0)));
}

// ===== E-0308 增补一/二消费验收（H7–H12） =====

#[test]
fn h7_storm_strings_roman_and_wrapping() {
    // #501 SStrCopy：至多 size−1 字节并补 NUL；0x7fffffff 无界。
    let s = |v: &[u8]| String::from_utf8_lossy(v).into_owned();
    assert_eq!(s(&storm_str_copy("Alice", 4)), "Ali");
    assert_eq!(s(&storm_str_copy("Alice", 1)), "");
    assert_eq!(s(&storm_str_copy("Alice", 6)), "Alice");
    assert_eq!(s(&storm_str_copy("Alice", 0x7fff_ffff)), "Alice");

    // #503 SStrCat：先在 dst[size−1] 置 NUL 再接源串。
    let mut buf = storm_str_copy("Bob ", 8);
    storm_str_cat(&mut buf, "II", 5);
    assert_eq!(s(&buf), "Bob ");
    let mut buf = storm_str_copy("Bob ", 8);
    storm_str_cat(&mut buf, "II", 6);
    assert_eq!(s(&buf), "Bob I");
    for size in [7usize, 8] {
        let mut buf = storm_str_copy("Bob ", 8);
        storm_str_cat(&mut buf, "II", size);
        assert_eq!(s(&buf), "Bob II", "size {size}");
    }

    // 序数文本：2..99 罗马、100.. 十进制、0/1 空。
    let vectors = [
        (0u16, ""),
        (1, ""),
        (2, "II"),
        (3, "III"),
        (4, "IV"),
        (9, "IX"),
        (14, "XIV"),
        (40, "XL"),
        (44, "XLIV"),
        (99, "XCIX"),
        (100, "100"),
        (65535, "65535"),
    ];
    for (n, want) in vectors {
        assert_eq!(ordinal_text(n), want, "suffix {n}");
    }

    // 读取体取模回绕 + 无名表「Default string」。
    let names = vec!["Alice".to_string(), "Bob".to_string(), "Carl".to_string()];
    assert_eq!(read_proper_name(&names, 0), "Alice");
    assert_eq!(read_proper_name(&names, 3), "Alice");
    assert_eq!(read_proper_name(&names, 7), "Bob");
    assert_eq!(read_proper_name(&names, 0xffff), "Alice", "65535 % 3 == 0");
    assert_eq!(read_proper_name(&[], 0), PROPER_NAME_DEFAULT);

    // 串返回体：'Alice'+suffix 99 于 size 7 → 'Alice '（名占满缓冲、后缀被截）。
    let buf = format_proper_name(Some(&names), 0, 99, 7);
    assert_eq!(s(&buf), "Alice ");
    let buf = format_proper_name(Some(&names), 1, 2, HERO_PROPER_NAME_BUF);
    assert_eq!(s(&buf), "Bob II");
    // suffix 0/1 不追加。
    assert_eq!(
        s(&format_proper_name(
            Some(&names),
            1,
            1,
            HERO_PROPER_NAME_BUF
        )),
        "Bob"
    );
    // 空指针 → "The Unknown Hero"（本件唯一触发该字面量的分支）。
    assert_eq!(
        s(&format_proper_name(None, 0, 0, HERO_PROPER_NAME_BUF)),
        "The Unknown Hero"
    );
}

#[test]
fn h7_allocator_least_used_first() {
    // A15（两名表）：最少使用优先 + 随机起点 + 冲突顺延。
    let mut counts = vec![0u16; 2];
    let seq: Vec<(u32, (u16, u16))> = vec![
        (0, (0, 1)),
        (0, (1, 1)),
        (0xffff_ffff, (1, 2)),
        (0, (0, 2)),
        (0x5555_5555, (0, 3)),
    ];
    for (rand, (want_idx, want_suffix)) in seq {
        let packed = allocate_name(&mut counts, 2, rand);
        assert_eq!((packed & 0xffff) as u16, want_idx, "rand {rand:#x} 名下标");
        assert_eq!((packed >> 16) as u16, want_suffix, "rand {rand:#x} 后缀");
    }
    // n<=1 不抽随机数（恒返 0）。
    let mut one = vec![0u16; 1];
    assert_eq!(allocate_name(&mut one, 1, 0xdead_beef), 0);
}

#[test]
fn h8_exp_collect_gates_and_lists() {
    use war3::world_runtime::hero::exp::{exp_collect, ExpCollectInput, ExpCollectOutcome};
    let base = ExpCollectInput {
        flags_5c: 0,
        max_level_heroes_drain_exp: false,
        at_max_level: false,
        owner_valid: true,
        global_experience: false,
        distance: 500.0,
        range_primary: 1200.0,
        range_secondary: 0.0,
    };
    assert_eq!(exp_collect(&base), ExpCollectOutcome::Range);
    // 满级 + MaxLevelHeroesDrainExp==0 → 拒；键开 → 收。
    let mut i = base;
    i.at_max_level = true;
    assert_eq!(exp_collect(&i), ExpCollectOutcome::Rejected);
    i.max_level_heroes_drain_exp = true;
    assert_eq!(exp_collect(&i), ExpCollectOutcome::Range);
    // 拒收位 0x40000100（死亡 0x100 / 隐藏 0x40000000）。
    for bits in [0x0000_0100u32, 0x4000_0000] {
        assert_eq!(
            exp_collect(&ExpCollectInput {
                flags_5c: bits,
                ..base
            }),
            ExpCollectOutcome::Rejected
        );
    }
    // 全局优先于距离。
    assert_eq!(
        exp_collect(&ExpCollectInput {
            global_experience: true,
            distance: 1.0e9,
            ..base
        }),
        ExpCollectOutcome::Global
    );
    // 两轮半径任一命中即收。
    assert_eq!(
        exp_collect(&ExpCollectInput {
            distance: 1500.0,
            range_secondary: 1600.0,
            ..base
        }),
        ExpCollectOutcome::Range
    );
    assert_eq!(
        exp_collect(&ExpCollectInput {
            distance: 1500.0,
            ..base
        }),
        ExpCollectOutcome::Rejected
    );
}

#[test]
fn h9_xp_factor_count_and_clamp() {
    let mut consts = MiscGameHeroConstants::default();
    // 空层 → 0.0 / 计数 0。
    assert_eq!(consts.tables.xp_factor_count(fourcc(b"Hamg")), 0);
    assert_eq!(consts.tables.xp_factor(fourcc(b"Hamg"), 0), 0.0);
    let mut profile = UnitProfile::new(fourcc(b"Hamg"));
    profile.set_xp_factor(vec![1.5, 2.5, 3.5]);
    consts.tables.profiles.install(profile);
    assert_eq!(consts.tables.xp_factor_count(fourcc(b"Hamg")), 3);
    assert_eq!(consts.tables.xp_factor(fourcc(b"Hamg"), 0), 1.5);
    assert_eq!(consts.tables.xp_factor(fourcc(b"Hamg"), 2), 3.5);
    // 越界夹到 count−1（cmovb）。
    assert_eq!(consts.tables.xp_factor(fourcc(b"Hamg"), 3), 3.5);
    assert_eq!(consts.tables.xp_factor(fourcc(b"Hamg"), 99), 3.5);
    // 未知类型 → 0.0。
    assert_eq!(consts.tables.xp_factor(fourcc(b"hfoo"), 0), 0.0);
}

#[test]
fn h10_revive_slot_evicts_on_full_table() {
    use war3::world_runtime::hero::revive::{allocate_revive_slot, ReviveSlotTable};
    let mut t = ReviveSlotTable::new(2);
    t.priority = vec![3, 8];
    let a = allocate_revive_slot(&mut t).unwrap();
    assert_eq!((a.slot, a.evicted), (0, None));
    t.slots[0] = Some(0x100);
    let a = allocate_revive_slot(&mut t).unwrap();
    assert_eq!((a.slot, a.evicted), (1, None));
    t.slots[1] = Some(0x200);
    // 满槽 → 取最大优先级槽（idx1）驱逐。
    let a = allocate_revive_slot(&mut t).unwrap();
    assert_eq!((a.slot, a.evicted), (1, Some(0x200)));
    assert_eq!(t.slots[1], None);
}

#[test]
fn h11_regen_monotonic_clamp() {
    use war3::world_runtime::hero::regen::RegenStat;
    // base + rate*dt 钳到上限；当前值只增不减。
    let mut stat = RegenStat {
        base_78: 2.0,
        rate_7c: 1.0,
        cur_80: 0.0,
        max_84: 10.0,
    };
    // v = base + rate*dt = 3.0（不随步数累积；累积在下游 cur）。
    assert_eq!(stat.step(1.0), 3.0);
    assert_eq!(stat.step(1.0), 3.0);
    // 当前值高于目标 → 保持（不进位）。
    stat.cur_80 = 5.0;
    assert_eq!(stat.step(1.0), 5.0);
    // 目标超上限 → 上限。
    stat.cur_80 = 0.0;
    assert_eq!(stat.step(100.0), 10.0);
    assert_eq!(stat.cur_80, 10.0);
}
