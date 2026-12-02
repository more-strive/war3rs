//! E-0309 验收后半（超千行落子模块）：static 真档面（`Units\ItemData.slk`／
//! `Units\AbilityData.slk`）、`GetManipulatedItem` 跳表与 vtable 钉值、英雄拾取/丢弃
//! `'AIab'` 联调、JASS 桥 e2e（含物品族有臂/显式边界名单）、物品事件 fire 窗口。
//! 公共装载面（两源 sha256 钉值、`vectors` 解析器、`fourcc` 等）取自父模块。

use super::*;
use war3::jass::slot_kind;
use war3::objdb::{EffectChain, EFFECTIVE_CHAIN};
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::{ItemBucket, TickExecCore, TickExecDomain, TriggerJournalOp};
use war3::world_runtime::hero::attrs::{
    apply_attr_bonus_delta_with_targets, compute_derived_bonuses, get_hero_agi, get_hero_int,
    get_hero_str, HeroAttrBonuses, HeroDerivedTargets,
};
use war3::world_runtime::hero::xp::MiscGameHeroConstants;
use war3::world_runtime::hero::{HeroState, PrimaryAttr};
use war3::world_runtime::item::slk::ItemDataSlk;
use war3::world_runtime::item::{
    manipulated_item_route, ManipulatedItemRoute, CITEM_VTABLE, CITEM_VT_COLLISION_RADIUS,
    CITEM_VT_GET_PLAYER, CITEM_VT_HIDE, CITEM_VT_INIT_FROM_TYPE, CITEM_VT_PLACE, CITEM_VT_POSITION,
    CITEM_VT_SET_LIFE, ITEM_EVENT_PLAYER_DROP, ITEM_EVENT_PLAYER_PICKUP, ITEM_EVENT_PLAYER_USE,
    ITEM_EVENT_UNIT_DROP, ITEM_EVENT_UNIT_PICKUP, ITEM_EVENT_UNIT_USE, MANIPULATED_ITEM_KEYS,
};
use war3::world_runtime::softfloat::soft_add;

// ===== 桥调用辅助 =====

fn int_s(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

fn real_s(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

fn bool_s(b: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(b),
    }
}

fn h_s(h: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: h,
    }
}

/// `core.try_call(name, args)` 的值（native 必须有臂）。
fn call(core: &mut TickExecCore, name: &str, args: &[Slot]) -> i32 {
    core.try_call(name, args)
        .unwrap_or_else(|e| panic!("{name} 应有臂：{e:?}"))
        .value
}

fn real_of(v: i32) -> f32 {
    f32::from_bits(v as u32)
}

/// 最小 `ItemData.slk`（`itemID`/`abilList` 两列）——物品类型 'aiab' 的 abilList='AIab'。
/// 每格一行 `C;X;Y;K`（引擎按首字母分发——`X2;K…` 续行形被静默越过，E-0229）。
fn mini_item_data() -> ItemDataSlk<'static> {
    const SLK: &[u8] = b"ID;PWXL;N;E\r\nB;X2;Y2;D0\r\nC;X1;Y1;K\"itemID\"\r\nC;X2;Y1;K\"abilList\"\r\nC;X1;Y2;K\"aiab\"\r\nC;X2;Y2;K\"AIab\"\r\nE\r\n";
    ItemDataSlk::parse(SLK).expect("parse mini ItemData.slk")
}

/// emu §6 的 'AIab' 向量值（AGI=5/INT=7/STR=11——真字节 `CAbilityAttributeBonus::vt+0x2d4`）。
const AIAB_VEC: bonus::AttributeBonusState = bonus::AttributeBonusState {
    agi_8c: 5,
    int_90: 7,
    str_94: 11,
};

fn hero_of<'a>(core: &'a TickExecCore, unit: i32) -> &'a HeroState {
    core.units()[&unit].hero.as_ref().expect("英雄状态")
}

// ===== s1 static §5：Units\ItemData.slk 真档（覆盖序胜出档／哈希／行列／样本行） =====

const ITEM_DATA_SLK: &[u8] = b"Units\\ItemData.slk";
const ABILITY_DATA_SLK: &[u8] = b"Units\\AbilityData.slk";

#[test]
fn s1_item_data_slk_true_file_and_aiab_load() {
    if !corpus_present() {
        eprintln!("skip: 四档 MPQ 缺席");
        return;
    }
    let st = load_static();
    let t = &st.item_data;
    // 覆盖序读档＝objdb::EffectChain（EFFECTIVE_CHAIN＝War3Patch>War3xLocal>War3x>war3，
    // 首命中胜出——E-0130／E-0229）；胜出档/字节/sha256 对拍 static §5 钉值。
    let mut chain = EffectChain::open(&install_dir()).expect("生效链打开");
    let hit = chain
        .read_effective(ITEM_DATA_SLK)
        .expect("ItemData.slk 在四档之一");
    assert_eq!(
        EFFECTIVE_CHAIN[hit.winner], t.src,
        "胜出档（static §5 src）"
    );
    assert_eq!(hit.bytes.len(), t.size, "字节数");
    assert_eq!(sha256_hex(&hit.bytes), t.sha256, "sha256");
    let doc = ItemDataSlk::parse(&hit.bytes).expect("parse_slk");
    assert_eq!(doc.row_count(), t.rows, "行数");
    assert_eq!(doc.column_count(), t.cols, "列数（含 itemID 键列）");
    let names: Vec<String> = doc.column_names().iter().map(|s| s.to_string()).collect();
    assert_eq!(names, t.column_names, "列名（档序）");
    assert!(!t.samples.is_empty());
    for (id, fields) in &t.samples {
        let row = doc.row(id).unwrap_or_else(|| panic!("缺行 {id}"));
        for (label, want) in fields {
            // 输出标签经探针 `标签={r.get('列名')}` 对映到 SLK 列名（如 gold→goldcost）。
            let col = t
                .sample_columns
                .get(label)
                .unwrap_or_else(|| panic!("探针源缺样本标签 {label}"));
            assert_eq!(
                row.cell_str(col),
                Some(want.as_str()),
                "sample[{id}].{label}({col})"
            );
        }
        let class = fields
            .iter()
            .find(|(k, _)| k == "class")
            .map(|(_, v)| v.clone())
            .unwrap();
        assert_eq!(row.class(), Some(item_class_from_str(Some(&class))));
        let level: i32 = fields
            .iter()
            .find(|(k, _)| k == "Level")
            .map(|(_, v)| v.parse().unwrap())
            .unwrap();
        assert_eq!(row.level(), Some(level));
    }
    // 探针断言对合：`ckng` 的 abilList＝'AIx5'（注意：'AIx5' 与
    // CAbilityAttributeBonus 类的工厂绑定未证——E-0309 U-I2 只闭 'AIab'/'Aamk'）。
    assert_eq!(doc.row("ckng").unwrap().cell_str("abilList"), Some("AIx5"));

    // `Units\AbilityData.slk`（War3Patch.mpq 生效——E-0310 Q1）：按**实例行键**经
    // vt+0x80@0x6f53f5f0 装载体取 DataA1→AGI／DataB1→INT／DataC1→STR（U-I2）。
    // 真档事实（原版文件解析数据）：`'AIab'` 是 `CAbilityAttributeBonus` 的类
    // fourCC（vt+0x1c），**不是**行键——数据行是各实例 alias（其 `code` 列＝
    // `AIab`）；行→类的绑定规则（`code` 列）引擎侧未证，产品由宿主显式登记
    // （`install_bonus_ability`），装载器只按行键取字段。
    let abil = chain
        .read_effective(ABILITY_DATA_SLK)
        .expect("AbilityData.slk");
    let adoc = war3::slk::parse_slk(&abil.bytes).expect("parse AbilityData.slk");
    assert!(
        bonus::load_attribute_bonus_from_slk(&adoc, b"AIab", 1).is_none(),
        "'AIab' 是类 fourCC 非行键——按行键装载不命中"
    );
    let (max_row, max_col) = adoc.extent();
    let cell_text = |col: usize, row: usize| -> Option<String> {
        adoc.cell(col, row)
            .map(|c| String::from_utf8_lossy(c.value).into_owned())
    };
    let col_of = |name: &[u8]| (0..=max_col).find(|&c| adoc.column_name(c) == Some(name));
    let code_col = col_of(b"code").expect("code 列");
    let alias_col = col_of(b"alias").expect("alias 列");
    // 取 code 列＝'AIab' 的首个实例行（只读数据事实；不对具体行下断言）。
    let attr_row: Option<(Vec<u8>, usize)> = (1..=max_row)
        .find(|&r| cell_text(code_col, r).as_deref() == Some("AIab"))
        .map(|r| (cell_text(alias_col, r).expect("alias 格").into_bytes(), r));
    let Some((alias, row)) = attr_row else {
        eprintln!("skip: AbilityData.slk 无 code='AIab' 实例行");
        return;
    };
    // 独立读格对拍（测试侧按行键/列名直接寻址——与产品装载器两次独立寻址）。
    let read = |name: &[u8]| -> Option<f32> {
        col_of(name)
            .and_then(|col| cell_text(col, row))
            .and_then(|t| t.trim_start().parse::<f32>().ok())
    };
    let trunc = |v: Option<f32>| v.map(war3::world_runtime::motion_angle::fixed_trunc);
    let loaded = bonus::load_attribute_bonus_from_slk(&adoc, &alias, 1);
    assert!(loaded.is_some(), "code='AIab' 的实例行须有 DataA1/B1/C1");
    assert_eq!(
        loaded.map(|s| s.agi_8c),
        trunc(read(b"DataA1")),
        "DataA1→[+0x8c](AGI)"
    );
    assert_eq!(
        loaded.map(|s| s.int_90),
        trunc(read(b"DataB1")),
        "DataB1→[+0x90](INT)"
    );
    assert_eq!(
        loaded.map(|s| s.str_94),
        trunc(read(b"DataC1")),
        "DataC1→[+0x94](STR)"
    );
    assert_eq!(
        (
            bonus::ability_bonus_field_name('A', 1),
            bonus::ability_bonus_field_name('B', 1),
            bonus::ability_bonus_field_name('C', 1),
        ),
        (
            "DataA1".to_string(),
            "DataB1".to_string(),
            "DataC1".to_string()
        )
    );
    // 等级后缀随 level（`SStrPrintf("%s%d")`）：level=2 取 DataA2/B2/C2——任一为
    // '-' 占位（非数值）＝不装载。
    assert_eq!(
        bonus::load_attribute_bonus_from_slk(&adoc, &alias, 2).is_some(),
        [b"DataA2".as_slice(), b"DataB2", b"DataC2"]
            .iter()
            .all(|n| read(n).is_some())
    );
    // 'Aamk' 行在档（alias='Aamk'）——其装载字段未证（U-I10）：本刀不落装载。
    assert!(
        (1..=max_row).any(|r| adoc.row_key(r) == Some(b"Aamk")),
        "'Aamk' 行在 AbilityData.slk"
    );
}

// ===== s2 static §1/§3：GetManipulatedItem 跳表与 CItem vtable 钉值 =====

#[test]
fn s2_manipulated_item_route_table_and_vtables() {
    if !corpus_present() {
        eprintln!("skip: 四档 MPQ 缺席");
        return;
    }
    let st = load_static();
    // §3 跳表：六键序＝MANIPULATED_ITEM_KEYS；键→(case, 臂地址)。
    assert_eq!(
        st.manip_routes.iter().map(|r| r.0).collect::<Vec<_>>(),
        MANIPULATED_ITEM_KEYS.to_vec()
    );
    for (key, case, target) in &st.manip_routes {
        let route = manipulated_item_route(*key).unwrap_or_else(|| panic!("键 {key:#x} 应落跳表"));
        assert_eq!(
            (route.case_index(), route.arm_va()),
            (*case, *target),
            "key={key:#x}"
        );
    }
    assert_eq!(
        (
            MANIPULATED_ITEM_KEYS[0],
            MANIPULATED_ITEM_KEYS[1],
            MANIPULATED_ITEM_KEYS[2],
            MANIPULATED_ITEM_KEYS[3],
            MANIPULATED_ITEM_KEYS[4],
            MANIPULATED_ITEM_KEYS[5],
        ),
        (
            ITEM_EVENT_PLAYER_DROP,
            ITEM_EVENT_PLAYER_PICKUP,
            ITEM_EVENT_PLAYER_USE,
            ITEM_EVENT_UNIT_DROP,
            ITEM_EVENT_UNIT_PICKUP,
            ITEM_EVENT_UNIT_USE,
        )
    );
    assert_eq!(
        manipulated_item_route(0x80230),
        Some(ManipulatedItemRoute::Player)
    );
    assert_eq!(
        manipulated_item_route(0x80257),
        Some(ManipulatedItemRoute::Unit)
    );
    assert_eq!(ManipulatedItemRoute::Player.resolver_va(), 0x6f24_8040);
    assert_eq!(ManipulatedItemRoute::Unit.resolver_va(), 0x6f66_78d0);
    // 六枚之外（相邻键／widget 死亡键／死亡双桶键）不落跳表。
    for key in [
        0x8022f, 0x80233, 0x80254, 0x80258, 0x80259, 0x80214, 0x80235, 0,
    ] {
        assert_eq!(manipulated_item_route(key), None, "key={key:#x}");
    }
    // §1 vtable：三类 vtable 与 CItem 七槽体地址。
    for (name, vt) in &st.vtables {
        let want = match name.as_str() {
            "CItem" => CITEM_VTABLE,
            "CAbilityInventory" => war3::world_runtime::item::inventory::AINV_VTABLE,
            "CItemPool" => war3::world_runtime::item::pool::CITEMPOOL_VTABLE,
            other => panic!("未登记类 {other}"),
        };
        assert_eq!(*vt, want, "{name} vtable");
    }
    assert_eq!(st.vtables.len(), 3);
    assert_eq!(st.citem_vt_slots.len(), 7);
    for (slot, va) in &st.citem_vt_slots {
        let off = u32::from_str_radix(
            slot.split_once("vt+0x")
                .unwrap()
                .1
                .split(|c: char| !c.is_ascii_hexdigit())
                .next()
                .unwrap(),
            16,
        )
        .unwrap();
        let want = match off {
            0x64 => CITEM_VT_GET_PLAYER,
            0x84 => CITEM_VT_HIDE,
            0xb8 => CITEM_VT_POSITION,
            0x124 => CITEM_VT_SET_LIFE,
            0x16c => CITEM_VT_COLLISION_RADIUS,
            0x180 => CITEM_VT_PLACE,
            0x1ac => CITEM_VT_INIT_FROM_TYPE,
            other => panic!("未登记槽 {slot}（+{other:#x}）"),
        };
        assert_eq!(*va, want, "{slot}");
    }
}

// ===== 联调：英雄拾取/丢弃 'AIab' 物品→三围读写与 8 项衍生刷新（E-0309 I5＋E-0308 Q3） =====

#[test]
fn hero_pickup_drop_aiab_refreshes_attrs_and_derived() {
    let mut core = TickExecCore::new();
    let c = MiscGameHeroConstants::default();
    core.install_item_data(&mini_item_data());
    core.install_bonus_ability(
        bonus::FOURCC_AIAB,
        bonus::BonusAbility::AttributeBonus(AIAB_VEC),
    );
    let p0 = call(&mut core, "Player", &[int_s(0)]);
    let hero = call(
        &mut core,
        "CreateUnit",
        &[
            h_s(p0),
            int_s(fourcc(b"Hamg") as i32),
            real_s(0.0),
            real_s(0.0),
            real_s(0.0),
        ],
    );
    // 基础三围 14/17/19（E-0308 V4 的 Hamg 基值；主属性 Str，Lv1）。
    call(
        &mut core,
        "SetHeroStr",
        &[h_s(hero), int_s(14), bool_s(true)],
    );
    call(
        &mut core,
        "SetHeroAgi",
        &[h_s(hero), int_s(17), bool_s(false)],
    );
    call(
        &mut core,
        "SetHeroInt",
        &[h_s(hero), int_s(19), bool_s(true)],
    );
    assert_eq!(
        call(&mut core, "GetHeroStr", &[h_s(hero), bool_s(true)]),
        14
    );
    assert!(core.unit_attach_inventory(hero, AbilityInventory::new(6, 6.0)));

    // 拾取前 8 项衍生缓存（E-0308 V4 公式：输入=基础三围，handicap 1.0）。
    let before = hero_of(&core, hero).derived_cache;
    let direct_before = {
        let mut h = HeroState::new_default(PrimaryAttr::Str, 14, 17, 19, 1.8, 1.0, 3.2);
        h.level_0based = 0;
        compute_derived_bonuses(&h, &c, 1.0)
    };
    assert_eq!(before.primary_attack as i32, 14);
    assert_eq!(before.str_max_life, 350.0, "25·14");
    assert_eq!(before.int_max_mana, 285.0, "15·19");
    assert_eq!(
        before.str_life_regen.to_bits(),
        direct_before.str_life_regen_bonus.to_bits()
    );
    assert_eq!(
        before.agi_defense.to_bits(),
        direct_before.agi_defense_bonus.to_bits()
    );
    assert_eq!(
        before.agi_attack_speed.to_bits(),
        direct_before.agi_attack_speed_bonus.to_bits()
    );
    assert_eq!(
        before.int_mana_regen.to_bits(),
        direct_before.int_mana_regen_bonus.to_bits()
    );
    assert_eq!(before.agi_move_speed, 0.0, "AgiMoveBonus=0.0");

    // 拾取 'AIab'（STR+11/AGI+5/INT+7——emu §6 向量值）。
    let it = call(
        &mut core,
        "UnitAddItemById",
        &[h_s(hero), int_s(fourcc(b"aiab") as i32)],
    );
    assert_ne!(it, 0, "入槽成功返物品句柄");
    assert_eq!(
        core.hero_attr_bonuses(hero),
        HeroAttrBonuses {
            str_bonus: 11,
            agi_bonus: 5,
            int_bonus: 7
        }
    );
    assert_eq!(
        call(&mut core, "GetHeroStr", &[h_s(hero), bool_s(true)]),
        25,
        "含绿字"
    );
    assert_eq!(
        call(&mut core, "GetHeroStr", &[h_s(hero), bool_s(false)]),
        14,
        "扣回绿字"
    );
    assert_eq!(
        call(&mut core, "GetHeroAgi", &[h_s(hero), bool_s(true)]),
        22
    );
    assert_eq!(
        call(&mut core, "GetHeroAgi", &[h_s(hero), bool_s(false)]),
        17
    );
    assert_eq!(
        call(&mut core, "GetHeroInt", &[h_s(hero), bool_s(true)]),
        26
    );
    assert_eq!(
        call(&mut core, "GetHeroInt", &[h_s(hero), bool_s(false)]),
        19
    );
    // 入槽即挂载：CItem_Activate 写持有者＋4 槽 abilList 首槽='AIab'＋隐藏地面实体；
    // 非 powerup 入槽不自动发 PICKUP（发射站未取＝U-I11）。
    let rec = &core.items()[&it];
    assert!(rec.is_owned());
    assert_eq!(rec.ability_count_98, 1);
    assert_eq!(rec.abilities_9c[0], bonus::FOURCC_AIAB);
    assert!(rec.ground_entity_hidden);
    assert_ne!(
        rec.flags_20 & ITEM_FLAG_PICKED_UP_ONCE,
        0,
        "[item+0x20] |= 0x100"
    );
    assert!(core.item_events().is_empty());
    // 8 项衍生实时刷新：以含绿字的三围 25/22/26 重算（整数事实＋逐位＝公式直算）。
    let after = hero_of(&core, hero).derived_cache;
    let direct_after = {
        let mut h = HeroState::new_default(PrimaryAttr::Str, 25, 22, 26, 1.8, 1.0, 3.2);
        h.level_0based = 0;
        compute_derived_bonuses(&h, &c, 1.0)
    };
    assert_eq!(after.primary_attack as i32, 25);
    assert_eq!(after.str_max_life, 625.0, "25·25");
    assert_eq!(after.int_max_mana, 390.0, "15·26");
    assert_eq!(
        after.str_life_regen.to_bits(),
        direct_after.str_life_regen_bonus.to_bits()
    );
    assert_eq!(
        after.agi_defense.to_bits(),
        direct_after.agi_defense_bonus.to_bits()
    );
    assert_eq!(
        after.agi_attack_speed.to_bits(),
        direct_after.agi_attack_speed_bonus.to_bits()
    );
    assert_eq!(
        after.agi_move_speed.to_bits(),
        direct_after.agi_move_speed_bonus.to_bits()
    );
    assert_eq!(
        after.int_mana_regen.to_bits(),
        direct_after.int_mana_regen_bonus.to_bits()
    );
    assert_eq!(after.str_max_life - before.str_max_life, 275.0, "25·ΔSTR");
    assert_eq!(after.int_max_mana - before.int_max_mana, 105.0, "15·ΔINT");
    assert_eq!(
        after.primary_attack as i32 - before.primary_attack as i32,
        11,
        "主属性 Str"
    );

    // 丢弃：Unit_RemoveItem→AInv_RemoveItem→CItem_Detach（发 DROP）→落地于单位位置；
    // 三围绿字扣回，8 项衍生缓存恢复到拾取前逐位相等。
    assert!(core.unit_remove_item(hero, it));
    assert_eq!(
        call(&mut core, "GetHeroStr", &[h_s(hero), bool_s(true)]),
        14
    );
    assert_eq!(core.hero_attr_bonuses(hero), HeroAttrBonuses::default());
    assert_eq!(
        hero_of(&core, hero).derived_cache,
        before,
        "丢弃后 8 项逐位复原"
    );
    assert_eq!(core.item_events().len(), 1);
    assert_eq!(
        core.item_events()[0].keys,
        [ITEM_EVENT_PLAYER_DROP, ITEM_EVENT_UNIT_DROP]
    );
    assert!(!core.items()[&it].is_owned());
    assert_eq!(core.items()[&it].ability_count_98, 0);
    assert_eq!(
        (core.items()[&it].x, core.items()[&it].y),
        (0.0, 0.0),
        "落地于单位位置"
    );
    assert!(!core.unit_remove_item(hero, it), "已不在库");

    // 再拾取后 SetHeroStr(u, 20, true)：保留绿字（E-0308 Q3 事实 2 同构——
    // delta=val−GetHeroStr(0) 只加到基础槽）。
    let it2 = call(
        &mut core,
        "UnitAddItemById",
        &[h_s(hero), int_s(fourcc(b"aiab") as i32)],
    );
    assert_ne!(it2, 0);
    call(
        &mut core,
        "SetHeroStr",
        &[h_s(hero), int_s(20), bool_s(true)],
    );
    assert_eq!(
        call(&mut core, "GetHeroStr", &[h_s(hero), bool_s(false)]),
        20
    );
    assert_eq!(
        call(&mut core, "GetHeroStr", &[h_s(hero), bool_s(true)]),
        31
    );
    // 绿字注入的显式 targets 形（permanent=true→mode=2 同幅增减，E-0308 Q3 事实 4）。
    // 缓存先同步到拾取前态（注入走增量差值：delta=new−cached）——零增量注入一次。
    let mut h = HeroState::new_default(PrimaryAttr::Str, 14, 17, 19, 1.8, 1.0, 3.2);
    apply_attr_bonus_delta_with_targets(
        &mut h,
        HeroAttrBonuses::default(),
        true,
        false,
        &c,
        1.0,
        &mut HeroDerivedTargets::default(),
    );
    assert_eq!(h.derived_cache, before, "零增量注入后缓存＝拾取前态");
    let mut targets = HeroDerivedTargets {
        life: 300.0,
        max_life: 600.0,
        mana: 100.0,
        max_mana: 200.0,
        ..HeroDerivedTargets::default()
    };
    apply_attr_bonus_delta_with_targets(
        &mut h,
        HeroAttrBonuses {
            str_bonus: 11,
            agi_bonus: 5,
            int_bonus: 7,
        },
        true,
        false,
        &c,
        1.0,
        &mut targets,
    );
    assert_eq!(
        (targets.life, targets.max_life),
        (575.0, 875.0),
        "mode=2：max+275 且 cur+275"
    );
    assert_eq!(
        (targets.mana, targets.max_mana),
        (205.0, 305.0),
        "mode=2：max+105 且 cur+105"
    );
    assert_eq!(
        (
            get_hero_str(&h, true, HeroAttrBonuses::default()),
            get_hero_str(
                &h,
                false,
                HeroAttrBonuses {
                    str_bonus: 11,
                    ..HeroAttrBonuses::default()
                }
            )
        ),
        (25, 14)
    );
    assert_eq!(h.derived_cache, after, "缓存刷新与无 targets 形一致");
    let _ = (
        get_hero_agi(&h, true, HeroAttrBonuses::default()),
        get_hero_int(&h, true, HeroAttrBonuses::default()),
    );
}

// ===== JASS 桥 e2e：物品对象读写／库存入槽门控／物品池／显式拒／有臂名单 =====

/// 入桥 19 名（依据 E-0309：native 体在证据档逐名给出——★核有真字节向量者
/// `SetItemCharges`/`UnitAddItemById`/`ItemPoolAddItemType`/`ItemPoolRemoveItemType`）。
const BRIDGED: &[&str] = &[
    "CreateItem",
    "RemoveItem",
    "GetItemX",
    "GetItemY",
    "GetItemTypeId",
    "GetItemUserData",
    "GetItemCharges",
    "SetItemCharges",
    "IsItemVisible",
    "IsItemInvulnerable",
    "IsItemPowerup",
    "IsItemOwned",
    "IsItemPawnable",
    "SetItemDropOnDeath",
    "SetItemDroppable",
    "GetManipulatedItem",
    "UnitAddItemById",
    "ItemPoolAddItemType",
    "ItemPoolRemoveItemType",
];

/// 显式拒 3 名（具名臂；锚＝未取证体：`PlaceRandomItem`→`0x6f8806a0`〔U-I8〕、
/// `ChooseRandomItem/Ex`→`0x6f639b20`〔U-I9〕）。
const EXPLICIT_REJECT: &[(&str, u32)] = &[
    ("PlaceRandomItem", 0x6f88_06a0),
    ("ChooseRandomItem", 0x6f63_9b20),
    ("ChooseRandomItemEx", 0x6f63_9b20),
];

/// 不入桥（依据 E-0309：native **入口体**不在证据档内——只登记其核函数或未登记；
/// U-I3/U-I6/U-I11/U-I13 沿留）：落 `tick_exec` catch-all「实现体未取证」。
/// 其中 `UnitRemoveItem` 的核已落 Rust 面（`TickExecCore::unit_remove_item`）。
const NOT_BRIDGED: &[&str] = &[
    "CreateItemPool",
    "DestroyItemPool",
    "UnitAddItem",
    "UnitAddItemToSlotById",
    "UnitRemoveItem",
    "UnitRemoveItemFromSlot",
    "UnitHasItem",
    "UnitItemInSlot",
    "UnitUseItem",
    "UnitUseItemPoint",
    "UnitUseItemTarget",
    "UnitDropItemPoint",
    "UnitDropItemSlot",
    "UnitDropItemTarget",
    "SetItemPosition",
    "SetItemUserData",
    "SetItemVisible",
    "SetItemInvulnerable",
    "SetItemPawnable",
    "SetItemPlayer",
    "SetItemDropID",
    "GetItemLevel",
    "GetItemType",
    "GetItemPlayer",
    "IsItemSellable",
    "AddItemToStock",
    "AddItemToAllStock",
    "RemoveItemFromStock",
    "RemoveItemFromAllStock",
    "EnumItemsInRect",
    "GetEnumItem",
];

/// 空参桥级分类（与 `native_coverage_audit_e0211` 同口径）。
fn probe_class(core: &mut TickExecCore, name: &str) -> &'static str {
    match core.try_call(name, &[]) {
        Ok(_) => "ArmedOk",
        Err(e) => {
            if e.what.contains("不在注册表") {
                "NotInTable"
            } else if e.what.contains("实现体未取证") || e.what.contains("仅 AI 块注册") {
                "TableUnsupported"
            } else {
                "ArmedReject"
            }
        }
    }
}

#[test]
fn jass_bridge_item_natives_e2e() {
    let mut core = TickExecCore::new();
    core.install_item_data(&mini_item_data());
    core.install_bonus_ability(
        bonus::FOURCC_AIAB,
        bonus::BonusAbility::AttributeBonus(AIAB_VEC),
    );
    let p0 = call(&mut core, "Player", &[int_s(0)]);
    let hero = call(
        &mut core,
        "CreateUnit",
        &[
            h_s(p0),
            int_s(fourcc(b"Hamg") as i32),
            real_s(0.0),
            real_s(0.0),
            real_s(0.0),
        ],
    );
    assert!(core.unit_attach_inventory(hero, AbilityInventory::new(6, 6.0)));

    // CreateItem@0x6f1de200＋读侧五名（CreateItem_core 的装载规则未证＝U-I5：
    // 标志位零初值；abilList 取 ItemData 登记串）。
    let it = call(
        &mut core,
        "CreateItem",
        &[int_s(fourcc(b"aiab") as i32), real_s(100.0), real_s(-200.0)],
    );
    assert_ne!(it, 0);
    assert_eq!(real_of(call(&mut core, "GetItemX", &[h_s(it)])), 100.0);
    assert_eq!(real_of(call(&mut core, "GetItemY", &[h_s(it)])), -200.0);
    assert_eq!(
        call(&mut core, "GetItemTypeId", &[h_s(it)]) as u32,
        fourcc(b"aiab")
    );
    assert_eq!(call(&mut core, "GetItemUserData", &[h_s(it)]), 0);
    assert_eq!(call(&mut core, "GetItemCharges", &[h_s(it)]), 0);
    assert_eq!(core.items()[&it].flags_20, 0);
    assert_eq!(core.items()[&it].abil_list, "AIab");
    // SetItemCharges@0x6f1f5b50（★）：正数清哨兵，<=0 夹紧并置哨兵。
    call(&mut core, "SetItemCharges", &[h_s(it), int_s(3)]);
    assert_eq!(call(&mut core, "GetItemCharges", &[h_s(it)]), 3);
    assert_eq!(core.items()[&it].flags_20 & ITEM_FLAG_ZERO_CHARGES, 0);
    call(&mut core, "SetItemCharges", &[h_s(it), int_s(-1)]);
    assert_eq!(call(&mut core, "GetItemCharges", &[h_s(it)]), 0);
    assert_ne!(core.items()[&it].flags_20 & ITEM_FLAG_ZERO_CHARGES, 0);
    // 位读五名。
    assert_eq!(call(&mut core, "IsItemVisible", &[h_s(it)]), 1);
    assert_eq!(call(&mut core, "IsItemInvulnerable", &[h_s(it)]), 0);
    assert_eq!(call(&mut core, "IsItemPowerup", &[h_s(it)]), 0);
    assert_eq!(call(&mut core, "IsItemOwned", &[h_s(it)]), 0);
    assert_eq!(call(&mut core, "IsItemPawnable", &[h_s(it)]), 0);
    // 位写两名：置位／清位互不串扰。
    call(&mut core, "SetItemDroppable", &[h_s(it), bool_s(true)]);
    assert_ne!(core.items()[&it].flags_20 & ITEM_FLAG_DROPPABLE, 0);
    call(&mut core, "SetItemDropOnDeath", &[h_s(it), bool_s(true)]);
    assert_ne!(core.items()[&it].flags_20 & ITEM_FLAG_DROP_ON_DEATH, 0);
    assert_eq!(call(&mut core, "IsItemPawnable", &[h_s(it)]), 0);
    call(&mut core, "SetItemDroppable", &[h_s(it), bool_s(false)]);
    call(&mut core, "SetItemDropOnDeath", &[h_s(it), bool_s(false)]);
    assert_eq!(
        core.items()[&it].flags_20 & (ITEM_FLAG_DROPPABLE | ITEM_FLAG_DROP_ON_DEATH),
        0
    );
    // 句柄 miss：读侧 0、写侧静默。
    assert_eq!(call(&mut core, "GetItemTypeId", &[h_s(0)]), 0);
    assert_eq!(call(&mut core, "IsItemVisible", &[h_s(0)]), 0);
    call(&mut core, "SetItemCharges", &[h_s(0), int_s(9)]);

    // UnitAddItemById@0x6f1fa700（E-0253 §3 体）：位置读→创建→双门→|=0x100→Unit_AddItem。
    let it2 = call(
        &mut core,
        "UnitAddItemById",
        &[h_s(hero), int_s(fourcc(b"aiab") as i32)],
    );
    assert_ne!(it2, 0);
    assert_ne!(it2, it);
    assert!(core.items()[&it2].is_owned());
    assert_eq!(
        (core.items()[&it2].x, core.items()[&it2].y),
        (0.0, 0.0),
        "创建于单位位置"
    );
    assert_eq!(
        call(&mut core, "GetHeroStr", &[h_s(hero), bool_s(true)]),
        11
    );
    assert_eq!(
        call(&mut core, "GetHeroStr", &[h_s(hero), bool_s(false)]),
        0
    );
    // 满库：6 件后第 7 件返 0（物品创建先于门——E-0253 字面：留在地面）。
    for _ in 0..5 {
        assert_ne!(
            call(
                &mut core,
                "UnitAddItemById",
                &[h_s(hero), int_s(fourcc(b"aiab") as i32)]
            ),
            0
        );
    }
    let ground = core.items().len();
    assert_eq!(
        call(
            &mut core,
            "UnitAddItemById",
            &[h_s(hero), int_s(fourcc(b"aiab") as i32)]
        ),
        0
    );
    assert_eq!(core.items().len(), ground + 1);
    assert_eq!(
        call(&mut core, "GetHeroStr", &[h_s(hero), bool_s(true)]),
        66,
        "6×11"
    );
    // 死亡位（[unit+0x5c]&0x100）→ 0x98 拒。
    core.set_unit_flags_5c(hero, 0x100);
    assert_eq!(
        call(
            &mut core,
            "UnitAddItemById",
            &[h_s(hero), int_s(fourcc(b"aiab") as i32)]
        ),
        0
    );
    core.set_unit_flags_5c(hero, 0);
    // 无库存单位：Unit_HasInventory 假 → 0；单位句柄 miss：unit 解析 null → 0。
    let foot = call(
        &mut core,
        "CreateUnit",
        &[
            h_s(p0),
            int_s(fourcc(b"hfoo") as i32),
            real_s(0.0),
            real_s(0.0),
            real_s(0.0),
        ],
    );
    let before_foot = core.items().len();
    assert_eq!(
        call(
            &mut core,
            "UnitAddItemById",
            &[h_s(foot), int_s(fourcc(b"aiab") as i32)]
        ),
        0
    );
    assert_eq!(
        call(
            &mut core,
            "UnitAddItemById",
            &[h_s(0), int_s(fourcc(b"aiab") as i32)]
        ),
        0
    );
    assert_eq!(
        core.items().len(),
        before_foot + 1,
        "无库存单位：创建先于门"
    );
    // Rust 面丢弃：扣回绿字、发 DROP。
    assert!(core.unit_remove_item(hero, it2));
    assert_eq!(
        call(&mut core, "GetHeroStr", &[h_s(hero), bool_s(true)]),
        55,
        "5×11"
    );

    // 物品池：Add（emu §7 序：ckng 1.5／phea 2.5／ckng 覆写 4.0）。
    let pool = core.item_pool_create();
    let (ckng, phea) = (fourcc(b"ckng") as i32, fourcc(b"phea") as i32);
    call(
        &mut core,
        "ItemPoolAddItemType",
        &[h_s(pool), int_s(ckng), real_s(1.5)],
    );
    call(
        &mut core,
        "ItemPoolAddItemType",
        &[h_s(pool), int_s(phea), real_s(2.5)],
    );
    call(
        &mut core,
        "ItemPoolAddItemType",
        &[h_s(pool), int_s(ckng), real_s(4.0)],
    );
    let entries = core.item_pools()[&pool].entries().to_vec();
    assert_eq!(entries[0].item_id, fourcc(b"ckng"));
    assert_eq!(entries[0].weight.to_bits(), 4.0f32.to_bits());
    assert_eq!(entries[1].item_id, fourcc(b"phea"));
    assert_eq!(entries[1].weight.to_bits(), 2.5f32.to_bits());
    assert_eq!(
        core.item_pools()[&pool].total_weight().to_bits(),
        soft_add(4.0, 2.5).to_bits()
    );
    // 显式阈值抽取（U-I8：生成体未取证——r 由调用方给定）：r=4.0 严格大于边界→phea。
    let picked = core.place_random_item_with(pool, 7.0, 8.0, 4.0);
    assert_ne!(picked, 0);
    assert_eq!(core.items()[&picked].type_id_30, fourcc(b"phea"));
    assert_eq!(
        (core.items()[&picked].x, core.items()[&picked].y),
        (7.0, 8.0)
    );
    assert_eq!(
        core.place_random_item_with(0, 0.0, 0.0, 0.0),
        0,
        "池句柄 miss→0"
    );
    call(
        &mut core,
        "ItemPoolRemoveItemType",
        &[h_s(pool), int_s(ckng)],
    );
    assert_eq!(core.item_pools()[&pool].len(), 1);
    assert_eq!(
        core.item_pools()[&pool].entries()[0].item_id,
        fourcc(b"phea")
    );
    call(
        &mut core,
        "ItemPoolAddItemType",
        &[h_s(0), int_s(ckng), real_s(1.0)],
    );

    // GetManipulatedItem@0x6f1e32e0：fire 窗口外＝结构化拒；六键内读被操作物品槽。
    let e = core.try_call("GetManipulatedItem", &[]).unwrap_err();
    assert_eq!(e.anchor, 0x6f1e_32e0);
    core.set_event_ctx(0x80256, hero);
    let e = core.try_call("GetManipulatedItem", &[]).unwrap_err();
    assert_eq!(e.anchor, 0x6f1e_32e0, "键在六键内但被操作物品槽缺席");
    core.set_event_ctx_item(Some(it));
    assert_eq!(
        call(&mut core, "GetManipulatedItem", &[]),
        it,
        "0x80256 Pickup 单位键"
    );
    core.set_event_ctx(0x80230, hero);
    assert_eq!(
        call(&mut core, "GetManipulatedItem", &[]),
        it,
        "0x80230 Drop 玩家键"
    );
    core.set_event_ctx(0x80232, hero);
    assert_eq!(
        call(&mut core, "GetManipulatedItem", &[]),
        it,
        "0x80232 Use 玩家键"
    );
    core.set_event_ctx(0x80257, hero);
    assert_eq!(
        call(&mut core, "GetManipulatedItem", &[]),
        it,
        "0x80257 Use 单位键"
    );
    for key in [0x80235u32, 0x80214, 0x80259, 0x80222] {
        core.set_event_ctx(key, hero);
        let e = core.try_call("GetManipulatedItem", &[]).unwrap_err();
        assert_eq!(e.anchor, 0x6f1e_32e0, "键 {key:#x} 在跳表外");
    }
    // 显式拒三名的锚。
    for (name, anchor) in EXPLICIT_REJECT {
        let e = core.try_call(name, &[]).unwrap_err();
        assert_eq!(e.anchor, *anchor, "{name}");
    }
    // RemoveItem@0x6f1f2d00：vt+0x84()→vt+0x124(&0.0f)——产品＝销毁旗。
    call(&mut core, "RemoveItem", &[h_s(it)]);
    assert!(core.items()[&it].destroyed);
    assert_eq!(
        call(&mut core, "GetItemTypeId", &[h_s(it)]) as u32,
        fourcc(b"aiab"),
        "移除后读侧语义未逐＝照旧"
    );

    // 桥级有臂审计（空参探针，独立执行域）：入桥 19 名非 TableUnsupported／NotInTable；
    // 显式边界 32 名全 TableUnsupported（native 入口体未取证）。依据 E-0309（见名单注记）。
    let mut audit = TickExecCore::new();
    for name in BRIDGED {
        let cls = probe_class(&mut audit, name);
        assert!(
            cls == "ArmedOk" || cls == "ArmedReject",
            "{name} 应有臂，得 {cls}"
        );
    }
    for (name, _) in EXPLICIT_REJECT {
        assert_eq!(
            probe_class(&mut audit, name),
            "ArmedReject",
            "{name} 具名拒"
        );
    }
    for name in NOT_BRIDGED {
        assert!(
            war3::jass::native(name).is_some(),
            "{name} 须在 NATIVE_TABLE（1.27）"
        );
        assert_eq!(probe_class(&mut audit, name), "TableUnsupported", "{name}");
    }
}

// ===== 物品事件 fire 窗口：玩家键→单位键两键发射，GetManipulatedItem 在动作体内读回 =====

const ITEM_EVENT_SRC: &str = "\
type trigger extends handle
type unit extends handle
type player extends handle
type item extends handle
globals
    integer trace = 0
    integer got_item = 0
    integer got_unit = 0
endglobals
function ActPickup takes nothing returns nothing
    set trace = trace * 10 + 1
    set got_item = GetManipulatedItem()
    set got_unit = GetTriggerUnit()
endfunction
function ActUse takes nothing returns nothing
    set trace = trace * 10 + 2
    set got_item = GetManipulatedItem()
endfunction
function main takes nothing returns nothing
    local trigger tP = CreateTrigger()
    local trigger tU = CreateTrigger()
    local trigger tUse = CreateTrigger()
    local unit u = CreateUnit(Player(0), 'Hamg', 0.0, 0.0, 0.0)
    call TriggerRegisterPlayerUnitEvent(tP, Player(0), 49, null)
    call TriggerAddAction(tP, function ActPickup)
    call TriggerRegisterUnitEvent(tU, u, 86)
    call TriggerAddAction(tU, function ActPickup)
    call TriggerRegisterPlayerUnitEvent(tUse, Player(0), 50, null)
    call TriggerAddAction(tUse, function ActUse)
endfunction";

#[test]
fn item_event_fire_window_two_keys_and_get_manipulated_item() {
    #[allow(dead_code)]
    #[path = "../../src/script_runtime/compiler.rs"]
    mod compiler;

    use compiler::{compile_unit, CompileOptions, SourceFile};
    use war3::jass::stream::load_stream;
    use war3::script_runtime::boot::{self, CompiledProgram};
    use war3::script_runtime::trigger_events::DispatchOutcome;
    use war3::world_runtime::item::ItemEventKind;

    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let out = compile_unit(
        &[SourceFile {
            name: "t.j",
            text: ITEM_EVENT_SRC,
        }],
        &opts,
    )
    .unwrap();
    assert!(out.unsupported.is_empty(), "{:?}", out.unsupported);
    let loaded =
        load_stream(&out.words, &|k| out.symbol_names.get(k as usize).cloned()).expect("装载遍");
    let program = CompiledProgram {
        words: &out.words,
        loaded: &loaded,
        symbol_names: &out.symbol_names,
    };
    let mut domain = TickExecDomain::new();
    assert!(matches!(
        domain.run_named(&program, "<init>"),
        boot::RunOutcome::Ran { .. }
    ));
    assert!(matches!(
        domain.run_named(&program, "main"),
        boot::RunOutcome::Ran { .. }
    ));
    let unit = *domain.core.units().keys().next().expect("main 造一英雄");
    let item = domain.core.create_item(fourcc(b"aiab") as i32, 0.0, 0.0);
    assert_ne!(item, 0);

    let kinds = |d: &TickExecDomain| -> Vec<&'static str> {
        d.core
            .trigger_journal()
            .iter()
            .map(|e| kind(&e.op))
            .collect()
    };

    // Pickup：玩家键 0x80231（wrapper 0x6f2437b0→fire 核）→单位键 0x80256（单位自桶）。
    let report = domain.emit_item_event(&program, ItemEventKind::Pickup, unit, item, true);
    assert_eq!(report.keys.len(), 2);
    let want = [
        (0x80231u32, ItemBucket::OwnerPlayer),
        (0x80256, ItemBucket::UnitSelf),
    ];
    for (i, kr) in report.keys.iter().enumerate() {
        assert_eq!((kr.key, kr.bucket), want[i], "键序＝玩家键先、单位键后");
        assert!(!kr.gate_short_circuit, "键 0x{:x} 在册门应过", kr.key);
        assert_eq!(kr.dispatched.len(), 1);
        match &kr.dispatched[0].1 {
            DispatchOutcome::Fired(r) => assert!(r.eval_passed),
            other => panic!("{other:?}"),
        }
        assert_eq!(kr.action_runs.len(), 1);
        assert!(kr.action_runs[0].1.is_ok());
    }
    // 动作执行：trace=11（两键各一次）；GetManipulatedItem/GetTriggerUnit 在动作体内读回。
    assert_eq!(domain.global("trace").unwrap().value, 11);
    assert_eq!(
        domain.global("got_item").unwrap().value,
        item,
        "被操作物品槽读回"
    );
    assert_eq!(domain.global("got_unit").unwrap().value, unit);
    let js = kinds(&domain);
    let start = js
        .iter()
        .position(|k| *k == "ItemEmitted")
        .expect("发射边在档");
    assert_eq!(
        js[start..].to_vec(),
        [
            "ItemEmitted",
            "ItemFireCore",
            "Dispatched",
            "ActionRun",
            "ItemFireCore",
            "Dispatched",
            "ActionRun",
        ],
        "物品事件逐边落档（两键序）"
    );
    // Use：玩家键 0x80232→tUse；单位键 0x80257 无注册＝在册门短路。
    let report = domain.emit_item_event(&program, ItemEventKind::Use, unit, item, true);
    assert!(!report.keys[0].gate_short_circuit);
    assert!(
        report.keys[1].gate_short_circuit,
        "单位键零注册短路（gate 先于借出）"
    );
    assert_eq!(domain.global("trace").unwrap().value, 112);
    // Drop：两键均无注册＝全短路，零 fire 边。
    let before = domain.core.trigger_journal().len();
    let report = domain.emit_item_event(&program, ItemEventKind::Drop, unit, item, true);
    assert!(report.keys.iter().all(|k| k.gate_short_circuit));
    assert_eq!(
        domain.core.trigger_journal().len(),
        before + 1,
        "仅 ItemEmitted 一边"
    );
    assert_eq!(domain.global("trace").unwrap().value, 112, "动作未触发");
    // 发射序记录面。
    let log = domain.core.item_events();
    assert_eq!(log.len(), 3);
    assert_eq!(
        log[0].keys,
        [ITEM_EVENT_PLAYER_PICKUP, ITEM_EVENT_UNIT_PICKUP]
    );
    assert_eq!(log[1].keys, [ITEM_EVENT_PLAYER_USE, ITEM_EVENT_UNIT_USE]);
    assert_eq!(log[2].keys, [ITEM_EVENT_PLAYER_DROP, ITEM_EVENT_UNIT_DROP]);
    for ev in log {
        assert_eq!((ev.unit, ev.item), (unit, item));
    }
    // fire 核键序。
    let fire_keys: Vec<u32> = domain
        .core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::ItemFireCore {
                key,
                unit: u,
                item: i,
                ..
            } => {
                assert_eq!((*u, *i), (unit, item));
                Some(*key)
            }
            _ => None,
        })
        .collect();
    assert_eq!(fire_keys, [0x80231, 0x80256, 0x80232]);
}

/// journal 边判别名。
fn kind(op: &TriggerJournalOp) -> &'static str {
    match op {
        TriggerJournalOp::ItemEmitted { .. } => "ItemEmitted",
        TriggerJournalOp::ItemFireCore { .. } => "ItemFireCore",
        TriggerJournalOp::Dispatched { .. } => "Dispatched",
        TriggerJournalOp::ActionRun { .. } => "ActionRun",
        _ => "other",
    }
}
