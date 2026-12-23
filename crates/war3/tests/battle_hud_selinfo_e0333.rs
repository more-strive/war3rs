//! E-0333 选中信息面消费验收（SELINFO-PORTRAIT-W，2026-12-21；纯消费零新
//! REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读）。
//!
//! # 权威面
//!
//! - 对象数据字段＝**语料直读**（`Units\UnitMetaData.slk` MetaData 映射＋
//!   地图包覆写带 `Units\UnitBalance.slk`/`UnitUI.slk`/`UnitWeapons.slk`＋
//!   Profile 串带 `Units\*Strings.txt`）——期望值=本窗语料机械读数
//!   （.local/selinfo 探针族，非实现输出）：n008/ncop/Hmbr/hfoo 行值钉。
//! - 肖像双条几何＝E-0333 增补（HUD-EV4）Q7 懒建位型（`bars::LAZY_*` 在档；
//!   期望=位型×定标的独立十进制推导，非实现输出）。
//! - FDF 模板字号/色＝`SimpleInfoPanel.fdf` 生效档（war3.mpq 15,508B）。
//! - 分类/视图投影＝产品纯函数（合成面向量）。
//! - 世界面＝dota_lane 台架（语料门 skip-or-fail；选集=脚本选表投影）。
//!
//! # 边界
//!
//! 只验数据面与发射规格：不验屏上像素（发射 quad 组装归 font 域验收先例）、
//! 不验肖像模型外观（`portraitModelPath` 值源零在档＝沿留）、不验 Icon 行
//! 几何（R649 沿留①继承）。`--nocapture` 输出 `SELINFO` 行。

#![allow(dead_code)]

mod common;

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

#[path = "dota_lane/mod.rs"]
mod dota_lane;

use std::path::{Path, PathBuf};

use dota_lane::{boot_opening_hud, open_tick_gate, push_frame, skip_or_fail, CORPUS, FRAME_MS};
use war3::game_hud::data::SelectedEntityFace;
use war3::game_hud::selection::SelectionView;
use war3::game_hud::selection::{classify, SelectionClass};
use war3::game_hud::selection_info::{
    frames, info_view_of, plan_info_texts, portrait_bar_rects_for, portrait_bar_texts,
    project_info, TextRole,
};
use war3::objdb::{EffectChain, QueryError, UnitObjDb};
use war3::objinfo::{resolve_unit_obj_fields, UnitObjFields};
use war3::objtxt::{parse_txt_object_table, TxtObjectTable};
use war3::world_entities::EntityId;
use war3::world_state::{UnitHeroFace, UnitPrimaryAttr, UnitRuntimeFace};

/// DotA 地图路径（语料门内）。
fn dota_map() -> PathBuf {
    Path::new(CORPUS).join("../DotA v6.83d.w3x")
}

/// Profile 串表（安装链 Neutral/Campaign＋地图包同名档——地图后表覆写；
/// 本窗真档读数：[Hmbr]/[n008]/[ncop] 名行全地图档胜出）。
fn profile_table() -> TxtObjectTable {
    let mut table = TxtObjectTable::new();
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("安装生效链");
    for name in [
        "Units\\NeutralUnitStrings.txt",
        "Units\\CampaignUnitStrings.txt",
    ] {
        if let Some(hit) = chain.read_effective(name.as_bytes()) {
            if let Ok(t) = parse_txt_object_table(&hit.bytes) {
                table.merge(t);
            }
        }
    }
    let mut archive = war3::mapload::MapArchive::open(&dota_map()).expect("地图包");
    for name in [
        "Units\\CampaignUnitStrings.txt",
        "Units\\NeutralUnitStrings.txt",
    ] {
        if archive.contains(name.as_bytes()) {
            let bytes = archive.read(name.as_bytes()).expect("地图串档读取");
            if let Ok(t) = parse_txt_object_table(&bytes) {
                table.merge(t);
            }
        }
    }
    table
}

/// 地图覆盖对象库（六带逐档 `Units\<带>.slk` 地图档在档=整档替换）。
fn obj_db() -> UnitObjDb {
    let mut chain = EffectChain::open(Path::new(CORPUS)).expect("安装生效链");
    UnitObjDb::load_effective(&mut chain, Some(&dota_map())).expect("对象库装载")
}

// ─────────────────────────
// 语料直读：MetaData 映射×地图覆写带
// ─────────────────────────

/// n008（DotA 智力酒馆）行值钉：Profile 名行=地图串档胜出〔安装链 zh-CN
/// 被覆写〕；isbldg=1；HP=150000。
#[test]
fn corpus_tavern_n008_fields() {
    let db = obj_db();
    let txt = profile_table();
    let f = resolve_unit_obj_fields(b"n008", &db, &txt).expect("n008 可解析");
    assert_eq!(
        f.name.as_deref(),
        Some("Intelligence (Sentinel - 1)"),
        "n008 名"
    );
    assert_eq!(f.is_building, Some(true), "n008 isbldg");
    assert_eq!(f.max_life, Some(150000.0), "n008 HP");
    // 酒馆无攻击（weapsOn 缺格=Unset）。
    assert!(f.attack.is_none(), "n008 无武器 1 槽");
}

/// ncop（Circle of Power）行值钉：名=地图串档胜出（安装 zh-CN「能量圈」被
/// 覆写）；manaN=−1000000（负上限=无法力域——肖像 MP 上限门 ≤0 同源）。
#[test]
fn corpus_ncop_fields() {
    let db = obj_db();
    let txt = profile_table();
    let f = resolve_unit_obj_fields(b"ncop", &db, &txt).expect("ncop 可解析");
    assert_eq!(f.name.as_deref(), Some("Circle of Power"), "ncop 名");
    assert_eq!(f.is_building, Some(true), "ncop isbldg");
    assert_eq!(f.max_life, Some(150000.0), "ncop HP");
    assert_eq!(f.max_mana, Some(-1000000.0), "ncop manaN 负上限");
    assert_eq!(
        f.model_file.as_deref(),
        Some("buildings\\other\\CircleOfPower\\CircleOfPower"),
        "ncop UnitUI file"
    );
}

/// Hmbr（DotA 英雄）行值钉：三围/成长/主属性/防御/等级/攻击跨度
/// （UnitWeapons dice1=1 sides1=9 dmgplus1=20 → 21..=29）。
#[test]
fn corpus_hero_hmbr_fields() {
    let db = obj_db();
    let txt = profile_table();
    let f = resolve_unit_obj_fields(b"Hmbr", &db, &txt).expect("Hmbr 可解析");
    assert_eq!(f.strength, Some(19), "Hmbr STR");
    assert_eq!(f.agility, Some(11), "Hmbr AGI");
    assert_eq!(f.intellect, Some(20), "Hmbr INT");
    assert_eq!(f.str_plus, Some(2.3), "Hmbr STRplus");
    assert_eq!(f.agi_plus, Some(1.2), "Hmbr AGIplus");
    assert_eq!(f.int_plus, Some(2.7), "Hmbr INTplus");
    assert_eq!(
        f.primary.map(|p| p as i32),
        Some(war3::world_runtime::hero::PrimaryAttr::Int as i32),
        "Hmbr Primary"
    );
    assert_eq!(f.defense, Some(1), "Hmbr def");
    assert_eq!(f.base_level, Some(5), "Hmbr level");
    assert_eq!(f.damage_span(), Some((21, 29)), "Hmbr 攻击跨度");
}

/// hfoo（标准行）行值钉：HP=420/def=2/攻击 12..=13（骰1×面2＋11）。
#[test]
fn corpus_std_hfoo_fields() {
    let db = obj_db();
    let txt = profile_table();
    let f = resolve_unit_obj_fields(b"hfoo", &db, &txt).expect("hfoo 可解析");
    assert_eq!(f.max_life, Some(420.0), "hfoo HP");
    assert_eq!(f.defense, Some(2), "hfoo def");
    assert_eq!(f.damage_span(), Some((12, 13)), "hfoo 攻击跨度");
    assert_eq!(f.food_used, Some(2), "hfoo fused");
}

/// 不可解析对象＝None（五带全缺 UnknownObject 门）；txt 缺节=Unset→None。
#[test]
fn corpus_unknown_object_absent() {
    let db = obj_db();
    let txt = profile_table();
    assert!(
        resolve_unit_obj_fields(b"zzzz", &db, &txt).is_none(),
        "zzzz 面缺席"
    );
    assert!(
        matches!(
            db.field_with_profile(b"zzzz", fourcc("uhpm"), &txt),
            Err(QueryError::UnknownObject { .. })
        ),
        "uhpm UnknownObject 门"
    );
}

const fn fourcc(s: &str) -> u32 {
    let b = s.as_bytes();
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

// ─────────────────────────
// 分类/视图投影（合成面向量）
// ─────────────────────────

fn face_with(
    obj_id: [u8; 4],
    obj: Option<UnitObjFields>,
    attrs: Option<UnitRuntimeFace>,
) -> SelectedEntityFace {
    SelectedEntityFace {
        entity: EntityId::new(1),
        obj_id,
        placement: None,
        unit: Some(war3::world_state::ScriptUnitFace {
            entity: EntityId::new(1),
            handle: 0x8000_0001_u32 as i32,
            obj_id,
            owner: 1,
            team_color: None,
            x: 0.0,
            y: 0.0,
            face: 270.0,
        }),
        vitals: None,
        obj,
        attrs,
    }
}

fn world_with(face: SelectedEntityFace) -> war3::game_hud::data::HudWorldData {
    war3::game_hud::data::HudWorldData {
        selection: Box::new([face]),
        unresolved_selection: Box::new([]),
        clock: Default::default(),
    }
}

/// isbldg 数据面驱动 Building 类（classify 升级）。
#[test]
fn classify_building_via_isbldg() {
    let mut obj = UnitObjFields::default();
    obj.is_building = Some(true);
    let world = world_with(face_with(*b"n008", Some(obj.clone()), None));
    assert_eq!(classify(&world), SelectionClass::Building, "酒馆=Building");
    let mut obj2 = UnitObjFields::default();
    obj2.is_building = Some(false);
    let world2 = world_with(face_with(*b"Hmbr", Some(obj2), None));
    assert_eq!(classify(&world2), SelectionClass::Unit, "英雄=Unit");
    // 数据面缺席＝回退 Unit（脚本单位缺省类——缺省承载如实）。
    let world3 = world_with(face_with(*b"Hmbr", None, None));
    assert_eq!(classify(&world3), SelectionClass::Unit, "缺席=Unit");
}

/// 视图投影：名字覆写 > txt；英雄运行期值 > 对象面；无敌/可控门。
#[test]
fn project_info_priority_and_hero() {
    let mut obj = UnitObjFields::default();
    obj.name = Some("Lord of Olympus".into());
    obj.strength = Some(19);
    obj.is_building = Some(false);
    let attrs = UnitRuntimeFace {
        flags_5c: 0,
        invulnerable: true,
        name_override: Some("Renamed".into()),
        hero: Some(UnitHeroFace {
            level: 3,
            strength: 25,
            agility: 12,
            intellect: 27,
            primary: UnitPrimaryAttr::Int,
        }),
    };
    let face = face_with(*b"Hmbr", Some(obj), Some(attrs));
    let view = project_info(SelectionClass::Unit, Some(&face), Some(1));
    assert_eq!(view.name.as_deref(), Some("Renamed"), "运行期覆写优先");
    assert!(view.hero_class, "首字节大写=hero_class");
    assert!(!view.is_building);
    assert_eq!(view.level, Some(3), "运行期等级优先");
    assert_eq!(view.strength, Some(25), "运行期三围优先");
    assert_eq!(view.primary, Some(UnitPrimaryAttr::Int));
    assert!(view.invulnerable, "无敌旗透出");
    assert_eq!(view.controlled, Some(true), "owner==本地槽");
    let view2 = project_info(SelectionClass::Unit, Some(&face), None);
    assert_eq!(view2.controlled, None, "本地槽缺席=可控域缺席");
}

/// 对象名回退（无覆写→txt Name）与英雄域缺席。
#[test]
fn project_info_name_fallback() {
    let mut obj = UnitObjFields::default();
    obj.name = Some("Circle of Power".into());
    obj.is_building = Some(true);
    let face = face_with(*b"ncop", Some(obj), None);
    let view = project_info(SelectionClass::Building, Some(&face), Some(1));
    assert_eq!(view.name.as_deref(), Some("Circle of Power"), "txt 名回退");
    assert!(view.hero.is_none(), "无英雄域");
    assert!(view.invulnerable == false, "无运行期面=缺省非无敌");
}

/// 发射计划按活动详情走，空闲建筑沿用单位名称帧。
#[test]
fn plan_info_texts_rows() {
    let mut view = war3::game_hud::selection_info::UnitInfoView::default();
    view.name = Some("Crystal Maiden".into());
    let plan = plan_info_texts(&view, SelectionClass::Unit, &|_| None);
    assert_eq!(plan.texts.len(), 2, "Unit=名+类别槽");
    assert_eq!(plan.texts[0].frame, frames::UNIT_NAME);
    assert_eq!(plan.texts[0].text.as_deref(), Some("Crystal Maiden"));
    assert_eq!(plan.texts[0].role, TextRole::Title);
    let idle = plan_info_texts(&view, SelectionClass::Building, &|_| None);
    assert_eq!(idle.texts[0].frame, frames::UNIT_NAME);
    let plan_g = plan_info_texts(&view, SelectionClass::Group, &|_| None);
    assert!(plan_g.texts.is_empty(), "Group 类零行");
    let attrs = UnitRuntimeFace {
        flags_5c: 0x0200_0000,
        ..Default::default()
    };
    let face = face_with(*b"n008", None, Some(attrs));
    let active = project_info(SelectionClass::Building, Some(&face), None);
    let plan_b = plan_info_texts(&active, SelectionClass::Building, &|_| None);
    assert_eq!(
        plan_b.texts[0].frame,
        frames::BUILDING_NAME,
        "Building 名帧"
    );
}

/// 肖像双条文本对：读数文本/色单源透传（零重算）。
#[test]
fn portrait_bar_texts_passthrough() {
    let mut view = war3::game_hud::selection_info::UnitInfoView::default();
    view.hp = Some(war3::game_hud::selection::BarReadout {
        current: 400,
        maximum: 500,
        text: "400 / 500".into(),
        colour: 0xff00_ff00,
    });
    view.mp = Some(war3::game_hud::selection::BarReadout {
        current: 250,
        maximum: 300,
        text: "250 / 300".into(),
        colour: 0xffc3_dbff,
    });
    let [hp, mp] = portrait_bar_texts(&view);
    assert_eq!(hp.0.as_deref(), Some("400 / 500"), "HP 文本");
    assert_eq!(hp.1, Some([0.0, 1.0, 0.0, 1.0]), "HP 色段 ARGB 拆形");
    assert_eq!(mp.0.as_deref(), Some("250 / 300"), "MP 文本");
    assert_eq!(
        mp.1,
        Some([0.764_705_9, 0.858_823_54, 1.0, 1.0]),
        "MP 懒建底色"
    );
}

/// 双条几何位型×分轴定标（期望=位型十进制独立推导：800×600 ⇒ s=1000；
/// HP 顶 y=600−28.3=571.7、MP 顶=600−13.75=586.25；宽 78.125/高 11.875）。
#[test]
fn portrait_bar_rects_geometry() {
    let [hp, mp] = portrait_bar_rects_for(800.0, 600.0);
    let close = |a: f32, b: f32| (a - b).abs() < 1e-2;
    assert!(close(hp[0], 214.375), "HP x0={}", hp[0]);
    assert!(close(hp[1], 571.7), "HP y0={}", hp[1]);
    assert!(close(hp[2], 292.5), "HP x1={}", hp[2]);
    assert!(close(hp[3], 583.575), "HP y1={}", hp[3]);
    assert!(close(mp[0], 214.375), "MP x0={}", mp[0]);
    assert!(close(mp[1], 586.25), "MP y0={}", mp[1]);
    assert!(close(mp[3], 598.125), "MP y1={}", mp[3]);
    // 1280×720：sy=1200 ⇒ HP 顶=720−0.0283×1200=686.04。
    let [hp2, _] = portrait_bar_rects_for(1280.0, 720.0);
    assert!(close(hp2[0], 343.0), "1280 HP x0={}", hp2[0]);
    assert!(close(hp2[1], 686.04), "1280 HP y0={}", hp2[1]);
}

/// SelectionView 信息视图投影入口（face 域贯通）。
#[test]
fn selection_view_info_face() {
    let mut obj = UnitObjFields::default();
    obj.name = Some("Intelligence (Sentinel - 1)".into());
    obj.is_building = Some(true);
    let view = SelectionView {
        class: SelectionClass::Building,
        entity: Some(EntityId::new(1)),
        face: Some(face_with(*b"n008", Some(obj), None)),
        detail_index: 1,
        detail_frame: None,
        portrait: Default::default(),
        command_bindings: [None; 12],
        command_hits: [None; 12],
        cover: false,
    };
    let info = info_view_of(&view, Some(1));
    assert_eq!(
        info.name.as_deref(),
        Some("Intelligence (Sentinel - 1)"),
        "face 域贯通"
    );
    assert!(info.is_building, "isbldg 贯通");
}

// ─────────────────────────
// 世界面（dota_lane 台架；语料门 skip-or-fail）
// ─────────────────────────

/// 台架世界面：链供对象库/串表后 `world_state` 投影选中面（ncop 圈=脚本
/// 选表成员；isbldg/名/运行期面贯通）。逐帧推进至选集非空（窗 60 帧）。
#[test]
fn dota_lane_world_state_faces() {
    let booted = match boot_opening_hud() {
        Ok(b) => b,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    let mut chain = booted.chain;
    let mut host = booted.host;
    // 对象库/串表供给（产品 world_build/command_card 同源接线——台架手工
    // 转装；`load_effective` 地图覆盖带）。
    let db = std::sync::Arc::new(obj_db());
    chain.set_unit_obj_db(db);
    chain.set_txt_tables(profile_table());
    open_tick_gate(&mut chain, &mut host);
    let mut selected = false;
    for i in 1..=60 {
        push_frame(&mut chain, &mut host, i * FRAME_MS);
        if !chain.world_state().selection.is_empty() {
            selected = true;
            break;
        }
    }
    assert!(selected, "走时窗内脚本选表非空（能量圈初选）");
    let snapshot = chain.world_state();
    assert!(snapshot.selection_from_script, "选集=脚本选表投影");
    // ncop 对象字段面（地图覆写带+串表）。
    let ncop_key = i32::from_be_bytes(*b"ncop");
    let ncop = snapshot
        .selected_obj_fields
        .get(&ncop_key)
        .unwrap_or_else(|| panic!("ncop 对象字段面在档（snapshot.selected_obj_fields）"));
    assert_eq!(ncop.name.as_deref(), Some("Circle of Power"), "ncop 名");
    assert_eq!(ncop.is_building, Some(true), "ncop isbldg");
    // HUD 投影贯通：分类=Building（isbldg 数据面）＋名透出。
    let entities = chain.prelude().map(|p| &p.entities);
    let world = war3::game_hud::data::world_data(&snapshot, entities);
    assert_eq!(
        classify(&world),
        SelectionClass::Building,
        "能量圈=Building 类"
    );
    let face = world.selection.first().expect("选集面非空");
    assert_eq!(
        face.obj.as_ref().and_then(|o| o.name.as_deref()),
        Some("Circle of Power"),
        "face.obj 名贯通"
    );
    println!(
        "SELINFO lane faces={} attrs={} name={:?}",
        snapshot.selected_obj_fields.len(),
        snapshot.selected_unit_attrs.len(),
        face.obj.as_ref().and_then(|o| o.name.clone())
    );
}
