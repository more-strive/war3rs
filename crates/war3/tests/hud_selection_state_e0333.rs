//! 对局底部 HUD 选中态呈现与控件命中（2026-12-17 消费窗；E-0333 空选增补
//! ＋E-0264 CInfoBar 构造锚＋E-0209 SimpleInfoPanel 域＋E-0328 本地选集）。
//!
//! # 输入来源（显式快照）
//!
//! 本套件**不**从输入设备或真实 DotA 地图产生选择：所有状态都由显式构造的
//! `WorldStateSnapshot.selection` / `selection_from_script` /
//! `script_units` / `selected_unit_vitals` 驱动，经
//! [`HudRuntime::apply_world`] 投影为 `HudWorldData`（`SelectedEntityFace`）。
//! 命令按钮内容是后续命令装配任务的输入面，由显式
//! [`HudRuntime::bind_command_cells`] 登记（快照无命令卡数据源）。真实 DotA
//! 菜单 Play 的遮盖切换由 `game_client::world_build` 既有产品测试另行覆盖。
//!
//! # 验收面
//!
//! 1. 冷启动空选：背包遮盖发射，单位详情不发射，肖像内容缺席，三格命令栏
//!    零绑定零命中；全待解析选择不发射遮盖也不发射详情。
//! 2. 选中普通单位或酒馆：详情帧 `SimpleInfoPanelUnitDetail` 发射；肖像读数
//!    按 `SelectedEntityFace.vitals` 经 `portrait::bars::refresh_bars` 派生
//!    （HP=上取整量化、MP=截断量化），缺项保持缺席。
//! 3. A→B→清空→重选 A：详情、肖像、命令绑定与命中目标随选集目标变化清空/
//!    重建；同数据重施加幂等。
//! 4. 同域回归见外部套件（固定底栏/小地图/F10 局内菜单）；本套件核对首帧
//!    发射集仍含 ctor 四帧基线且不夹带详情帧名。

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use war3::game_hud::selection::{
    command_bar_rect, command_cell_rects, SelectionClass, COMMAND_CELLS, DETAIL_INDEX_UNIT,
};
use war3::game_hud::{HudAssetContext, HudRuntime};
use war3::game_session::{self, LoadPolicy, StartOutcome};
use war3::world_entities::EntityId;
use war3::world_entry::WorldEntryChain;
use war3::world_state::{ScriptUnitFace, ScriptUnitsFace, UnitVitals};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn booty_path(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("hud_selection_booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

fn loaded_session(tag: &str) -> game_session::GameSession {
    let tmp = booty_path(tag);
    let out = game_session::LoadSession::new(&tmp, LoadPolicy::default()).run();
    let _ = std::fs::remove_file(&tmp);
    match out {
        StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 应成功入会话，得 {other:?}"),
    }
}

fn mk_chain(tag: &str) -> WorldEntryChain {
    WorldEntryChain::new(loaded_session(tag), NonZeroUsize::new(2).unwrap(), 1)
}

fn bind_hud(chain: &WorldEntryChain) -> HudRuntime {
    match HudRuntime::bind(chain.session(), HudAssetContext::new(CORPUS)) {
        Ok(rt) => rt,
        Err(e) => panic!("HUD 绑定失败：{e}"),
    }
}

/// 显式脚本单位行（普通单位 `hfoo` / 酒馆 `n008`）。
fn script_unit(entity: u32, handle: i32, obj_id: &[u8; 4]) -> ScriptUnitFace {
    ScriptUnitFace {
        entity: EntityId::new(entity),
        handle,
        obj_id: *obj_id,
        owner: 0,
        team_color: None,
        x: 100.0,
        y: 200.0,
        face: 0.0,
    }
}

/// 显式世界快照：仅选集与脚本单位表/状态表（其余字段沿 Booty Bay 装载快照）。
fn selection_snapshot(
    base: &war3::world_state::WorldStateSnapshot,
    units: Vec<ScriptUnitFace>,
    selection: Vec<EntityId>,
    vitals: &[(i32, UnitVitals)],
) -> war3::world_state::WorldStateSnapshot {
    let mut snap = base.clone();
    snap.selection = selection;
    snap.selection_from_script = true;
    snap.script_units = ScriptUnitsFace {
        units: units.into_boxed_slice(),
        ledger: 2,
    };
    snap.selected_unit_vitals = vitals.iter().copied().collect();
    snap
}

fn is_cover(path: &str) -> bool {
    path.to_ascii_lowercase()
        .ends_with("uitile-inventorycover.blp")
}

fn detail_frame_visible(rt: &mut HudRuntime, name: &str) -> bool {
    rt.first_frame().1.emission.iter().any(|n| *n == name)
}

#[test]
fn explicit_snapshot_empty_selection_shows_cover_without_detail_portrait_or_hits() {
    let chain = mk_chain("empty");
    let mut rt = bind_hud(&chain);
    let base = chain.world_state();
    assert_eq!(base.hud.phase, war3::glue::ingame::Phase::WaitWorld);
    assert!(base.hud.phase.is_in_game());
    rt.apply_world(&base, None);

    let view = rt.selection_view().expect("世界数据已施加");
    assert_eq!(view.class, SelectionClass::Empty);
    assert_eq!(view.entity, None);
    assert!(view.cover);
    assert_eq!(view.detail_index, 7, "清空态 Detail 索引 7");
    assert!(view.detail_frame.is_none(), "空选无详情帧");
    assert!(!view.portrait.present);
    assert!(view.portrait.hp.is_none() && view.portrait.mp.is_none());
    assert!(view.command_bindings.iter().all(|b| b.is_none()));
    assert!(view.command_hits.iter().all(|h| h.is_none()));

    let (list, stats) = rt.first_frame();
    assert!(
        stats.textures.iter().any(|p| is_cover(p)),
        "空选发射背包遮盖：{:?}",
        stats.textures
    );
    assert!(stats
        .textures
        .iter()
        .all(|p| !p.contains("SimpleInfoPanel")));
    assert!(
        !stats.emission.iter().any(|n| n.contains("SimpleInfoPanel")),
        "空选不发射详情帧：{:?}",
        stats.emission
    );
    assert!(stats.missing_textures.is_empty(), "{stats:?}");
    // 固定底栏 ctor 四帧基线仍在发射集（ConsoleUI 等）。
    for name in [
        "ConsoleUI",
        "ResourceBarFrame",
        "UpperButtonBarFrame",
        "CinematicPanel",
    ] {
        assert!(stats.emission.contains(&name), "缺底栏帧 {name}");
    }
    let cover_quads: Vec<_> = list
        .quads
        .iter()
        .filter(|q| {
            list.textures
                .get(q.texture as usize)
                .is_some_and(|p| is_cover(p))
        })
        .collect();
    assert_eq!(cover_quads.len(), 1, "恰一幅遮盖 quad");
    let q = cover_quads[0];
    let [x0, y0, x1, y1] = q.dst;
    assert!((x0 - 472.0).abs() < 0.001 && (y0 - 425.0).abs() < 0.001);
    assert!((x1 - 600.0).abs() < 0.001 && (y1 - 600.0).abs() < 0.001);
    assert_eq!(q.uv, [0.31640625, 0.0, 1.0, 1.0]);

    // 空选时显式命令绑定被拒：零绑定零命中。
    assert_eq!(rt.bind_command_cells(&[(0, 7)]), 0);
    let rects = command_cell_rects(command_bar_rect(800.0, 600.0));
    let center = [
        (rects[0][0] + rects[0][2]) * 0.5,
        (rects[0][1] + rects[0][3]) * 0.5,
    ];
    assert_eq!(rt.command_button_at(center), None);
    assert!(rt.command_button_bounds().iter().all(|b| b.is_none()));

    // 待解析选择（选集非空但无可解析对象）：不发射遮盖，也不发射详情。
    let mut pending = base.clone();
    pending.selection = vec![EntityId::new(0xdead_beef)];
    pending.selection_from_script = true;
    pending.script_units = ScriptUnitsFace::empty();
    rt.apply_world(&pending, None);
    let view = rt.selection_view().unwrap();
    assert_eq!(view.class, SelectionClass::Pending);
    assert!(!view.cover);
    assert!(view.detail_frame.is_none());
    let (list, stats) = rt.first_frame();
    assert!(stats.textures.iter().all(|p| !is_cover(p)));
    assert!(list.quads.iter().all(|q| {
        !list
            .textures
            .get(q.texture as usize)
            .is_some_and(|p| is_cover(p))
    }));
    assert!(stats.missing_textures.is_empty(), "{stats:?}");
}

#[test]
fn explicit_snapshot_unit_and_tavern_update_detail_portrait_with_absent_data_blank() {
    let chain = mk_chain("unit");
    let mut rt = bind_hud(&chain);
    let base = chain.world_state();
    let a = script_unit(10, 0x10_0001, b"hfoo");
    let tavern = script_unit(20, 0x10_0002, b"n008");
    // 普通单位：显式 vitals（生命 100/250，法力 40/80）。
    let vitals_a = UnitVitals {
        life: Some(100.0),
        max_life: Some(250.0),
        mana: Some(40.0),
        max_mana: Some(80.0),
    };

    let snap = selection_snapshot(
        &base,
        vec![a, tavern],
        vec![a.entity],
        &[(a.handle, vitals_a)],
    );
    rt.apply_world(&snap, None);
    let view = rt.selection_view().unwrap();
    assert_eq!(view.class, SelectionClass::Unit);
    assert_eq!(view.entity, Some(a.entity));
    assert!(!view.cover);
    assert_eq!(view.detail_index, DETAIL_INDEX_UNIT);
    let detail = view.detail_frame.expect("活跃单位详情帧");
    assert_eq!(detail.name, "SimpleInfoPanelUnitDetail");
    assert_eq!(detail.index, DETAIL_INDEX_UNIT);
    let p = &view.portrait;
    assert!(p.present);
    let hp = p.hp.as_ref().expect("HP 读数");
    assert_eq!((hp.current, hp.maximum), (100, 250));
    assert_eq!(hp.text, "100 / 250");
    assert_ne!(hp.colour, 0);
    let mp = p.mp.as_ref().expect("MP 读数");
    assert_eq!((mp.current, mp.maximum), (40, 80));
    assert_eq!(mp.text, "40 / 80");
    assert_eq!(mp.colour, war3::game_hud::portrait::bars::MP_BASE_COLOR);

    let (list, stats) = rt.first_frame();
    assert!(
        stats
            .emission
            .iter()
            .any(|n| *n == "SimpleInfoPanelUnitDetail"),
        "单位详情进入发射集：{:?}",
        stats.emission
    );
    assert!(stats.missing_textures.is_empty(), "{stats:?}");
    assert!(stats.textures.iter().all(|p| !is_cover(p)));
    assert!(!list.quads.is_empty(), "首帧含固定底栏与详情子树 quad");

    // 酒馆 n008：无 vitals → 肖像激活但双读数缺席（不补零、不猜值）。
    let snap = selection_snapshot(&base, vec![a, tavern], vec![tavern.entity], &[]);
    rt.apply_world(&snap, None);
    let view = rt.selection_view().unwrap();
    assert_eq!(view.class, SelectionClass::Unit);
    assert_eq!(view.entity, Some(tavern.entity));
    assert!(view.portrait.present);
    assert!(view.portrait.hp.is_none(), "酒馆缺生命数据=缺席");
    assert!(view.portrait.mp.is_none(), "酒馆缺法力数据=缺席");
    assert!(detail_frame_visible(&mut rt, "SimpleInfoPanelUnitDetail"));

    // 非整读数：HP 上取整量化（12.3/50.7→13/51），MP 直截断（3.9/10.2→3/10）。
    let partial = UnitVitals {
        life: Some(12.3),
        max_life: Some(50.7),
        mana: Some(3.9),
        max_mana: Some(10.2),
    };
    let b = script_unit(40, 0x10_0004, b"hpea");
    let snap = selection_snapshot(
        &base,
        vec![a, tavern, b],
        vec![b.entity],
        &[(b.handle, partial)],
    );
    rt.apply_world(&snap, None);
    let view = rt.selection_view().unwrap();
    let hp = view.portrait.hp.as_ref().expect("HP 上取整量化");
    assert_eq!((hp.current, hp.maximum), (13, 51));
    assert_eq!(hp.text, "13 / 51");
    let mp = view.portrait.mp.as_ref().expect("MP 直截断量化");
    assert_eq!((mp.current, mp.maximum), (3, 10));
    assert_eq!(mp.text, "3 / 10");

    // 无法力上限（max_mana=0）→ MP 门关缺席；仅 life/max_life → HP 在。
    let no_mana = UnitVitals {
        life: Some(7.0),
        max_life: Some(20.0),
        mana: Some(5.0),
        max_mana: Some(0.0),
    };
    let snap = selection_snapshot(&base, vec![b], vec![b.entity], &[(b.handle, no_mana)]);
    rt.apply_world(&snap, None);
    let view = rt.selection_view().unwrap();
    assert_eq!(view.portrait.hp.as_ref().unwrap().text, "7 / 20");
    assert!(view.portrait.mp.is_none(), "max_mana=0 → MP 门关缺席");
}

#[test]
fn explicit_snapshot_select_switch_clear_reselect_updates_detail_portrait_buttons_and_hits() {
    let chain = mk_chain("switch");
    let mut rt = bind_hud(&chain);
    let base = chain.world_state();
    let a = script_unit(50, 0x20_0001, b"hfoo");
    let b = script_unit(60, 0x20_0002, b"n008");
    let vitals_a = UnitVitals {
        life: Some(100.0),
        max_life: Some(100.0),
        mana: None,
        max_mana: None,
    };
    let vitals_b = UnitVitals {
        life: Some(30.0),
        max_life: Some(60.0),
        mana: Some(20.0),
        max_mana: Some(40.0),
    };

    // 空选起点（冷启动）。
    rt.apply_world(&base, None);
    assert_eq!(rt.selection_view().unwrap().class, SelectionClass::Empty);
    assert_eq!(rt.selection_target_changes(), 1);
    assert!(!detail_frame_visible(&mut rt, "SimpleInfoPanelUnitDetail"));
    assert!(rt.first_frame().1.textures.iter().any(|p| is_cover(p)));

    // 选择 A：详情出现，命令栏绑定 3 格，命中仅在这 3 格内。
    let snap_a = selection_snapshot(&base, vec![a], vec![a.entity], &[(a.handle, vitals_a)]);
    rt.apply_world(&snap_a, None);
    let view = rt.selection_view().unwrap();
    assert_eq!(view.class, SelectionClass::Unit);
    assert_eq!(view.detail_frame.unwrap().name, "SimpleInfoPanelUnitDetail");
    assert!(detail_frame_visible(&mut rt, "SimpleInfoPanelUnitDetail"));
    assert_eq!(view.portrait.hp.as_ref().unwrap().text, "100 / 100");
    assert!(view.portrait.mp.is_none());
    assert_eq!(rt.bind_command_cells(&[(0, 11), (2, 22), (7, 33)]), 3);
    let rects = command_cell_rects(command_bar_rect(800.0, 600.0));
    let center = |cell: usize| {
        [
            (rects[cell][0] + rects[cell][2]) * 0.5,
            (rects[cell][1] + rects[cell][3]) * 0.5,
        ]
    };
    let view = rt.selection_view().unwrap();
    assert_eq!(view.command_bindings[0], Some(11));
    assert_eq!(view.command_bindings[2], Some(22));
    assert_eq!(view.command_bindings[7], Some(33));
    assert_eq!(view.command_bindings[1], None);
    for cell in 0..COMMAND_CELLS {
        let hit = rt.command_button_at(center(cell));
        let expect = matches!(cell, 0 | 2 | 7).then_some(cell);
        assert_eq!(hit, expect, "A 命中格 {cell}");
        assert_eq!(view.command_hits[cell].is_some(), expect.is_some());
    }
    // 半开区间边界：格子左/上边界命中本格，右/下边界不命中本格。
    let [x0, y0, x1, y1] = rects[0];
    assert_eq!(rt.command_button_at([x0, y0]), Some(0));
    assert_eq!(rt.command_button_at([x1, y0]), None, "右边界属邻格但不归 0");
    assert_eq!(rt.command_button_at([x0, y1]), None, "下边界属下一行不归 0");
    let changes_after_a = rt.selection_target_changes();
    assert_eq!(changes_after_a, 2);

    // 幂等重施加：零目标变化、零命令清理、绑定保留。
    rt.apply_world(&snap_a, None);
    assert_eq!(rt.selection_target_changes(), changes_after_a);
    assert_eq!(rt.selection_view().unwrap().command_bindings[0], Some(11));

    // 切换 B：目标变化沿清空 A 的 12 格命令绑定与命中；肖像改 B 读数；详情仍在。
    let snap_b = selection_snapshot(
        &base,
        vec![a, b],
        vec![b.entity],
        &[(a.handle, vitals_a), (b.handle, vitals_b)],
    );
    rt.apply_world(&snap_b, None);
    let view = rt.selection_view().unwrap();
    assert_eq!(view.class, SelectionClass::Unit);
    assert_eq!(view.entity, Some(b.entity));
    assert_eq!(rt.selection_target_changes(), changes_after_a + 1);
    assert!(view.command_bindings.iter().all(|x| x.is_none()));
    for cell in 0..COMMAND_CELLS {
        assert_eq!(
            rt.command_button_at(center(cell)),
            None,
            "切换 B 后格 {cell} 无遗留命中"
        );
    }
    assert_eq!(view.portrait.hp.as_ref().unwrap().text, "30 / 60");
    assert_eq!(view.portrait.mp.as_ref().unwrap().text, "20 / 40");
    assert!(detail_frame_visible(&mut rt, "SimpleInfoPanelUnitDetail"));
    // B 重新绑定 1 格：命中只随之更新。
    assert_eq!(rt.bind_command_cells(&[(5, 44)]), 1);
    assert_eq!(rt.command_button_at(center(5)), Some(5));
    assert_eq!(rt.command_button_at(center(0)), None);

    // 清空：遮盖回来，详情隐藏/不发射，肖像缺席，命令栏全清零命中，Detail op=Hide。
    rt.apply_world(&base, None);
    let view = rt.selection_view().unwrap();
    assert_eq!(view.class, SelectionClass::Empty);
    assert!(view.cover);
    assert!(view.detail_frame.is_none());
    assert!(!view.portrait.present);
    assert!(view.portrait.hp.is_none() && view.portrait.mp.is_none());
    assert!(view.command_bindings.iter().all(|x| x.is_none()));
    for cell in 0..COMMAND_CELLS {
        assert_eq!(
            rt.command_button_at(center(cell)),
            None,
            "清空后格 {cell} 零命中"
        );
    }
    let (list, stats) = rt.first_frame();
    assert!(!stats
        .emission
        .iter()
        .any(|n| *n == "SimpleInfoPanelUnitDetail"));
    assert!(stats.textures.iter().any(|p| is_cover(p)), "清空恢复遮盖");
    assert!(list.quads.iter().any(|q| {
        list.textures
            .get(q.texture as usize)
            .is_some_and(|p| is_cover(p))
    }));
    assert!(stats.missing_textures.is_empty(), "{stats:?}");
    let ops = rt.selection_detail_ops();
    assert!(
        matches!(
            ops.first(),
            Some(war3::game_hud::portrait::DetailOp::Hide(_))
        ),
        "清空沿产生 Hide 操作：{ops:?}"
    );

    // 重选 A：详情重新显示/发射，肖像回 A 读数（无 MP），命令栏需重新绑定才命中。
    rt.apply_world(&snap_a, None);
    let view = rt.selection_view().unwrap();
    assert_eq!(view.class, SelectionClass::Unit);
    assert_eq!(view.entity, Some(a.entity));
    assert_eq!(view.detail_frame.unwrap().name, "SimpleInfoPanelUnitDetail");
    assert_eq!(view.portrait.hp.as_ref().unwrap().text, "100 / 100");
    assert!(view.portrait.mp.is_none());
    assert!(view.command_bindings.iter().all(|x| x.is_none()));
    assert!(
        detail_frame_visible(&mut rt, "SimpleInfoPanelUnitDetail"),
        "重选 A 详情重新发射"
    );
    assert!(rt.first_frame().1.textures.iter().all(|p| !is_cover(p)));
    let ops = rt.selection_detail_ops();
    assert!(
        matches!(
            ops.first(),
            Some(war3::game_hud::portrait::DetailOp::Show(_))
        ),
        "重选沿产生 Show 操作：{ops:?}"
    );
    assert_eq!(rt.bind_command_cells(&[(0, 11), (2, 22)]), 2);
    assert_eq!(rt.command_button_at(center(0)), Some(0));
    assert_eq!(rt.command_button_at(center(2)), Some(2));
    assert_eq!(rt.command_button_at(center(5)), None);
}
