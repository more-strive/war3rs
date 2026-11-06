//! 学技真径整局 e2e（第二百零六刀：realpush 链级事实二的引擎侧兑现）。
//!
//! 根因（本刀修）：`engine_learn_skill` 旧闸 `cur<1`（册内无此技即拒）把
//! **首学**一并拒掉——而 DotA 英雄出生册恒 {AInv}（192 实证），Q/W/E/R
//! 本该由学技流入册。本测试在真图整局链上验证首学通：进场链（realpush
//! 同机器）→ 宿主面补点（`grant_skill_points`——真图进场后观测技能点 0，
//! 学技前提由编排补）→ `World::apply(Order::LearnSkill)`（w3server 校验
//! 后的同一入口，世界旁路令）→ 桥泵 → `engine_learn_skill` 首学入册 +
//! 消点 + HERO_SKILL 双通道点火；再学一级走升级径。
//!
//! 学的码用底表 `AHbz`（暴风雪，levels=3/reqLevel=1——图内 catalog 底表
//! 合并在册；引擎面不校验英雄归属，原版同口径）。**脚本 handler 反应面
//! 不断言**：DotA X43 类 handler 按自有码表分流，AHbz 不在其列——
//! GetLearnedSkill 上下文由 jassvm 模块测单锁，此处锁真径链路。

use super::{load_bridged_game_with_abilities, MAP};
use w3sim::Order;

/// 底表暴风雪（3 级 / 习得门槛 1——anchor 测试同码）
const ABILITY: i32 = i32::from_be_bytes(*b"AHbz");
const MY_SLOT: u8 = 0;

#[test]
#[ignore = "学技真径整局（release ~12s；进场链 + 两级学习）"]
fn dota_real_player_learns_skill_v1() {
    let Some(mut g) = load_bridged_game_with_abilities() else {
        eprintln!("跳过：缺少 {MAP}");
        return;
    };
    // 与正式 serve 组装同口径：桥泵须持有 levels/reqLevel，缺目录行会
    // 按设计拒绝 LearnSkill（缺数据不放开）。
    let game = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    let mut game_data = w3objdata::GameData::open(&game).expect("打开对象数据");
    let map = w3mpq::Archive::open(MAP).expect("打开 DotA 地图");
    game_data.overlay_map(map);
    let (map_objects, _) =
        w3map::Map::load(&w3mpq::Archive::open(MAP).expect("整图装载")).expect("地图段");
    let abilities = game_data
        .ability_catalog(map_objects.objects.abilities.as_ref())
        .expect("装载技能目录");
    g = g.with_abilities(&abilities);
    g.call("config").expect("config");
    g.call("main").expect("main");
    g.step().expect("聊天注册预热 1");
    g.step().expect("聊天注册预热 2");
    for player in 0..10u8 {
        let native = g.player_layout().native(player).expect("原生玩家槽");
        g.chat(native, "-ap").expect("模式输入");
    }
    let heroes = w3cli::serve::enter_assisted_heroes(&mut g).expect("脚本选人及槽位映射");
    let (seat, hero) = heroes[0];
    assert_eq!(seat, MY_SLOT, "进场链首座 = 近卫 slot 0");
    let hero_w = g.vm().world_id_of(hero).expect("英雄已桥接");

    // 学技前提：真图进场后观测技能点 0（realpush 记档）——编排补 2 点
    // （首学 + 升级各 1）
    let pts = g.vm_mut().grant_skill_points(hero, 2);
    assert!(pts >= 2, "补点后余量（{pts}）");

    // —— 首学：世界旁路令（server 校验后同一入口）→ 桥泵 → 入册 ——
    {
        let mut w = g.world();
        w.apply(Order::LearnSkill {
            unit: hero_w,
            ability: ABILITY,
        })
        .expect("LearnSkill 令受理");
    }
    g.step().expect("泵（学技请求 → engine）");
    assert_eq!(
        g.vm().ability_level(hero, ABILITY),
        1,
        "首学入册 1 级（旧闸 cur<1 已拆）"
    );
    assert_eq!(g.vm_mut().hero_skill_points(hero), pts - 1, "首学消 1 点");

    // —— 升级径：同令再学 → IncUnitAbilityLevel ——
    {
        let mut w = g.world();
        w.apply(Order::LearnSkill {
            unit: hero_w,
            ability: ABILITY,
        })
        .expect("LearnSkill 令受理（升级）");
    }
    g.step().expect("泵（升级请求 → engine）");
    assert_eq!(g.vm().ability_level(hero, ABILITY), 2, "升级径 2 级");
    assert_eq!(g.vm_mut().hero_skill_points(hero), pts - 2, "再消 1 点");

    // —— 余点学尽（点尽即拒；图内 AHbz levels 随 overlay 影子行——
    // 探针实证 4 级模板，不钉图敏感值，自适应学到底）——
    loop {
        let before = g.vm().ability_level(hero, ABILITY);
        {
            let mut w = g.world();
            w.apply(Order::LearnSkill {
                unit: hero_w,
                ability: ABILITY,
            })
            .expect("LearnSkill 令受理");
        }
        g.step().expect("泵");
        if g.vm().ability_level(hero, ABILITY) == before {
            break; // 无点拒：册不再涨
        }
    }
    assert_eq!(g.vm_mut().hero_skill_points(hero), 0, "点尽");

    // —— 满级闸：补 5 点学到真上限（图内 levels 上限，点足方达），
    // 再补点断言不动
    g.vm_mut().grant_skill_points(hero, 5);
    loop {
        let before = g.vm().ability_level(hero, ABILITY);
        {
            let mut w = g.world();
            w.apply(Order::LearnSkill {
                unit: hero_w,
                ability: ABILITY,
            })
            .expect("LearnSkill 令受理");
        }
        g.step().expect("泵");
        if g.vm().ability_level(hero, ABILITY) == before {
            break; // 满级拒：点足而册不再涨
        }
    }
    let capped = g.vm().ability_level(hero, ABILITY);
    assert!(capped >= 3, "图内 AHbz 上限（{capped}）");
    let pts_frozen = g.vm_mut().grant_skill_points(hero, 1);
    {
        let mut w = g.world();
        w.apply(Order::LearnSkill {
            unit: hero_w,
            ability: ABILITY,
        })
        .expect("令仍受理（闸在 engine 侧）");
    }
    g.step().expect("泵（满级拒空转）");
    assert_eq!(
        g.vm().ability_level(hero, ABILITY),
        capped,
        "满级拒：册不变"
    );
    assert_eq!(g.vm_mut().hero_skill_points(hero), pts_frozen, "拒径不消点");
}

/// 属性加点（Aamk「+」）真图链（属性加点刀 e2e）：`Order::LearnSkill`
/// 引擎径逐级学 Aamk 到图内上限（levels 解钳后 =10），合成三围按目录
/// 阶梯**逐级累计**、纯基值分臂不动、满级后拒且不消点。期望值不写死
/// ——按同一份目录的 `hero_attribute_bonus` 自洽断言（数据面真值归
/// objdata 语料锁；本测锁「引擎径 → 五出口挂点 → 三层合成」链本身）
#[test]
fn dota_aamk_attribute_ladder_accumulates() {
    let Some(mut g) = load_bridged_game_with_abilities() else {
        eprintln!("跳过：缺少 {MAP}");
        return;
    };
    let game = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone");
    let mut game_data = w3objdata::GameData::open(&game).expect("打开对象数据");
    let map = w3mpq::Archive::open(MAP).expect("打开 DotA 地图");
    game_data.overlay_map(map);
    let (map_objects, _) =
        w3map::Map::load(&w3mpq::Archive::open(MAP).expect("整图装载")).expect("地图段");
    let abilities = game_data
        .ability_catalog(map_objects.objects.abilities.as_ref())
        .expect("装载技能目录");
    let aamk = abilities
        .abilities
        .get(b"Aamk")
        .expect("Aamk 族行应在目录（图内 levels=10）");
    let ladder: Vec<w3objdata::HeroAttributeBonus> = (1..=u32::from(aamk.levels))
        .map(|lv| aamk.hero_attribute_bonus(lv).expect("Aamk 逐级阶梯应在"))
        .collect();
    assert!(ladder.len() >= 4, "真身 ≥4 级（解钳面，语料锁 10）");

    g = g.with_abilities(&abilities);
    g.call("config").expect("config");
    g.call("main").expect("main");
    g.step().expect("预热 1");
    g.step().expect("预热 2");
    for player in 0..10u8 {
        let native = g.player_layout().native(player).expect("原生玩家槽");
        g.chat(native, "-ap").expect("模式输入");
    }
    let heroes = w3cli::serve::enter_assisted_heroes(&mut g).expect("脚本选人");
    let (_seat, hero) = heroes[0];
    let hero_w = g.vm().world_id_of(hero).expect("英雄已桥接");
    let aamk_code: i32 = i32::from_be_bytes(*b"Aamk");

    let base = g.vm().hero_base_stats(hero).expect("英雄条目在册");
    // 点补足（图内进场 0 点；+12 = 10 级 + 拒径余量）
    let pts = g.vm_mut().grant_skill_points(hero, 12);
    assert!(pts >= 12, "补点后余量（{pts}）");

    // 逐级学：合成 - 基值 == 目录阶梯（str 列；agi/int 列同断——
    // 三列同证「非本列不串」）
    for (i, bonus) in ladder.iter().enumerate() {
        let before = g.vm().ability_level(hero, aamk_code);
        {
            let mut w = g.world();
            w.apply(Order::LearnSkill {
                unit: hero_w,
                ability: aamk_code,
            })
            .expect("LearnSkill 令受理");
        }
        g.step().expect("泵（学技请求 → engine → 五出口挂点）");
        let lv = g.vm().ability_level(hero, aamk_code);
        assert_eq!(lv, before + 1, "Aamk 第 {} 级入册", i + 1);
        let comp = g.vm().hero_stats(hero).expect("合成读数");
        assert_eq!(
            (comp.0 - base.0, comp.1 - base.1, comp.2 - base.2),
            (bonus.strength, bonus.agility, bonus.intelligence),
            "第 {} 级合成三围 = 基值 + 阶梯（累计）",
            i + 1
        );
        assert_eq!(
            g.vm().hero_base_stats(hero),
            Some(base),
            "分臂不动：纯基值与技能层隔离"
        );
    }

    // 满级拒：册/三围/点全冻结
    let frozen = g.vm().hero_stats(hero).expect("冻结前读数");
    let pts_frozen = g.vm_mut().hero_skill_points(hero);
    {
        let mut w = g.world();
        w.apply(Order::LearnSkill {
            unit: hero_w,
            ability: aamk_code,
        })
        .expect("令受理（引擎侧拒）");
    }
    g.step().expect("泵（满级拒空转）");
    assert_eq!(
        g.vm().ability_level(hero, aamk_code),
        ladder.len() as i32,
        "满级拒"
    );
    assert_eq!(g.vm().hero_stats(hero), Some(frozen), "拒径三围不动");
    assert_eq!(g.vm_mut().hero_skill_points(hero), pts_frozen, "拒径不消点");
}
