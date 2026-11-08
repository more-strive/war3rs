//! 真实 1.26 语料：单位数值来自有效 SLK 与元数据；没有资产时合成测试仍覆盖合并。
use std::path::Path;

use w3objdata::{
    ArmorKind, AttackKind, GameData, PrimaryAttr, RegenType, CLASS_MECHANICAL, CLASS_PEON,
    CLASS_UNDEAD,
};

#[test]
fn effective_footman_values_load_via_unit_metadata() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let catalog = game.unit_catalog(None).unwrap();
    assert!(catalog.units.len() > 500);
    assert!(catalog.orphans.is_empty());
    let footman = catalog.units.get(b"hfoo").expect("步兵底表存在");
    assert_eq!(footman.max_life, 420.0, "uhpm → UnitBalance.HP");
    assert_eq!(footman.move_speed, 270.0, "umvs → UnitBalance.spd");
    assert_eq!(footman.armor, 2.0, "udef → UnitBalance.def");
    assert_eq!(footman.damage_range(), (12.0, 13.0));
    assert_eq!(footman.attack_interval, 1.35);
    assert_eq!(footman.day_vision, 1400.0);
    // 战斗 v1 时序（2026-11-03 生效层 SLK 实证）
    assert_eq!(footman.attack_point, 0.5, "udp1 → UnitWeapons.dmgpt1");
    assert_eq!(footman.backswing, 0.5, "ubs1 → UnitWeapons.backSw1");
    assert!(!footman.is_ranged, "ua1w → weapTp1=normal 近战");
}

/// 攻击时序三源（2026-11-03 生效层 SLK 实证）：dmgpt1/backSw1/weapTp1——
/// 近战步兵慢前摇、步枪兵快前摇长后摇且远程，样本钉死
#[test]
fn attack_timing_loads_from_effective_slk() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let catalog = game.unit_catalog(None).unwrap();

    let rifleman = catalog.units.get(b"hrif").expect("步枪兵");
    assert_eq!(rifleman.attack_point, 0.17, "dmgpt1：快前摇");
    assert_eq!(rifleman.backswing, 0.7, "backSw1：长后摇");
    assert!(rifleman.is_ranged, "weapTp1=missile → 远程");

    let footman = catalog.units.get(b"hfoo").expect("步兵");
    assert!(!footman.is_ranged);
    assert!(footman.attack_point > 0.0 && footman.backswing > 0.0);
}

/// 攻/甲类型双源（2026-11-03 生效层 SLK 实证）：ua1t → UnitWeapons.atkType1、
/// udty → UnitBalance.defType——减免表的行/列键。样本钉死经典克制三角锚点：
/// 步兵 Normal×Heavy、步枪兵 Piercing×Medium、英雄 Hero×Hero、建筑 Fortified
#[test]
fn attack_and_armor_types_load_from_effective_slk() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let catalog = game.unit_catalog(None).unwrap();

    let footman = catalog.units.get(b"hfoo").expect("步兵");
    assert_eq!(footman.attack_type, AttackKind::Normal);
    assert_eq!(footman.armor_type, ArmorKind::Heavy);

    let rifleman = catalog.units.get(b"hrif").expect("步枪兵");
    assert_eq!(rifleman.attack_type, AttackKind::Piercing);
    assert_eq!(rifleman.armor_type, ArmorKind::Medium);

    let archmage = catalog.units.get(b"Hamg").expect("大法师");
    assert_eq!(archmage.attack_type, AttackKind::Hero, "atkType1=hero");
    assert_eq!(archmage.armor_type, ArmorKind::Hero);

    let farm = catalog.units.get(b"hhou").expect("农场");
    assert_eq!(farm.armor_type, ArmorKind::Fortified);
}

/// 弹道速度（2026-11-03 生效层 Profile 段实证）：ua1z → `*UnitFunc.txt`
/// `Missilespeed` 键（无 1/2 后缀）。远程样本钉死真值；真近战段内无键 = None
#[test]
fn projectile_speed_loads_from_unit_funcs() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let catalog = game.unit_catalog(None).unwrap();

    let rifleman = catalog.units.get(b"hrif").expect("步枪兵");
    assert_eq!(
        rifleman.projectile_speed,
        Some(1900.0),
        "ua1z → HumanUnitFunc [hrif] Missilespeed=1900"
    );
    assert!(rifleman.is_ranged, "远程样本自证");

    let archmage = catalog.units.get(b"Hamg").expect("大法师");
    assert_eq!(
        archmage.projectile_speed,
        Some(900.0),
        "ua1z → HumanUnitFunc [Hamg] Missilespeed=900"
    );

    let footman = catalog.units.get(b"hfoo").expect("步兵");
    assert_eq!(
        footman.projectile_speed, None,
        "真近战段内无 Missilespeed 键（HumanUnitFunc 实证）"
    );
}

/// 分类位三源（2026-11-03 生效层 SLK 实证）：isbldg/type 逗号表/movetp/
/// sort2 英雄桶——引擎英雄、建筑、飞行、亡灵机械各取代表样本钉死
#[test]
fn classification_bits_load_from_effective_slk() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let catalog = game.unit_catalog(None).unwrap();
    let archmage = catalog.units.get(b"Hamg").expect("大法师");
    assert!(archmage.is_hero, "sort2=uher → 英雄");
    assert!(!archmage.is_building);
    assert!(archmage.moves_ground);
    assert!(!archmage.moves_flying);

    let farm = catalog.units.get(b"hhou").expect("农场");
    assert!(!farm.is_hero);
    assert!(farm.is_building, "isbldg=1 → 建筑");
    assert!(farm.classes & CLASS_MECHANICAL != 0, "type=Mechanical");
    assert!(!farm.moves_ground && !farm.moves_flying, "movetp=_ 皆非");

    let ziggurat = catalog.units.get(b"uzig").expect("绞肉塔");
    assert!(ziggurat.is_building);
    assert!(ziggurat.classes & CLASS_UNDEAD != 0, "逗号表多位：undead");
    assert!(
        ziggurat.classes & CLASS_MECHANICAL != 0,
        "逗号表多位：Mechanical"
    );

    let gryphon = catalog.units.get(b"hgry").expect("狮鹫骑士");
    assert!(gryphon.moves_flying, "movetp=fly → 飞行");
    assert!(!gryphon.moves_ground);

    let peasant = catalog.units.get(b"hpea").expect("农民");
    assert!(peasant.classes & CLASS_PEON != 0, "type=Peon");
    assert!(!peasant.is_hero && !peasant.is_building);

    let footman = catalog.units.get(b"hfoo").expect("步兵");
    assert_eq!(footman.classes, 0, "type=_ 无分类位");
}

/// 攻击启用位 + 第二攻击档 + 碰撞尺寸（2026-11-04 生效层 SLK 实证）：
/// uaen → weapsOn（attackBits：bit0 攻击一/bit1 攻击二）、ua2\* →
/// UnitWeapons.\*2 列、ucol → UnitBalance.collision。锚点：echm 仅攻击二、
/// ugar/hpea/hgry 双攻击、hwtw 无攻击；ugar 攻击一近战仍带单位级弹道速度
/// （ua1z/ua2z 同键 Missilespeed 的单值语义实证）
#[test]
fn attack2_profile_and_collision_load_from_effective_slk() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let catalog = game.unit_catalog(None).unwrap();

    // 位分布全量锁（837 单位——第二百三十八刀行级补缺键集：Patch
    // 改版裁掉的 1 行从 war3.mpq 补回，1.26 生效集本义；SLK 侧同行数）
    let mut dist = std::collections::BTreeMap::new();
    let mut only2 = Vec::new();
    for (id, u) in &catalog.units {
        *dist.entry(u.attacks_enabled).or_insert(0usize) += 1;
        if u.attacks_enabled == 2 {
            only2.push(String::from_utf8_lossy(id).into_owned());
        }
    }
    assert_eq!(
        dist,
        std::collections::BTreeMap::from([(0, 250), (1, 530), (2, 1), (3, 56)])
    );
    assert_eq!(only2, ["echm"], "仅攻击二独此一家（奇美拉）");

    let chimaera = catalog.units.get(b"echm").expect("奇美拉");
    assert_eq!(chimaera.attacks_enabled, 2);
    assert_eq!(
        chimaera.attack2.damage_range(),
        (67.0, 83.0),
        "dmgplus2=66 + 1d17"
    );
    assert_eq!(chimaera.attack2.interval, 2.5, "cool2");
    assert_eq!(
        (chimaera.attack2.attack_point, chimaera.attack2.backswing),
        (0.5, 0.5)
    );
    assert_eq!(chimaera.attack2.range, 450.0, "rangeN2");
    assert!(chimaera.attack2.is_ranged, "weapTp2=msplash");
    assert_eq!(
        chimaera.attack2.attack_type,
        AttackKind::Magic,
        "atkType2=magic"
    );
    assert_eq!(
        chimaera.projectile_speed, None,
        "Profile 段无 Missilespeed 键——远程但段缺键，引擎默认速度（假设档记桥侧）"
    );

    let gargoyle = catalog.units.get(b"ugar").expect("石像鬼");
    assert_eq!(gargoyle.attacks_enabled, 3, "空地双攻击");
    assert_eq!(
        gargoyle.attack2.damage_range(),
        (18.0, 21.0),
        "dmgplus2=17 + 1d4"
    );
    assert_eq!(gargoyle.attack2.attack_type, AttackKind::Piercing);
    assert_eq!(
        gargoyle.projectile_speed,
        Some(900.0),
        "单位级单值：攻击一近战也带 Missilespeed（ua2z 同键别名实证）"
    );

    let gryphon = catalog.units.get(b"hgry").expect("狮鹫骑士");
    assert_eq!(gryphon.attacks_enabled, 3);
    assert_eq!(
        gryphon.attack2.damage_range(),
        (45.0, 55.0),
        "dmgplus2=44 + 1d11"
    );
    assert_eq!(gryphon.attack2.attack_type, AttackKind::Magic);

    let peasant = catalog.units.get(b"hpea").expect("农民");
    assert_eq!(peasant.attacks_enabled, 3, "农民双攻击（采集/战斗）");
    assert_eq!(peasant.attack2.damage_range(), (1.0, 1.0));

    let footman = catalog.units.get(b"hfoo").expect("步兵");
    assert_eq!(footman.attacks_enabled, 1);
    assert_eq!(footman.attack2, Default::default(), "无攻击二 → 全默认值");

    let scout_tower = catalog.units.get(b"hwtw").expect("侦察塔");
    assert_eq!(scout_tower.attacks_enabled, 0, "升级前无攻击");
}

/// 碰撞尺寸真值（2026-11-04 生效层 SLK 实证）：ucol → UnitBalance.collision。
/// SLK 原始值并非 16/32/48 整齐（31 有 86 个、值域 8~196）——档位量化
/// （16≡31 同档）归 w3sim 3.7，数据侧存原值
#[test]
fn collision_sizes_load_raw_from_effective_slk() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let catalog = game.unit_catalog(None).unwrap();
    let get = |id: &[u8; 4]| catalog.units.get(id).expect("在册").collision_size;
    assert_eq!(get(b"hfoo"), 31.0, "31 不是笔误——量化后同 32 档");
    assert_eq!(get(b"hrif"), 32.0);
    assert_eq!(get(b"hpea"), 16.0);
    assert_eq!(get(b"hgry"), 8.0, "飞行单位小碰撞");
    assert_eq!(get(b"hwtw"), 72.0, "建筑大碰撞");
}

/// 英雄三围基值+成长+主属性（3.5 成长喂数；UnitBalance 直读，2026-11-04
/// 探针定案列位 X35-X40/X42）。锚点：大法师/山丘之王（社区已知数值吻合）
#[test]
fn hero_attributes_corpus() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let catalog = game.unit_catalog(None).unwrap();
    let am = catalog.units.get(b"Hamg").expect("大法师在册");
    assert_eq!((am.hero_str, am.hero_agi, am.hero_int), (14.0, 17.0, 19.0));
    assert_eq!(
        (am.hero_str_growth, am.hero_agi_growth, am.hero_int_growth),
        (1.8, 1.0, 3.2)
    );
    assert_eq!(am.primary_attr, Some(PrimaryAttr::Int), "大法师主智力");
    assert_eq!(am.level, 5.0, "对象数据等级（≠英雄出生等级 1）");

    let mk = catalog.units.get(b"Hmkg").expect("山丘之王在册");
    assert_eq!((mk.hero_str, mk.hero_agi, mk.hero_int), (24.0, 11.0, 15.0));
    assert_eq!(
        (mk.hero_str_growth, mk.hero_agi_growth, mk.hero_int_growth),
        (3.0, 1.5, 1.5)
    );
    assert_eq!(mk.primary_attr, Some(PrimaryAttr::Str), "山丘主力量");

    // 非英雄三围全零、无主属性
    let footman = catalog.units.get(b"hfoo").expect("步兵在册");
    assert_eq!(
        (footman.hero_str, footman.hero_agi, footman.hero_int),
        (0.0, 0.0, 0.0)
    );
    assert_eq!(footman.primary_attr, None);
}

/// R3 前半（umdl）：模型路径经元数据行落到 UnitData 底表的 file 列。
/// 语料锁：步兵与大法师的路径都是社区公知的引擎原路径
#[test]
fn unit_model_paths_resolve_via_umdl() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let footman = game.unit_model(b"hfoo").unwrap().expect("步兵有模型路径");
    assert!(
        footman.eq_ignore_ascii_case(r"units\human\footman\footman.mdx"),
        "步兵模型路径不合预期：{footman}"
    );
    let archmage = game.unit_model(b"Hamg").unwrap().expect("大法师有模型路径");
    assert!(
        archmage.to_ascii_lowercase().contains("heroarchmage"),
        "大法师模型路径不合预期：{archmage}"
    );
    // 空路径/缺席档：未知 rawcode 返回 None 而不是报错（调用方走降级）
    assert!(game.unit_model(b"zzzz").unwrap().is_none());
}

/// uabi 单位自带技能表（115 刀）：底表 567/812 行带 abilList；
/// hfoo=Adef,Aihn / hrif=Aihn / Hamg=AInv（语料锚）
#[test]
fn unit_native_abilities_from_abillist() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let catalog = game.unit_catalog(None).unwrap();
    assert!(
        catalog.abilities.len() > 500,
        "底表带技能单位存量（实测 567/812）"
    );
    let hfoo = catalog.abilities.get(b"hfoo").expect("hfoo 在表");
    assert_eq!(
        hfoo.iter()
            .map(|a| std::str::from_utf8(a).unwrap())
            .collect::<Vec<_>>(),
        vec!["Adef", "Aihn"],
        "步兵：防御 + 投掷武器"
    );
    let hrif = catalog.abilities.get(b"hrif").expect("hrif");
    assert_eq!(
        hrif.iter()
            .map(|a| std::str::from_utf8(a).unwrap())
            .collect::<Vec<_>>(),
        vec!["Aihn"]
    );
    let hamg = catalog.abilities.get(b"Hamg").expect("Hamg");
    assert_eq!(
        hamg.iter()
            .map(|a| std::str::from_utf8(a).unwrap())
            .collect::<Vec<_>>(),
        vec!["AInv"],
        "大法师出生自带物品栏"
    );
}

/// 回复三键（3.5 余量刀，生效层实证）：hfoo 0.25/s·always、hhou
/// regenType=none、Hamg 英雄 mana 基线 0.01/s
#[test]
fn regen_trio_effective_values() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let catalog = game.unit_catalog(None).unwrap();

    let footman = catalog.units.get(b"hfoo").expect("步兵");
    assert_eq!(footman.hp_regen, 0.25, "uhpr → UnitBalance.regenHP");
    assert_eq!(footman.regen_type, RegenType::Always, "uhrt=always");
    assert_eq!(footman.mana_regen, 0.0, "umpr ' - ' 缺席 → 0");

    let hall = catalog.units.get(b"hhou").expect("城镇大厅");
    assert_eq!(hall.regen_type, RegenType::None, "hhou regenType=none");
    assert_eq!(hall.hp_regen * hall.regen_type.hp_factor(), 0.0, "门后恒 0");

    let archmage = catalog.units.get(b"Hamg").expect("大法师");
    assert_eq!(archmage.hp_regen, 0.25);
    assert_eq!(archmage.mana_regen, 0.01, "umpr → regenMana 英雄基线");
}

/// 武器三态（classify MELEE/RANGED_ATTACKER 真值源，生效层全量实证）：
/// ua1w 真 token 双向分流（normal=近战 / missile 等真 token=远程），
/// '-'/'_'/空与列缺席 = 无武器双 false。全量分布 {双 false:249,
/// 近战:298, 远程:289}——零「双 true」形状；echm 仅攻击二（bit0=0）但
/// ua1w 是真 token，按武器表归远程（奇美拉远程攻击者，与原版一致）。
/// 假设档：ugar 等双武器单位（56 个）按武器一归类——武器二远程不改判，
/// 引擎真判据未逆向，换判据只动 ua1w handler
#[test]
fn weapon_tri_state_for_attacker_classification() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let catalog = game.unit_catalog(None).unwrap();

    let mut neither = 0;
    let mut melee = 0;
    let mut ranged = 0;
    for u in catalog.units.values() {
        match (u.attacks_melee, u.attacks_ranged) {
            (false, false) => neither += 1,
            (true, false) => melee += 1,
            (false, true) => ranged += 1,
            (true, true) => panic!("武器三态不允许双 true"),
        }
    }
    assert_eq!((neither, melee, ranged), (250, 298, 289));

    let get = |id: &[u8; 4]| catalog.units.get(id).expect("在册");
    let (hfoo_m, hfoo_r) = (get(b"hfoo").attacks_melee, get(b"hfoo").attacks_ranged);
    assert_eq!((hfoo_m, hfoo_r), (true, false), "步兵 weapTp1=normal");
    assert_eq!(
        (get(b"hrif").attacks_melee, get(b"hrif").attacks_ranged),
        (false, true),
        "步枪兵 missile"
    );
    assert_eq!(
        (get(b"Hamg").attacks_melee, get(b"Hamg").attacks_ranged),
        (false, true),
        "大法师 missile"
    );
    // 无攻击三态（'-'/缺席 = 双 false；is_ranged 旧口径仍 false，零漂移）
    for id in [b"hwtw", b"hhou", b"nshe"] {
        let u = get(id);
        assert_eq!(
            (u.attacks_melee, u.attacks_ranged),
            (false, false),
            "{} 无武器",
            String::from_utf8_lossy(id)
        );
        assert!(!u.is_ranged);
    }
    assert_eq!(
        (get(b"echm").attacks_melee, get(b"echm").attacks_ranged),
        (false, true),
        "奇美拉仅攻击二仍远程（ua1w 真 token）"
    );
    assert_eq!(
        (get(b"ugar").attacks_melee, get(b"ugar").attacks_ranged),
        (true, false),
        "石像鬼按武器一归类（假设档：武器二远程不改判）"
    );
}

/// 武器目标位（ATTACKS_FLYING/GROUND 码 5/6 真值源，生效层全量实证）：
/// ua1g→targs1 / ua2g→targs2 逗号表含 air/ground token，读面按 weapsOn
/// 生效位门控折算。**hgyr 是门控铁证锚**：weapsOn=1 仅攻击一（targs1
/// 纯 air→对空不对地），targs2 的 ground（炸弹档）惰性不计数——
/// nzep weapsOn=0 双 false（与武器三态无武器同态）。假设档：引擎谓词
/// 是否同样按 weapsOn 门控未逆向（gated 与本表「惰性档不消费」纪律
/// 同源），挂 REA/真机终审
#[test]
fn weapon_targs_gate_flying_ground_classification() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let catalog = game.unit_catalog(None).unwrap();

    let get = |id: &[u8; 4]| catalog.units.get(id).expect("在册");
    // 锚点五单位（底表探针 2026-11-08）
    let g = get(b"hgyr");
    assert_eq!(g.attacks_enabled, 1, "飞行机器仅攻击一生效");
    assert_eq!(
        (g.targs1_flying, g.targs1_ground),
        (true, false),
        "targs1=air"
    );
    assert_eq!(
        (g.targs2_flying, g.targs2_ground),
        (false, true),
        "targs2=ground,…（炸弹档原始位在档）"
    );
    assert_eq!(
        (g.attacks_flying(), g.attacks_ground()),
        (true, false),
        "weapsOn=1 门控：targs2 的 ground 惰性不计数"
    );
    assert_eq!(
        (get(b"hfoo").attacks_flying(), get(b"hfoo").attacks_ground()),
        (false, true),
        "步兵 targs1 无 air"
    );
    assert_eq!(
        (get(b"Hamg").attacks_flying(), get(b"Hamg").attacks_ground()),
        (true, true),
        "大法师 targs1 含 air（远程英雄可对空）"
    );
    assert_eq!(
        (get(b"echm").attacks_flying(), get(b"echm").attacks_ground()),
        (false, true),
        "奇美拉 weapsOn=2 仅攻击二（targs1 惰性）"
    );
    assert_eq!(
        (get(b"ugar").attacks_flying(), get(b"ugar").attacks_ground()),
        (true, true),
        "石像鬼双档生效：air+ground 全真"
    );
    assert_eq!(
        (get(b"nzep").attacks_flying(), get(b"nzep").attacks_ground()),
        (false, false),
        "weapsOn=0 无生效档双 false"
    );

    // 全量分布（底表 836 行）：{双 false, 仅对空, 双真, 仅对地}——
    // 与武器三态分布同源的形状锁
    let mut none = 0;
    let mut fly_only = 0;
    let mut both = 0;
    let mut gnd_only = 0;
    for u in catalog.units.values() {
        match (u.attacks_flying(), u.attacks_ground()) {
            (false, false) => none += 1,
            (true, false) => fly_only += 1,
            (true, true) => both += 1,
            (false, true) => gnd_only += 1,
        }
    }
    eprintln!("targs 门控分布: none={none} fly_only={fly_only} both={both} gnd_only={gnd_only}");
    assert_eq!(
        (none, fly_only, both, gnd_only),
        (251, 6, 267, 313),
        "分布形状锁：总 837 与武器三态一致；fly_only=6（对空特化族）"
    );
}

/// 金价/点值双键（175 刀卖单位链，生效层实证）：ugol → UnitBalance.
/// goldcost（列名全小写）、upoi → **UnitData**.points（表归属易混——
/// 探针定案）。底表锚：hfoo 135/100、英雄 425/100（对战训练费口径）
#[test]
fn gold_cost_and_point_value_load_from_effective_slk() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let catalog = game.unit_catalog(None).unwrap();
    let footman = catalog.units.get(b"hfoo").expect("步兵");
    assert_eq!(footman.gold_cost, 135, "ugol → goldcost");
    assert_eq!(footman.point_value, 100, "upoi → UnitData.points");
    for id in [b"Hamg", b"Hmkg"] {
        let u = catalog.units.get(id).expect("英雄在册");
        assert_eq!(
            u.gold_cost,
            425,
            "{} 英雄训练费",
            String::from_utf8_lossy(id)
        );
        assert_eq!(u.point_value, 100);
    }
    // 无目录行（合成默认）：双 0 诚实降级
    assert_eq!(catalog.units.get(b"zzzz"), None);
}

/// 卖品面语料锁（Profile 段 usei/useu，数据地基刀）：基表酒馆 ntav 卖
/// 8 中立英雄（Nalc 首）、nshp 卖 nbot；基表无任何 Sellitems（DotA
/// 物品店同——走自有库存面，记档）
#[test]
fn sell_lists_from_profile_segments() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return;
    }
    let mut game = GameData::open(&path).unwrap();
    let catalog = game.unit_catalog(None).unwrap();
    let ntav = catalog.sales.get(b"ntav").expect("酒馆卖品表");
    assert_eq!(
        ntav.units,
        vec![*b"Nalc", *b"Ntin", *b"Nfir", *b"Nngs", *b"Nbrn", *b"Npbm", *b"Nplh", *b"Nbst",],
        "基表 ntav Sellunits 8 英雄（Nalc..Nbst）"
    );
    assert!(ntav.items.is_empty(), "酒馆不卖物品");
    let nshp = catalog.sales.get(b"nshp").expect("nshp 卖品表");
    assert_eq!(nshp.units, vec![*b"nbot"], "nshp 卖 nbot");
    assert!(
        catalog.sales.values().any(|s| !s.items.is_empty()),
        "基表原版商店有 Sellitems（普通物品店）"
    );
    assert!(
        catalog.sales.len() >= 10,
        "卖品段覆盖面（基表全种族商店族）"
    );
}
