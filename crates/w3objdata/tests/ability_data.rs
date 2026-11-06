//! 真实语料锁：1.26/1.27 安装（testdata/WarcraftIIIFrozenThrone）的
//! AbilityData.slk 数值锚点——探针定案记录（2026-11-04，799 底表行 /
//! 748 元数据行）。无游戏资产时跳过（仓内惯例）。

use std::path::Path;

use w3objdata::{
    AbilityData, GameData, TARGET_AIR, TARGET_DEBRIS, TARGET_ENEMY, TARGET_GROUND, TARGET_INVU,
    TARGET_NEUTRAL, TARGET_ORGANIC, TARGET_STRUCTURE, TARGET_VULN,
};

fn open() -> Option<GameData> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    if !path.join("war3.mpq").is_file() {
        eprintln!("跳过：缺少游戏资产");
        return None;
    }
    Some(GameData::open(&path).unwrap())
}

/// AHbz 大法师暴风雪：三级英雄技能全档（Cool/Cost/Area/Rng 全平）
#[test]
fn archmage_blizzard_anchor() {
    let Some(mut game) = open() else { return };
    let catalog = game.ability_catalog(None).unwrap();
    assert!(catalog.abilities.len() > 700, "底表 799 行（1.27 实测）");
    assert!(catalog.orphans.is_empty());
    let a = catalog.abilities.get(b"AHbz").expect("AHbz 在底表");
    assert_eq!(
        (a.levels, a.is_hero, a.is_item, a.req_level),
        (3, true, false, 1)
    );
    for lvl in 1..=3 {
        assert_eq!(a.cooldown(lvl), Some(6.0), "Cool{lvl}=6");
        assert_eq!(a.mana_cost(lvl), Some(75.0), "Cost{lvl}=75");
        assert_eq!(a.area(lvl), Some(200.0), "Area{lvl}=200");
        assert_eq!(a.cast_range(lvl), Some(800.0), "Rng{lvl}=800");
    }
    assert_eq!(a.cooldown(4), None, "levels=3 门控");
    // SLK 常带 levels 外模板值（Cool4=6 实测）——门控挡在取值器
    assert_eq!(a.cooldowns[3], Some(6.0), "模板值如实入槽，门控消费");
    // BuffID = BHbd,BHbz（减速+伤害双 buff，逐级同表）
    assert_eq!(a.buff_ids(1).len(), 2);
    assert_eq!(a.buff_ids(1)[0], *b"BHbd");
    assert_eq!(a.buff_ids(1)[1], *b"BHbz");
}

/// AHtb 山丘风暴之锤：Dur/HeroDur 双轨铁证（非英雄 5s/英雄 3s）+ 目标语表
#[test]
fn mountain_king_storm_bolt_anchor() {
    let Some(mut game) = open() else { return };
    let catalog = game.ability_catalog(None).unwrap();
    let a: &AbilityData = catalog.abilities.get(b"AHtb").expect("AHtb 在底表");
    assert_eq!((a.levels, a.is_hero), (3, true));
    for lvl in 1..=3 {
        assert_eq!(a.cooldown(lvl), Some(9.0));
        assert_eq!(a.mana_cost(lvl), Some(75.0));
        assert_eq!(a.cast_range(lvl), Some(600.0));
        assert_eq!(
            a.buff_duration(lvl, false),
            Some(5.0),
            "Dur=5（非英雄眩晕）"
        );
        assert_eq!(
            a.buff_duration(lvl, true),
            Some(3.0),
            "HeroDur=3（英雄眩晕）"
        );
    }
    assert_eq!(a.area(1), None, "Area 全线 '-'——缺席非零");
    let t = a.targets(1);
    for flag in [
        TARGET_AIR,
        TARGET_GROUND,
        TARGET_DEBRIS,
        TARGET_ENEMY,
        TARGET_NEUTRAL,
        TARGET_ORGANIC,
    ] {
        assert!(t.has(flag), "targs 含 {flag:#x}");
    }
    assert!(!t.has(w3objdata::TARGET_HERO));
    assert_eq!(a.buff_ids(1).len(), 1);
    assert_eq!(a.buff_ids(1)[0], *b"BPSE", "BPSE = 眩晕 buff");
    // 施法命令串（3.11b）：aord=Profile 段 Order 键，三包原文铁证
    // [AHtb] Order=thunderbolt——与真图脚本 IssueTargetOrder("thunderbolt")
    // ×31 调用对上
    assert_eq!(
        a.order.as_deref(),
        Some("thunderbolt"),
        "AHtb 施法命令串（Profile 段 Order=）"
    );
}

/// 分级缺席与无射程形状：ACca（creep 腐尸虫群，levels=1）Cool2..4 = "-"；
/// ANca（劈裂攻击被动）Rng 全线缺列；Aclf（乌云）targs=vuln,invu,structure
#[test]
fn absent_levels_and_passive_shapes() {
    let Some(mut game) = open() else { return };
    let catalog = game.ability_catalog(None).unwrap();
    let swarm = catalog.abilities.get(b"ACca").expect("ACca 在底表");
    assert_eq!((swarm.levels, swarm.is_hero), (1, false));
    assert_eq!(swarm.cooldown(1), Some(8.0));
    assert_eq!(swarm.mana_cost(1), Some(100.0));
    assert_eq!(swarm.cooldowns[1], None, "Cool2='-' 缺席记 None");

    let cleave = catalog.abilities.get(b"ANca").expect("ANca 在底表");
    assert_eq!(cleave.levels, 3);
    assert_eq!(cleave.cast_range(1), None, "被动无 Rng 列");
    assert_eq!(cleave.cooldown(1), Some(0.0), "被动零冷却");

    let cloud = catalog.abilities.get(b"Aclf").expect("Aclf 在底表");
    assert_eq!(cloud.levels, 1);
    let t = cloud.targets(1);
    assert!(t.has(TARGET_VULN) && t.has(TARGET_INVU) && t.has(TARGET_STRUCTURE));
}

/// 减速系数（DataA1..4 字面列直读——减速效果码刀）：Aslo/ACsw 基表
/// 0.6 = 移速保留系数（TFT 女妖 Slow -40% 移速铁证）；等级门控；
/// DataA 全技能读列（消费门控在桥侧 order==slow）
#[test]
fn slow_move_factors_from_dataa_columns() {
    let Some(mut game) = open() else { return };
    let catalog = game.ability_catalog(None).unwrap();
    let aslo = catalog.abilities.get(b"Aslo").expect("Aslo 在底表");
    assert_eq!(aslo.move_factor(1), Some(0.6), "TFT 女妖 Slow 保留 60%");
    assert_eq!(
        aslo.attack_factor(1),
        Some(0.25),
        "107 刀攻速侧：DataB=0.25（攻击冷却 ×4）"
    );
    assert_eq!(
        aslo.move_factor(2),
        None,
        "levels=1 门控（DataA2 模板值不取）"
    );
    let acsw = catalog.abilities.get(b"ACsw").expect("ACsw（Slow Creep）");
    assert_eq!(acsw.move_factor(1), Some(0.6), "同族同值");
    // DataA 是全技能共享列（AHbz 的 DataA = 冰雹伤害）——解析面如实读，
    // 消费面由桥侧 order==slow 门控（探针定案：语义按族不同）
    let ahbz = catalog.abilities.get(b"AHbz").expect("AHbz");
    assert!(
        ahbz.move_factor(1).is_some(),
        "DataA 列全技能可读（AHbz=伤害值，桥侧门控不消费）"
    );
}

/// 施法前摇（acas → Cast1..4，106 刀）：底表 AHbz 暴风雪 1.0s（图内
/// DotA overlay 覆盖为 0.5s——探针定案，行为面由桥 e2e 锁）；
/// AHtb 风暴之锤无 Cast 列 = None = 即时（假设档「恒 0」的数据定案）
#[test]
fn cast_points_from_cast_columns() {
    let Some(mut game) = open() else { return };
    let catalog = game.ability_catalog(None).unwrap();
    let ahbz = catalog.abilities.get(b"AHbz").expect("AHbz 在底表");
    for lvl in 1..=3 {
        assert_eq!(ahbz.cast_point(lvl), Some(1.0), "底表暴风雪前摇 1.0s");
    }
    assert_eq!(ahbz.cast_point(4), None, "levels=3 门控");
    let ahtb = catalog.abilities.get(b"AHtb").expect("AHtb 在底表");
    assert!(
        ahtb.cast_point(1).is_none_or(|v| v == 0.0),
        "风暴之锤即时（无列或显式 0——底表实测 Cast1=0.0）"
    );
}

/// 暴击族语料锁（PRD 管线数据半边）：DotA 图内 SLK 影子表 A0BF 直读行
/// （探针定案：w3a 仅标准段 custom=0，A0BF 不在 w3a——真身是影子表行，
/// DataA/B 字面列已流到目录）。四值全档 + **指纹全表唯一命中** +
/// 基表负锚（ACbf=喷火 breathoffire，order 在场即否——本探针的证伪发现）
#[test]
fn dota_crit_row_a0bf_and_fingerprint_uniqueness() {
    let Some(mut game) = open() else { return };
    let map = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x");
    if !map.is_file() {
        eprintln!("跳过：缺地图语料");
        return;
    }
    game.overlay_map(w3mpq::Archive::open(&map).unwrap());
    let catalog = game.ability_catalog(None).unwrap();

    let a0bf = catalog.abilities.get(b"A0BF").expect("A0BF 图内影子行");
    assert!(a0bf.is_crit_family(), "A0BF 过指纹门");
    assert_eq!(a0bf.crit(1), Some((0.2, 2.0)), "20% ×2");
    assert_eq!(a0bf.crit(2), Some((0.25, 4.0)), "25% ×4");
    assert_eq!(a0bf.crit(3), Some((0.3, 6.0)), "30% ×6");
    assert_eq!(a0bf.crit(4), Some((0.35, 8.0)), "35% ×8");

    // 指纹唯一性：整表恰好命中 A0BF 一条（含标准段 w3a 覆盖后的 4373 行）
    let hits: Vec<_> = catalog
        .abilities
        .iter()
        .filter(|(_, a)| a.is_crit_family())
        .map(|(c, _)| *c)
        .collect();
    assert_eq!(hits, [*b"A0BF"], "指纹全表唯一命中（探针同口径复验）");

    // 基表负锚：ACbf 是喷火（order=breathoffire）非暴击——指纹门拒之
    game = w3objdata::GameData::open(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone"),
    )
    .unwrap();
    let base = game.ability_catalog(None).unwrap();
    assert!(
        !base.abilities.get(b"ACbf").unwrap().is_crit_family(),
        "ACbf=breathoffire（DataA=伤害 50），主动面在场即否"
    );
}

/// 商店能力锚（162 刀考古）：Asud=「Sell Unit」（酒馆卖单位标记）/
/// Apit=「Purchase Item」（物品店标记）——1.27 War3Patch 原文实证。
/// 未来商店链（引擎卖单位 269 / 购买 UI）以这两码为挂载点
#[test]
fn shop_ability_code_anchors() {
    let Some(_game) = open() else { return };
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    let arc = w3mpq::Archive::open(dir.join("War3Patch.mpq")).unwrap();
    use w3mpq::VirtualFileSystem as _;
    let bytes = arc.read_file(r"Units\AbilityData.slk").unwrap();
    let slk = w3formats::slk::Slk::parse(&bytes).unwrap();
    let t = slk.by_key();
    let sud = t.get("Asud").expect("Asud 在 TFT 底表");
    assert_eq!(
        sud.get("comments").map(|c| c.as_str()),
        Some("Sell Unit"),
        "Asud = 卖单位（酒馆标记）"
    );
    let pit = t.get("Apit").expect("Apit 在 TFT 底表");
    assert_eq!(
        pit.get("comments").map(|c| c.as_str()),
        Some("Purchase Item"),
        "Apit = 购买物品（物品店标记）"
    );
}

/// HUD 真图标语料锁（aart → Art1..4）：主动技 BTN 前缀、被动技 PASBTN
/// 前缀（2026-11-05 探针：底表 799 行中 484 行带图标）
#[test]
fn ability_art_paths_anchor() {
    let Some(mut game) = open() else { return };
    let catalog = game.ability_catalog(None).unwrap();
    // 主动技：暴风雪（AHbz 四级同图——等级间常同图的语料实证）
    let hbz = catalog.abilities.get(b"AHbz").expect("AHbz");
    for lv in 1..=4 {
        assert_eq!(
            catalog.abilities.get(b"AHbz").unwrap().art(lv),
            Some(r"ReplaceableTextures\CommandButtons\BTNBlizzard.blp"),
            "AHbz Art{lv}"
        );
    }
    assert_eq!(hbz.arts.len(), 4, "四级槽如实入位");
    // 被动技：分裂攻击（ANca）走 PassiveButtons\PASBTN——前缀族差异是
    // 「图标抽取必须按路径原样、不能按 BTN* 猜目录」的语料锚
    assert_eq!(
        catalog.abilities.get(b"ANca").unwrap().art(1),
        Some(r"ReplaceableTextures\PassiveButtons\PASBTNCleavingAttack.blp")
    );
    // 风暴之锤（AHtb）：另一个主动技锚
    assert_eq!(
        catalog.abilities.get(b"AHtb").unwrap().art(1),
        Some(r"ReplaceableTextures\CommandButtons\BTNStormBolt.blp")
    );
}

/// 装备移速族语料锁（第一百八十六刀）：`AIms` 的 DataA1 是**绝对加成**
/// （u/s），与减速族 `Aslo` 的保留系数 0.6 同列不同域——字段必须分开，
/// 否则 +50 会被当成 5000% 加速或被 (0,1] 过滤丢掉。
#[test]
fn item_move_speed_bonus_family_anchor() {
    let Some(mut game) = open() else { return };
    let catalog = game.ability_catalog(None).unwrap();
    // TFT 底表 Aslo（女妖减速）：DataA1 是保留系数，非 AIms 族 → 无加成
    let aslo = catalog.abilities.get(b"Aslo").expect("Aslo 在底表");
    assert_eq!(aslo.code, Some(*b"Aslo"), "底表 alias==code");
    assert_eq!(aslo.item_speed_bonus(1), None, "减速族不得被读成移速");
    assert_eq!(aslo.move_factor(1), Some(0.6), "保留系数面不变");
    // AId5（护甲 +5）：DataA1=5，同样不属移速族
    let aid5 = catalog.abilities.get(b"AId5").expect("AId5 在底表");
    assert_eq!(aid5.code, Some(*b"AIde"));
    assert_eq!(aid5.data_a[0], Some(5.0), "DataA 原值如实入位");
    assert_eq!(aid5.item_speed_bonus(1), None, "护甲族 +5 不是移速加成");
}

/// 真图（DotA 6.83d）AIms 族真值 + `code` 与 alias 可不同（A06G）：
/// 覆盖语义下能力表整表替换为图内 4373 行，语料锚 = 11 个 AIms 行
/// DataA1 ∈ {40,50,55,60,90,91,100,522}，8 件物品引用（见 items 侧）。
#[test]
fn dota_item_move_speed_bonus_anchor() {
    let game_dir =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    let map_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x");
    if !game_dir.join("war3.mpq").is_file() || !map_path.is_file() {
        eprintln!("跳过：游戏资产或地图缺席");
        return;
    }
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(w3mpq::Archive::open(&map_path).unwrap());
    let catalog = game.ability_catalog(None).unwrap();

    // 速度之靴系（+50）：I05Y/I05Z 挂 A05U，I02T 亦挂 A05U
    let boots = catalog.abilities.get(b"A05U").expect("A05U 在图内表");
    assert_eq!(boots.code, Some(*b"AIms"), "行为基座码");
    assert_eq!(boots.item_speed_bonus(1), Some(50.0), "DataA1=50");

    // 档位跨度实证：40 / 60 / 100 / 522（522 = 原版移速上限，冲刺类）
    for (id, want) in [
        (b"A0V0", 40.0),
        (b"A2I9", 60.0),
        (b"A00D", 100.0),
        (b"A0QI", 522.0),
    ] {
        let a = catalog
            .abilities
            .get(id as &[u8; 4])
            .unwrap_or_else(|| panic!("{:?} 在图内表", std::str::from_utf8(id)));
        assert_eq!(
            a.item_speed_bonus(1),
            Some(want),
            "{:?}",
            std::str::from_utf8(id)
        );
    }

    // `code ≠ alias` 铁证：A06G 的基座是护甲加成族 AIde，
    // 名字是「Creep next waypoint」——等级只当路点下标，不是调速
    let wp = catalog.abilities.get(b"A06G").expect("A06G 在图内表");
    assert_eq!(wp.code, Some(*b"AIde"), "alias ≠ code");
    assert_eq!(wp.item_speed_bonus(1), None, "A06G 不是移速能力");
    assert_eq!(wp.data_a[0], None, "图内 A06G 行无 Data 列");
}

/// 第一百八十九刀：装备属性四族的 `code` 门 + DataA1 真值锁。
/// 族与名号双证（`code` 列直读 × `ItemAbilityStrings.txt` 名）：
/// AIat=Item Damage Bonus / AIde=Item Armor Bonus /
/// AIml=Item Life Bonus / AImm=Item Mana Bonus。
/// **反例同锁**：移速族（A05U）在属性面答 None、护甲族在移速面答 None
/// ——同一 DataA1 列跨族语义不同，混读即错
#[test]
fn dota_item_stat_bonus_anchor() {
    let game_dir =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    let map_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x");
    if !game_dir.join("war3.mpq").is_file() || !map_path.is_file() {
        eprintln!("跳过：游戏资产或地图缺席");
        return;
    }
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(w3mpq::Archive::open(&map_path).unwrap());
    let catalog = game.ability_catalog(None).unwrap();

    // 攻击力（AIat）：+9 / +46 两档（I045、I049 的载体码）
    for (id, want) in [(b"AIt9", 9.0), (b"A1HC", 46.0)] {
        let a = catalog
            .abilities
            .get(id as &[u8; 4])
            .unwrap_or_else(|| panic!("{:?} 在图内表", std::str::from_utf8(id)));
        assert_eq!(a.code, Some(*b"AIat"), "{:?} 族", std::str::from_utf8(id));
        let b = a.item_stat_bonus(1).expect("AIat 族有值");
        assert_eq!(b.damage, want, "{:?} DataA1", std::str::from_utf8(id));
        assert_eq!(
            (b.armor, b.max_hp, b.max_mana),
            (0.0, 0.0, 0.0),
            "一族只命中一位"
        );
    }

    // 护甲（AIde）：+10 / +6
    for (id, want) in [(b"AId0", 10.0), (b"A12X", 6.0)] {
        let a = catalog.abilities.get(id as &[u8; 4]).expect("图内表");
        assert_eq!(a.code, Some(*b"AIde"), "{:?} 族", std::str::from_utf8(id));
        assert_eq!(a.item_stat_bonus(1).map(|b| b.armor), Some(want));
    }

    // 生命上限（AIml）：+50 / +450
    for (id, want) in [(b"AIlz", 50.0), (b"A018", 450.0)] {
        let a = catalog.abilities.get(id as &[u8; 4]).expect("图内表");
        assert_eq!(a.code, Some(*b"AIml"), "{:?} 族", std::str::from_utf8(id));
        assert_eq!(a.item_stat_bonus(1).map(|b| b.max_hp), Some(want));
    }

    // 魔法上限（AImm）：+100 / +400
    for (id, want) in [(b"AImz", 100.0), (b"A09M", 400.0)] {
        let a = catalog.abilities.get(id as &[u8; 4]).expect("图内表");
        assert_eq!(a.code, Some(*b"AImm"), "{:?} 族", std::str::from_utf8(id));
        assert_eq!(a.item_stat_bonus(1).map(|b| b.max_mana), Some(want));
    }

    // 跨族反例：移速族不走属性面，护甲族不走移速面
    let boots = catalog.abilities.get(b"A05U").expect("A05U 在图内表");
    assert_eq!(boots.item_stat_bonus(1), None, "AIms 不是属性族");
    let armor = catalog.abilities.get(b"AId0").expect("AId0 在图内表");
    assert_eq!(armor.item_speed_bonus(1), None, "AIde 不是移速族");
}

/// 第一百九十二刀：`AIas` 攻速族锚——DataA1 = **IAS 小数百分比**
/// （0.15 = +15%）。真图（DotA 6.83d `AbilityData.slk`）实测五档：
/// 手套 AIsx 0.15 / 攻速 10% A09I 0.10 / 振奋 A09L 0.55 / 0.8 档 A1GX 0.80
/// / 月华 A2FJ 1.20（物品引用面 18 行，全为正加成）。
///
/// **同列不同域**（与 186/189 同纪律）：`AIms` 的 DataA1 是绝对 u/s、
/// `Aslo` 的是保留系数，都不是百分比——族门挡住跨读，本测三向反例
#[test]
fn dota_item_attack_speed_anchor() {
    let game_dir =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    let map_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x");
    if !game_dir.join("war3.mpq").is_file() || !map_path.is_file() {
        eprintln!("跳过：游戏资产或地图缺席");
        return;
    }
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(w3mpq::Archive::open(&map_path).unwrap());
    let catalog = game.ability_catalog(None).unwrap();

    let a = catalog.abilities.get(b"AIsx").expect("AIsx 在图内表");
    assert_eq!(a.code, Some(*b"AIas"), "AIsx 基座码是 AIas");
    assert_eq!(a.item_attack_speed(1), Some(0.15), "手套 +15%");
    assert_eq!(a.item_attack_speed(2), None, "levels=1 门控");
    for (id, want) in [
        (b"A09I", 0.10),
        (b"A09X", 0.25),
        (b"A09L", 0.55),
        (b"A1GX", 0.80),
        (b"A2FJ", 1.20),
    ] {
        let a = catalog
            .abilities
            .get(id as &[u8; 4])
            .unwrap_or_else(|| panic!("{:?} 在图内表", std::str::from_utf8(id)));
        assert_eq!(a.code, Some(*b"AIas"), "{:?} 族", std::str::from_utf8(id));
        assert_eq!(
            a.item_attack_speed(1),
            Some(want),
            "{:?} DataA1",
            std::str::from_utf8(id)
        );
    }

    // 跨族反例：移速族/护甲族都不是攻速族，攻速族也不走移速面
    let boots = catalog.abilities.get(b"A05U").expect("A05U 在图内表");
    assert_eq!(boots.item_attack_speed(1), None, "AIms 不是攻速族");
    assert_eq!(a.item_speed_bonus(1), None, "AIas 不是移速族");
    // A06G（路点选择器，code=AIde）DataA 全缺——与 189 记档同一反例
    let wp = catalog.abilities.get(b"A06G").expect("A06G 在图内表");
    assert_eq!(wp.item_attack_speed(1), None, "A06G 不是攻速族");
}

/// 第二百零二刀：`AIab` 三围族锚——**槽义定案**（真图名号 × 槽位交叉
/// 铁证）：DataA=敏捷（A016「Item Agility Bonus」只填 A=10）、DataB=智力
/// （A01Q「Item Int Bonus」B=10）、DataC=力量（A00I「Item Strength
/// Bonus」C=25）。基座码自洽：AIa=敏 / AIi=智 / AIs=力 / AIx=全属性。
/// 复合件双锁：S&Y `A0CW`（+16 敏 +16 力）、Manta `A051`（+26 敏
/// +10 智 +10 力）——与 DotA 6.83 面板吻合。**反例同锁**：攻速/移速/
/// 护甲族都答 None——DataB 在减速族是保留系数，跨读即错
#[test]
fn dota_item_attribute_bonus_anchor() {
    let game_dir =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    let map_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x");
    if !game_dir.join("war3.mpq").is_file() || !map_path.is_file() {
        eprintln!("跳过：游戏资产或地图缺席");
        return;
    }
    let mut game = GameData::open(&game_dir).unwrap();
    game.overlay_map(w3mpq::Archive::open(&map_path).unwrap());
    let catalog = game.ability_catalog(None).unwrap();

    // 单围基座（各只填本槽）：AIa1 敏 / AIi1 智 / AIs1 力
    let f = |id: &[u8; 4]| {
        catalog
            .abilities
            .get(id)
            .unwrap_or_else(|| panic!("{:?} 在图内表", std::str::from_utf8(id)))
            .item_attribute_bonus(1)
            .expect("AIab 族有值")
    };
    let b = f(b"AIa1");
    assert_eq!(
        (b.agility, b.intelligence, b.strength),
        (1.0, 0.0, 0.0),
        "AIa1 敏"
    );
    let b = f(b"AIi1");
    assert_eq!(
        (b.agility, b.intelligence, b.strength),
        (0.0, 1.0, 0.0),
        "AIi1 智"
    );
    let b = f(b"AIs1");
    assert_eq!(
        (b.agility, b.intelligence, b.strength),
        (0.0, 0.0, 1.0),
        "AIs1 力"
    );
    // 全属性基座：AIx1 三槽同填
    let b = f(b"AIx1");
    assert_eq!(
        (b.agility, b.intelligence, b.strength),
        (1.0, 1.0, 1.0),
        "AIx1 全"
    );

    // 三向交叉锚（名号 × 槽位——槽义铁证）
    let b = f(b"A016");
    assert_eq!(
        (b.agility, b.intelligence, b.strength),
        (10.0, 0.0, 0.0),
        "A016 敏+10"
    );
    let b = f(b"A01Q");
    assert_eq!(
        (b.agility, b.intelligence, b.strength),
        (0.0, 10.0, 0.0),
        "A01Q 智+10"
    );
    let b = f(b"A00I");
    assert_eq!(
        (b.agility, b.intelligence, b.strength),
        (0.0, 0.0, 25.0),
        "A00I 力+25"
    );

    // 复合件双锁：S&Y（敏 16 + 力 16）、Manta（敏 26 + 智 10 + 力 10）
    let b = f(b"A0CW");
    assert_eq!(
        (b.agility, b.intelligence, b.strength),
        (16.0, 0.0, 16.0),
        "S&Y"
    );
    let b = f(b"A051");
    assert_eq!(
        (b.agility, b.intelligence, b.strength),
        (26.0, 10.0, 10.0),
        "Manta"
    );
    // 「+25 all」行三槽同填
    let b = f(b"A02I");
    assert_eq!(
        (b.agility, b.intelligence, b.strength),
        (25.0, 25.0, 25.0),
        "all+25"
    );

    // levels=1 门控（图内 102 行全 1 级）
    assert_eq!(
        catalog
            .abilities
            .get(b"A02I")
            .unwrap()
            .item_attribute_bonus(2),
        None
    );

    // 跨族反例：攻速（AIas）/移速（AIms）/护甲（AIde）族都不是三围族
    for id in [b"AIsx", b"A05U", b"AId0"] {
        let a = catalog
            .abilities
            .get(id)
            .unwrap_or_else(|| panic!("{:?} 在图内表", std::str::from_utf8(id)));
        assert_eq!(
            a.item_attribute_bonus(1),
            None,
            "{:?} 不是 AIab 族",
            std::str::from_utf8(id)
        );
    }
}
