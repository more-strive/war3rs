//! E-0333 肖像内容域验收（SELINFO-PORTRAIT-FACE-W，battle 台账 R654·
//! 2026-12-22；纯消费零新 REA job、零 War3.exe 启动/attach、零运行期探针、
//! 零视觉判读；承接 R649/R650 沿留。号位：R651 占=DOTA-CMDBAR-INTERACT-W
//! 已落库、R652 占=MINIMAP-RUNTIME-W 8757e7f22、R653 占=CONSOLE-FINAL-
//! AUDIT-W 46c39c246（班中先落库）＝改取 R654）。
//!
//! # 权威面
//!
//! - SetUnit 门序＝E-0333 Q3①（H18，12 例）＋增补 Q-B（C6 装载链/`'lga+'`
//!   域/变体标签）；产品模型 `portrait::{set_unit,load_chain}`（HUD-W/HUD-W2
//!   已落码，本窗只接运行期）。期望=门序支路独立推导，非实现输出。
//! - 条块几何/底色＝E-0333 增补（HUD-EV4）D1 懒建位型（`LAZY_*`/`HP_BASE_
//!   COLOR` 0xff23cd00／`MP_BASE_COLOR` 0xffc3dbff）；期望=位型×定标的独立
//!   十进制推导（selinfo 套件同式），非实现输出。
//! - 条显隐尾门＝SetUnit 尾段（HP：存活∧位8；MP：法力上限门 >0——ncop
//!   manaN=−1000000 真档 ⇒ 隐）。
//! - DotA 真档链＝dota_lane 台架（语料门 skip-or-fail；ncop 能量圈=脚本选
//!   表成员——零硬编码特殊界面，全部经 classify/objdb/vitals 通用链）。
//!
//! # 边界
//!
//! 不验屏上像素（发射 quad 组装归 font 域验收先例）；不验肖像模型 3D 外观
//! （值源零在档＋相机通道回调体线索级＝沿留——本窗零模型内容发射、零静态
//! 头像替代）。`--nocapture` 输出 `PORTRAIT-FACE` 行。

#![allow(dead_code)]

mod common;

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

#[path = "dota_lane/mod.rs"]
mod dota_lane;

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use dota_lane::{boot_opening_hud, open_tick_gate, push_frame, skip_or_fail, CORPUS, FRAME_MS};
use war3::game_hud::data::SelectedEntityFace;
use war3::game_hud::portrait;
use war3::game_hud::portrait_face::{
    set_unit_face, strip_specs, strip_specs_of_view, SetUnitFace, SetUnitRuntime,
};
use war3::game_hud::selection::{classify, SelectionClass};
use war3::game_hud::selection_info::{info_view_of, portrait_bar_rects_for};
use war3::game_hud::{HudAssetContext, HudRuntime};
use war3::objdb::UnitObjDb;
use war3::objinfo::UnitObjFields;
use war3::objtxt::{parse_txt_object_table, TxtObjectTable};
use war3::world_entities::EntityId;
use war3::world_state::{ScriptUnitFace, UnitVitals};

// ─────────────────────────
// 模型面：SetUnit 门序运行期（纯模型，零语料）
// ─────────────────────────

fn input(id: u32, type_key: u32, max_mana: f32, alive: bool) -> SetUnitFace {
    SetUnitFace {
        wrapper_id: id,
        type_key,
        appearance_path: 0, // 外观查表值源零在档（1.27 机械事实）＝装载链全静
        alive,
        max_mana,
        flags_5c: 0,
        flags_20: 0,
    }
}

fn unit_view() -> Option<portrait::UnitView> {
    Some(portrait::UnitView {
        tag: portrait::UNIT_TAG,
        flags_20: 0,
    })
}

/// 首次同步＝重装支（去抖对缺席）：Resolve→VariantQuery→Path→Load(0)→Keep→
/// ModelFrame→AssignObject→RefreshBars→尾段显隐；类型键落位；持有置位。
#[test]
fn setunit_first_sync_reload_branch() {
    let mut rt = SetUnitRuntime::default();
    rt.sync(
        &input(42, u32::from_le_bytes(*b"n008"), -1000000.0, true),
        unit_view(),
    );
    let ops = &rt.last_ops;
    assert!(
        matches!(ops[0], portrait::SetUnitOp::Resolve(42, 0)),
        "{ops:?}"
    );
    assert!(ops.contains(&portrait::SetUnitOp::VariantQuery), "{ops:?}");
    assert!(ops.contains(&portrait::SetUnitOp::Path), "{ops:?}");
    assert!(
        ops.contains(&portrait::SetUnitOp::Load(0, 0)),
        "装载链路径 0＝外观查表未命中（1.27 机械事实）：{ops:?}"
    );
    assert!(ops.contains(&portrait::SetUnitOp::Keep), "{ops:?}");
    assert!(ops.contains(&portrait::SetUnitOp::AssignObject), "{ops:?}");
    assert!(
        ops.contains(&portrait::SetUnitOp::RefreshBars),
        "尾段双条刷新站：{ops:?}"
    );
    assert!(ops.contains(&portrait::SetUnitOp::AliveQuery), "{ops:?}");
    assert!(
        ops.contains(&portrait::SetUnitOp::Show(rt.portrait.hp_frame)),
        "存活 ∧ 位8=0 ⇒ HP 条显：{ops:?}"
    );
    assert!(
        ops.contains(&portrait::SetUnitOp::Hide(rt.portrait.mp_frame)),
        "法力上限门 ≤0（ncop manaN=−1000000 同形）⇒ MP 条隐：{ops:?}"
    );
    assert_eq!(rt.portrait.object, 42, "[+0x238] 换对象");
    assert_eq!(
        rt.portrait.type_key,
        u32::from_le_bytes(*b"n008"),
        "[+0x23c] 类型键"
    );
    assert!(rt.holding, "AssignObject 置持有");
    assert_eq!(rt.bars_shown, [true, false], "条帧显隐尾门投影");
    assert_eq!(rt.last_load_path, 0, "全静路径记录");
}

/// 重入去抖（H18 门序第 4 支）：同 wrapper 同类型键 ⇒ 无 Path/Load/Keep，
/// 尾段照跑（十二例同对象去抖形）。
#[test]
fn setunit_reentry_debounce() {
    let mut rt = SetUnitRuntime::default();
    let inp = input(42, u32::from_le_bytes(*b"n008"), -1000000.0, true);
    rt.sync(&inp, unit_view());
    rt.sync(&inp, unit_view());
    let ops = &rt.last_ops;
    assert!(
        !ops.contains(&portrait::SetUnitOp::Path),
        "去抖跳重装：{ops:?}"
    );
    assert!(!ops.contains(&portrait::SetUnitOp::Load(0, 0)), "{ops:?}");
    assert!(
        ops.contains(&portrait::SetUnitOp::AssignObject)
            && ops.contains(&portrait::SetUnitOp::RefreshBars),
        "去抖支尾段照跑：{ops:?}"
    );
    // 代理引用：重入口 +1（肖像持有折算）→ 出口 −1 ⇒ 稳定 1＝无析构。
    assert!(
        !ops.contains(&portrait::SetUnitOp::Destroy(42)),
        "持有在身零析构：{ops:?}"
    );
}

/// 换对象＝旧代理析构（尾段换对象释放旧持有的代理承载；析构例 1→0 直证
/// 形）＋新对象重装。
#[test]
fn setunit_switch_destroys_old_proxy() {
    let mut rt = SetUnitRuntime::default();
    rt.sync(
        &input(42, u32::from_le_bytes(*b"n008"), -1000000.0, true),
        unit_view(),
    );
    rt.sync(
        &input(7, u32::from_le_bytes(*b"Hmbr"), 300.0, true),
        unit_view(),
    );
    assert!(
        rt.last_ops.contains(&portrait::SetUnitOp::Destroy(42)),
        "旧代理归零析构：{:?}",
        rt.last_ops
    );
    assert_eq!(rt.portrait.object, 7, "换对象");
    assert!(
        rt.last_ops.contains(&portrait::SetUnitOp::Load(0, 0)),
        "新对象重装支"
    );
    assert!(
        rt.last_ops
            .contains(&portrait::SetUnitOp::Show(rt.portrait.mp_frame)),
        "法力上限门 >0 ⇒ MP 条显"
    );
    assert_eq!(rt.bars_shown, [true, true]);
}

/// 忙位门（H18 门序第 1 支）：`[+0x260]` 非 0 ⇒ 不动（调用序空、引用 2→1
/// ——探针 busy 例直证形）；持有面零析构。
#[test]
fn setunit_busy_gate_skips() {
    let mut rt = SetUnitRuntime::default();
    rt.sync(
        &input(42, u32::from_le_bytes(*b"n008"), -1000000.0, true),
        unit_view(),
    );
    rt.portrait.busy = 1; // D2 写站 0x6f3afd4d 装载期态（显式注入）
    rt.sync(
        &input(42, u32::from_le_bytes(*b"n008"), -1000000.0, true),
        unit_view(),
    );
    assert!(rt.last_ops.is_empty(), "忙位支调用序空：{:?}", rt.last_ops);
    assert!(
        !rt.last_ops.contains(&portrait::SetUnitOp::Destroy(42)),
        "持有在身零析构"
    );
    assert_eq!(
        rt.wrapper.as_ref().map(|w| w.refs),
        Some(1),
        "引用 2→1 配平"
    );
}

/// 隐位清肖像（`[wrapper+0x5c]&0x100` ⇒ `FUN_6f38f650`——先于变体查询）。
#[test]
fn setunit_hide_flag_clears() {
    let mut rt = SetUnitRuntime::default();
    rt.sync(
        &input(42, u32::from_le_bytes(*b"n008"), -1000000.0, true),
        unit_view(),
    );
    let mut hidden = input(42, u32::from_le_bytes(*b"n008"), -1000000.0, true);
    hidden.flags_5c = 0x100;
    rt.sync(&hidden, unit_view());
    assert!(
        rt.last_ops.contains(&portrait::SetUnitOp::Clear),
        "隐位清肖像支：{:?}",
        rt.last_ops
    );
    assert!(!rt.holding, "清肖像复位持有");
    assert_eq!(rt.last_load_path, 0);
}

/// 解析空支（unit_view=None ⇒ 门序第 3 支早退，仅 Resolve；出口引用配平
/// ——调用方单持归零析构＝析构例同形）。
#[test]
fn setunit_resolve_empty_early_exit() {
    let mut rt = SetUnitRuntime::default();
    rt.sync(&input(42, 0, 0.0, false), None);
    assert_eq!(
        rt.last_ops,
        vec![
            portrait::SetUnitOp::Resolve(42, 0),
            portrait::SetUnitOp::Destroy(42),
        ],
        "早退＋引用归零析构"
    );
    assert_eq!(rt.bars_shown, [false, false], "尾段未到＝显隐态不变");
}

// ─────────────────────────
// 模型面：条带规格（纯模型，零语料）
// ─────────────────────────

/// 条带几何/底色＝D1 位型独立推导（800×600 与 1280×720 两分辨率；色=懒建
/// 底色位型字面）。
#[test]
fn strip_geometry_and_colors_match_d1() {
    use war3::game_hud::portrait::bars::{HP_BASE_COLOR, MP_BASE_COLOR};
    assert_eq!(HP_BASE_COLOR, 0xff23_cd00, "HP 懒建底色位型（D1）");
    assert_eq!(MP_BASE_COLOR, 0xffc3_dbff, "MP 懒建底色位型（D1/K8）");
    let mut view = war3::game_hud::selection_info::UnitInfoView::default();
    view.hp = Some(war3::game_hud::selection::BarReadout {
        current: 150000,
        maximum: 150000,
        text: "150000 / 150000".into(),
        colour: 0xff00_ff00,
    });
    view.mp = Some(war3::game_hud::selection::BarReadout {
        current: 0,
        maximum: 0,
        text: "".into(),
        colour: MP_BASE_COLOR,
    });
    let [hp, mp] = strip_specs(SelectionClass::Building, &view, 800.0, 600.0);
    let rects = portrait_bar_rects_for(800.0, 600.0);
    let close = |a: f32, b: f32| (a - b).abs() < 1e-3;
    let hp = hp.expect("HP 读数在 ⇒ 条在");
    assert!(
        close(hp.rect[0], 214.375) && close(hp.rect[2], 292.5),
        "{:?}",
        hp.rect
    );
    assert!(
        close(hp.rect[1], 571.7) && close(hp.rect[3], 583.575),
        "{:?}",
        hp.rect
    );
    assert_eq!(hp.argb, 0xff23_cd00);
    let mp = mp.expect("MP 读数在 ⇒ 条在");
    assert!(
        close(mp.rect[1], 586.25) && close(mp.rect[3], 598.125),
        "{:?}",
        mp.rect
    );
    assert_eq!(mp.argb, 0xffc3_dbff);
    for (spec, src) in [(&hp, &rects[0]), (&mp, &rects[1])] {
        for (a, b) in spec.rect.iter().zip(src) {
            assert!(
                close(*a, *b),
                "几何=portrait_bar_rects_for 单源 {} vs {}",
                a,
                b
            );
        }
    }
    // 1280×720 分轴定标（sx=1600 ⇒ x0=0.214375×1600=343.0；sy=1200 ⇒ HP
    // 顶=720−0.0283×1200=686.04）。
    let [hp2, _] = strip_specs(SelectionClass::Unit, &view, 1280.0, 720.0);
    let hp2 = hp2.expect("HP 条");
    assert!(close(hp2.rect[0], 343.0), "{:?}", hp2.rect);
    assert!(close(hp2.rect[1], 686.04), "{:?}", hp2.rect);
}

/// 条带显隐门：类缺席（Empty/Group/Destructable）＝None；读数缺席＝None
/// （MP 上限门 ≤0 同源）；非 Unit/Building 类零条。
#[test]
fn strip_visibility_gates() {
    let mut view = war3::game_hud::selection_info::UnitInfoView::default();
    view.hp = Some(war3::game_hud::selection::BarReadout {
        current: 1,
        maximum: 2,
        text: "1 / 2".into(),
        colour: 0xff00_ff00,
    });
    // MP 缺席（ncop 负上限门同形）。
    let [hp, mp] = strip_specs(SelectionClass::Unit, &view, 800.0, 600.0);
    assert!(hp.is_some(), "HP 条在");
    assert!(mp.is_none(), "MP 读数缺席 ⇒ 条隐");
    for class in [
        SelectionClass::Empty,
        SelectionClass::Pending,
        SelectionClass::Group,
        SelectionClass::Destructable,
        SelectionClass::Unsupported,
    ] {
        let [hp2, mp2] = strip_specs(class, &view, 800.0, 600.0);
        assert!(hp2.is_none() && mp2.is_none(), "{:?} 类零条", class);
    }
}

/// 视图入口读面（`SelectionView`→条带）同源贯通。
#[test]
fn strip_specs_of_view_passthrough() {
    let mut obj = UnitObjFields::default();
    obj.name = Some("Circle of Power".into());
    obj.is_building = Some(true);
    obj.max_life = Some(150000.0);
    obj.max_mana = Some(-1000000.0);
    let face = SelectedEntityFace {
        entity: EntityId::new(9),
        obj_id: *b"ncop",
        placement: None,
        unit: Some(ScriptUnitFace {
            entity: EntityId::new(9),
            handle: 0x8000_0009_u32 as i32,
            obj_id: *b"ncop",
            owner: 1,
            team_color: None,
            x: 0.0,
            y: 0.0,
            face: 0.0,
        }),
        vitals: Some(UnitVitals {
            life: Some(150000.0),
            max_life: Some(150000.0),
            mana: None,
            max_mana: Some(-1000000.0),
        }),
        obj: Some(obj),
        attrs: None,
    };
    let view = war3::game_hud::selection::SelectionView {
        class: SelectionClass::Building,
        entity: Some(EntityId::new(9)),
        face: Some(face.clone()),
        detail_index: 2,
        detail_frame: None,
        portrait: war3::game_hud::selection::portrait_view(SelectionClass::Building, Some(&face)),
        command_bindings: [None; 12],
        command_hits: [None; 12],
        cover: false,
    };
    let [hp, mp] = strip_specs_of_view(&view, 800.0, 600.0);
    assert!(hp.is_some(), "ncop HP 条在（HP=150000 真档读数）");
    assert!(mp.is_none(), "ncop MP 条隐（manaN=−1000000 门）");
    // SetUnit 输入投影（同 face）。
    let inp = set_unit_face(EntityId::new(9), Some(&face));
    assert_eq!(inp.wrapper_id, 9);
    assert_eq!(inp.type_key, u32::from_le_bytes(*b"ncop"));
    assert!(inp.alive, "HP>0 ⇒ 存活");
    assert_eq!(inp.max_mana, -1000000.0, "法力上限=负门读数");
}

// ─────────────────────────
// 客户端面：DrawList 条带发射（语料门；显式快照）
// ─────────────────────────

const fn fourcc(s: &str) -> u32 {
    let b = s.as_bytes();
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn booty_session(tag: &str) -> war3::game_session::GameSession {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let src = Path::new(CORPUS).join("war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    // TEMP 根直写被本机行为防护拒（code 5）——先建子目录再写（在档配方）。
    let dir = std::env::temp_dir().join("war3_portrait_face_r654");
    std::fs::create_dir_all(&dir).expect("临时子目录建");
    let tmp = dir.join(format!("booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let out =
        war3::game_session::LoadSession::new(&tmp, war3::game_session::LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    match out {
        war3::game_session::StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    }
}

fn bind_hud(chain: &war3::world_entry::WorldEntryChain) -> HudRuntime {
    match HudRuntime::bind(chain.session(), HudAssetContext::new(CORPUS)) {
        Ok(rt) => rt,
        Err(e) => panic!("HUD 绑定失败：{e}"),
    }
}

/// ncop 形显式选中快照（能量圈数据形：isbldg/负法力上限/HP 全量）。
fn ncop_selection_snapshot(
    base: &war3::world_state::WorldStateSnapshot,
) -> war3::world_state::WorldStateSnapshot {
    let mut obj = UnitObjFields::default();
    obj.name = Some("Circle of Power".into());
    obj.is_building = Some(true);
    obj.max_life = Some(150000.0);
    obj.max_mana = Some(-1000000.0);
    let mut snap = base.clone();
    snap.selection = vec![EntityId::new(9)];
    snap.selection_from_script = true;
    snap.script_units = war3::world_state::ScriptUnitsFace {
        units: Box::new([ScriptUnitFace {
            entity: EntityId::new(9),
            handle: 0x8000_0009_u32 as i32,
            obj_id: *b"ncop",
            owner: 1,
            team_color: None,
            x: 0.0,
            y: 0.0,
            face: 0.0,
        }]),
        ledger: 2,
    };
    snap.selected_unit_vitals = std::collections::BTreeMap::from([(
        0x8000_0009_u32 as i32,
        UnitVitals {
            life: Some(150000.0),
            max_life: Some(150000.0),
            mana: None,
            max_mana: Some(-1000000.0),
        },
    )]);
    snap.selected_obj_fields =
        std::collections::BTreeMap::from([(i32::from_be_bytes(*b"ncop"), obj)]);
    snap
}

/// DrawList 条带发射（bin 同序接线：append_portrait_bar_strips 在
/// refresh 前语义——本套件直核 quad 矢量与载体档）：恰一枚 HP 条带，
/// 矩形/色/载体键/混合档逐位；MP 条缺席；文本后置（non-fontraster 门）。
#[test]
fn drawlist_strips_for_ncop_selection() {
    if !Path::new(CORPUS).join("war3.mpq").exists() {
        skip_or_fail(PathBuf::from("war3.mpq"));
        return;
    }
    let session = booty_session("drawlist");
    let chain = war3::world_entry::WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
    let mut rt = bind_hud(&chain);
    rt.resize_viewport(800, 600);
    let base = chain.world_state();
    let snap = ncop_selection_snapshot(&base);
    rt.apply_world(&snap, None);
    let view = rt.selection_view().expect("世界数据已施加");
    assert_eq!(view.class, SelectionClass::Building, "能量圈=Building 类");
    assert_eq!(
        view.face
            .as_ref()
            .and_then(|f| f.obj.as_ref())
            .and_then(|o| o.name.as_deref()),
        Some("Circle of Power"),
        "名数据面贯通"
    );
    // SetUnit 运行期（apply_world→sync_selection_state 驱动）。
    let pr = &rt.selection_runtime_portrait();
    assert_eq!(pr.portrait.object, 9, "[+0x238]＝能量圈实体");
    assert_eq!(pr.bars_shown, [true, false], "HP 显/MP 隐（负法力门）");
    // DrawList：条带 quad 恰 1（HP）。
    let mut list = war3::render::frameui::DrawList::default();
    rt.append_portrait_bar_strips(&mut list);
    assert_eq!(list.quads.len(), 1, "恰一枚条带（MP 隐）：{:?}", list.quads);
    assert_eq!(list.textures.len(), 1);
    assert_eq!(
        list.textures[0],
        war3::render::frameui::SOLID_WHITE_TEX_KEY,
        "纯色载体键"
    );
    assert_eq!(
        list.texture_modes[0],
        war3::render::frameui::SOLID_FILL_BLEND_MODE,
        "载体混合档"
    );
    let q = &list.quads[0];
    let close = |a: f32, b: f32| (a - b).abs() < 1e-2;
    assert!(
        close(q.dst[0], 214.375) && close(q.dst[2], 292.5),
        "{:?}",
        q.dst
    );
    assert!(
        close(q.dst[1], 571.7) && close(q.dst[3], 583.575),
        "{:?}",
        q.dst
    );
    // HP 懒建底色 0xff23cd00 → RGBA 拆形。
    let expect = [0x23 as f32 / 255.0, 0xcd as f32 / 255.0, 0.0, 1.0];
    for (a, b) in q.color.iter().zip(expect) {
        assert!((a - b).abs() < 1e-4, "color={:?}", q.color);
    }
    println!(
        "PORTRAIT-FACE drawlist strips=1 hp_rect={:?} color={:?}",
        q.dst, q.color
    );
}

/// 选集切换沿（同 HUD 运行期）：A（酒馆形）→B（能量圈形）→ 清空——
/// Detail 切换＋SetUnit 换对象（旧代理析构）＋条带矢量随类消隐。
#[test]
fn drawlist_switch_and_clear_edges() {
    if !Path::new(CORPUS).join("war3.mpq").exists() {
        skip_or_fail(PathBuf::from("war3.mpq"));
        return;
    }
    let session = booty_session("switch");
    let chain = war3::world_entry::WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
    let mut rt = bind_hud(&chain);
    rt.resize_viewport(800, 600);
    let base = chain.world_state();
    // A＝酒馆形（n008：isbldg、HP 全量、正法力上限域缺席）。
    let mut obj_a = UnitObjFields::default();
    obj_a.name = Some("Intelligence (Sentinel - 1)".into());
    obj_a.is_building = Some(true);
    obj_a.max_life = Some(150000.0);
    let mut snap_a = base.clone();
    snap_a.selection = vec![EntityId::new(11)];
    snap_a.selection_from_script = true;
    snap_a.script_units = war3::world_state::ScriptUnitsFace {
        units: Box::new([ScriptUnitFace {
            entity: EntityId::new(11),
            handle: 0x8000_000b_u32 as i32,
            obj_id: *b"n008",
            owner: 1,
            team_color: None,
            x: 0.0,
            y: 0.0,
            face: 0.0,
        }]),
        ledger: 2,
    };
    snap_a.selected_unit_vitals = std::collections::BTreeMap::from([(
        0x8000_000b_u32 as i32,
        UnitVitals {
            life: Some(150000.0),
            max_life: Some(150000.0),
            mana: None,
            max_mana: None,
        },
    )]);
    snap_a.selected_obj_fields =
        std::collections::BTreeMap::from([(i32::from_be_bytes(*b"n008"), obj_a)]);
    rt.apply_world(&snap_a, None);
    assert_eq!(rt.selection_view().unwrap().detail_index, 1, "空闲酒馆");
    let pr = rt.selection_runtime_portrait();
    assert_eq!(pr.portrait.object, 11, "A 对象落位");
    let mut list_a = war3::render::frameui::DrawList::default();
    rt.append_portrait_bar_strips(&mut list_a);
    assert_eq!(list_a.quads.len(), 1, "A=HP 条一枚（MP 读数缺席）");
    // B＝能量圈形（换对象沿：旧代理析构）。
    let snap_b = ncop_selection_snapshot(&base);
    rt.apply_world(&snap_b, None);
    let pr = rt.selection_runtime_portrait();
    assert_eq!(pr.portrait.object, 9, "B 对象落位");
    assert!(
        pr.last_ops.contains(&portrait::SetUnitOp::Destroy(11)),
        "换对象旧代理析构"
    );
    // 清空沿：Detail 切 7＋条带矢量归零（类缺席）。
    let mut snap_c = base.clone();
    snap_c.selection = Vec::new();
    snap_c.selection_from_script = false;
    rt.apply_world(&snap_c, None);
    assert_eq!(rt.selection_name_anchor(), None);
    assert_eq!(rt.selection_view().unwrap().detail_index, 7, "清空切索引 7");
    let mut list_c = war3::render::frameui::DrawList::default();
    rt.append_portrait_bar_strips(&mut list_c);
    assert!(list_c.quads.is_empty(), "清零选零条带");
}

// ─────────────────────────
/// E-0256 增补十 / E-0333 Q-B：同一目标切详情不清命令。
#[test]
fn production_detail_tracks_runtime_flags_without_reselecting() {
    if !Path::new(CORPUS).join("war3.mpq").exists() {
        skip_or_fail(PathBuf::from("war3.mpq"));
        return;
    }
    let chain = war3::world_entry::WorldEntryChain::new(
        booty_session("detail"),
        NonZeroUsize::new(2).unwrap(),
        1,
    );
    let mut hud = bind_hud(&chain);
    hud.resize_viewport(800, 600);
    let mut snap = ncop_selection_snapshot(&chain.world_state());
    let handle = snap.script_units.units[0].handle;
    hud.apply_world(&snap, None);
    assert_eq!(hud.bind_command_cells(&[(0, 42)]), 1);
    for (flags, expected) in [(0x10000, 1), (0x02000000, 2), (0x04000000, 2), (0, 1)] {
        snap.selected_unit_attrs.entry(handle).or_default().flags_5c = flags;
        hud.apply_world(&snap, None);
        let view = hud.selection_view().unwrap();
        assert_eq!(view.class, SelectionClass::Building);
        assert_eq!(view.detail_index, expected, "flags={flags:#x}");
        assert_eq!(view.command_bindings[0], Some(42));
        let (_, stats) = hud.first_frame();
        let queue = stats
            .skins_resolved
            .iter()
            .any(|(key, _)| key == "BuildQueueBackdrop.blp");
        assert_eq!(queue, expected == 2, "{:?}", stats.skins_resolved);
        let [x, y] = hud.selection_name_anchor().expect("名称锚点");
        assert!((x - 403.4375).abs() < 0.001 && (y - 485.9375).abs() < 0.001);
    }
}

// 世界面：DotA 真档链（dota_lane 台架；语料门 skip-or-fail）
// ─────────────────────────

/// 对象库（地图覆写带）＋Profile 串表（selinfo 套件同源）。
fn obj_db() -> UnitObjDb {
    let mut chain = war3::objdb::EffectChain::open(Path::new(CORPUS)).expect("安装生效链");
    let map = Path::new(CORPUS).join("../DotA v6.83d.w3x");
    UnitObjDb::load_effective(&mut chain, Some(&map)).expect("对象库装载")
}

fn profile_table() -> TxtObjectTable {
    let mut table = TxtObjectTable::new();
    let mut chain = war3::objdb::EffectChain::open(Path::new(CORPUS)).expect("安装生效链");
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
    let map = Path::new(CORPUS).join("../DotA v6.83d.w3x");
    let mut archive = war3::mapload::MapArchive::open(&map).expect("地图包");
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

/// 开局能量圈真档链（阶段 4）：脚本选表选中 ncop → 对象字段面（名/isbldg/
/// 模型路径真档）→ 分类 Building → 条带（HP 在/MP 隐）→ SetUnit 运行期
/// （装载链全静＝外观值源零在档）。零硬编码特殊界面——全部经通用链。
#[test]
fn dota_lane_circle_of_power_real_chain() {
    let booted = match boot_opening_hud() {
        Ok(b) => b,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    let mut chain = booted.chain;
    let mut host = booted.host;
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
    let entities = chain.prelude().map(|p| &p.entities);
    let world = war3::game_hud::data::world_data(&snapshot, entities);
    assert_eq!(
        classify(&world),
        SelectionClass::Building,
        "能量圈=Building"
    );
    let face = world.selection.first().expect("选集面非空").clone();
    assert_eq!(face.obj_id, *b"ncop", "开局选中=能量圈类型");
    // 对象字段面真档（DotA 覆写带）：名/模型路径。
    let obj = face.obj.as_ref().expect("ncop 对象字段面");
    assert_eq!(obj.name.as_deref(), Some("Circle of Power"), "真档名");
    assert_eq!(
        obj.model_file.as_deref(),
        Some("buildings\\other\\CircleOfPower\\CircleOfPower"),
        "真档模型路径（umdl；世界模型同源字段透出）"
    );
    // E-0333 Q-B / E-0256 增补十：建筑身份本身不触发生产队列。
    // E-0264 CInfoBar 左下锚与宽高，E-0209 SimpleNameValue 的 Anchor TOP。
    let mut hud = bind_hud(&chain);
    hud.apply_world(&snapshot, entities);
    let selected = hud.selection_view().expect("开局 HUD");
    assert_eq!(selected.detail_index, 1, "空闲能量圈应使用单位详情");
    #[cfg(feature = "fontraster")]
    let provider = {
        let f = war3::menuflow::assemble::font::assemble_font_reads(&mut |p| hud.read_bytes(p))
            .expect("原版字体栈");
        let mut p =
            war3::render::AtlasGlyphProvider::new(f.cache, f.atlas, 0).with_font_file(f.file);
        if let Some(cjk) = f.cjk_cache {
            p = p.with_cjk_cache(cjk);
        }
        p
    };
    for (w, h) in [(800, 600), (1280, 720)] {
        hud.resize_viewport(w, h);
        let (_, stats) = hud.first_frame();
        assert!(stats.emission.contains(&"SimpleInfoPanelUnitDetail"));
        assert!(!stats.emission.contains(&"SimpleInfoPanelBuildingDetail"));
        assert!(!stats
            .skins_resolved
            .iter()
            .any(|(k, _)| k == "BuildQueueBackdrop.blp"));
        let [x, y] = hud.selection_name_anchor().expect("名称锚点");
        assert!((x - 0.4034375 * w as f32 / 0.8).abs() < 0.001, "{x}");
        assert!(
            (y - (h as f32 - 0.1140625 * h as f32 / 0.6)).abs() < 0.001,
            "{y}"
        );
        #[cfg(feature = "fontraster")]
        {
            let title = hud.selection_info_quads(&provider, None);
            assert!(!title.is_empty(), "能量圈名称未出字");
            let shadow = if w == 800 { [2.0, 2.0] } else { [3.0, 2.0] };
            assert_eq!(title.len() % 2, 0);
            for pair in title.chunks_exact(2) {
                assert_eq!(pair[0].color, [0.0, 0.0, 0.0, 1.0]);
                assert_eq!(pair[1].color, [1.0; 4]);
                for axis in 0..2 {
                    assert!((pair[0].dst[axis] - pair[1].dst[axis] - shadow[axis]).abs() < 0.001);
                }
            }
            let half_width = 0.188125 * w as f32 / 0.8 / 2.0;
            assert!(
                title.iter().all(|q| q.dst[0] >= x - half_width
                    && q.dst[2] <= x + half_width
                    && q.dst[1] >= y
                    && q.dst[3] <= h as f32),
                "名称越出底栏 {w}×{h}: {:?}",
                title.first()
            );
        }
    }
    #[cfg(feature = "fontraster")]
    {
        // 显式生命读数，不向真实开局快照补值。空名，隔离肖像区字形。
        let mut hp_snap = ncop_selection_snapshot(&snapshot);
        hp_snap.selected_obj_fields.clear();
        hp_snap
            .selected_unit_vitals
            .values_mut()
            .next()
            .unwrap()
            .life = Some(100.0);
        hud.apply_world(&hp_snap, None);
        let hp = hud.selection_info_quads(&provider, Some(0.011));
        assert!(!hp.is_empty(), "生命读数未出字");
        let [_, top, _, bottom] = hud.portrait_bar_rects()[0];
        assert!(
            hp.iter().all(|q| q.dst[1] >= top && q.dst[1] < bottom),
            "{:?}",
            hp.first()
        );
    }
    // 视图＋条带：vitals 状态记录缺席＝HP 读数缺席如实（ncop 车道无
    // SetUnitState 记录——vitals 供给=world_state 状态记录域，沿留面）；
    // MP 门隐（对象面负上限回退门同源缺席）。条带与读数同源门。
    let view = info_view_of(&selected, Some(1));
    assert_eq!(view.name.as_deref(), Some("Circle of Power"));
    assert!(view.hp.is_none(), "车道 ncop 无状态记录＝HP 读数缺席如实");
    assert!(view.mp.is_none(), "MP 门隐（manaN=−1000000 回退门）");
    let [hp, mp] = strip_specs(SelectionClass::Building, &view, 800.0, 600.0);
    assert_eq!(hp.is_some(), view.hp.is_some(), "HP 条与读数同源门");
    assert!(mp.is_none(), "条带显隐门（真档）");
    // SetUnit 运行期（真 face）：装载链全静＋尾段显隐门（存活缺席=Show 支
    // ＝尾段门式原样；MP 隐）。
    let mut rt = SetUnitRuntime::default();
    rt.sync(
        &set_unit_face(face.entity, Some(&face)),
        Some(portrait::UnitView {
            tag: portrait::UNIT_TAG,
            flags_20: 0,
        }),
    );
    assert_eq!(rt.last_load_path, 0, "外观查表值源零在档＝全静");
    assert_eq!(rt.bars_shown, [true, false], "尾段显隐门（真档）");
    println!(
        "PORTRAIT-FACE lane obj_id={} name={:?} model={:?} vitals_life={:?}",
        std::str::from_utf8(&face.obj_id).unwrap_or("?"),
        obj.name,
        obj.model_file,
        face.vitals.and_then(|v| v.life)
    );
}
