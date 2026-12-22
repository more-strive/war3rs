//! game_client 会话→HUD 动态面接线专项验收（2026-11-17 W2 写码班线F；纯消费
//! 零新 REA job）。
//!
//! 消费面（证据 ID 全在库）：
//! - **E-0255**（f5ead32e 消费面）：资源读数链 `resource_readout`（观察槽
//!   →/10；门＝本机容器 OBSERVER 格——E-0333 K3 勘正旧「结果码门」读法）/
//!   结果码投影层 4c（值域 {0,1,2,3}+缓存站+GOM 变体链）；
//! - **E-0333**（①／K3，2026-12-05 HUD-W 消费）：读数站门与结果码投影解耦
//!   ——结果码另走 `HudWiringReport::result_code`（本机槽 state 0 原值读）；
//!   腿三投影判据＝值域内非零∧一次性门（工程判据，投影时机未证 E-0209
//!   未决①；旧锚 `readout.result`／`game_over_armed` 被推翻，逐处改注）；
//! - **E-0255 取证增补一**（bcee4a16）：AGILE 子格两极模型锚+胜负布尔唯一
//!   写站+六键矩阵三列全谱（`game_hud::resources` 锚常量族，本套件钉值）；
//! - **E-0245**（写侧）：`TickExecCore.player_states` 值表=W1-B 资源域对接点
//!   （车道值表拷出快照源）；
//! - **E-0177/E-0193/E-0209**（GOM 变体/ctor 直建/帧族——game_hud 既有契约
//!   层，结构钉值 14/21 quads 与显隐位极性沿既有套件口径）。
//!
//! 任务口径验收三件（非截图）：
//! 1. **对局 HUD DrawList quad 计数>0 结构性证明**（ctor 四帧语料钉值 14）；
//! 2. **Ending 显隐位断言**（`vt+0xd4` 显示位=arena flags_c 位0 清）；
//! 3. game_hud 族回归+本套件。
//!
//! **输入诚实注记**：资源域值=显式输入投影态（**W2-D 玩家资源域未收口**，
//! 并行窗交付面——接线缝 `ResourceProjection` 两源：显式种子/车道值表拷出
//! 快照）；Ending 输入态=投影规则构造显式注记（离场链原子三步不可驻留，
//! game_hud_e0209 同口径）；本机槽=显式输入（宿主 +0x28 写方未接线）。
//!
//! 语料门：testdata 安装根+DotA v6.83d.w3x（缺失 panic 不静默绿）。

#![allow(dead_code)]

#[path = "../src/bin/game_client/session_hud.rs"]
mod session_hud;

use std::path::Path;

use session_hud::{HudSessionLink, ResourceOrigin, ResourceProjection};
use war3::game_hud::{HudAssetContext, HudRuntime};
use war3::game_session::{
    CommandResult, HudSnapshot, LoadPolicy, LoadSession, SessionCommand, StartOutcome,
};
use war3::glue::gameover::{ButtonWire, Variant};
use war3::glue::ingame::{screen::NO_SCREEN, Phase};
use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_entities::EntityId;
use war3::world_entry::WorldEntryChain;
use war3::world_state::ScriptUnitFace;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const DOTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);

/// ctor 四帧基线 quad 钉值（2026-12-12 WORLD-BLANK 定因窗勘正：四帧中
/// CinematicPanel ctor 期即 vt+0xd0 隐藏〔0x6f34b3f0，E-0193 事实B+CGAMEUI_CTOR_HIDE〕
/// 其余三帧零 Backdrop 纹理面 ⇒ 基线 12（CAM-CONSOLE 勘正）；
/// 显式显示态=CINE_SHOWN_QUADS 30）。
/// ctor 隐藏基线（CAM-CONSOLE 2026-12-12 勘正：控制台 Texture 面 9＋资源条
/// 图标 3＝12；CinematicPanel ctor 隐藏照旧）。
const BASELINE_QUADS: usize = 12;
/// 显式显示输入下的 CinematicPanel 发射钉值（E-0223 2026-12-01 CornerSize 勘误：2×9；
/// 触发源〔过场模式族〕未取证=产品零调用点，套件以显式显示驱动结构验收）。
const CINE_SHOWN_QUADS: usize = 30;
/// Ending 态 quad 钉值（基线 0+GameResultBackdrop 9=1 背景+8 边框片）。
/// Ending 增量钉值（CAM-CONSOLE 勘正：基线 12+背板 9）。
const ENDING_QUADS: usize = 21;

fn real_session() -> war3::game_session::GameSession {
    let path = Path::new(DOTA);
    assert!(path.exists(), "缺基准语料 DotA v6.83d.w3x");
    let policy = LoadPolicy {
        base_files: &["war3map.w3i"],
    };
    match LoadSession::new(path, policy).run() {
        StartOutcome::Started(s) => s,
        other => panic!("DotA 会话链应 Started：{other:?}"),
    }
}

fn bound_runtime(session: &war3::game_session::GameSession) -> HudRuntime {
    match HudRuntime::bind(session, HudAssetContext::new(CORPUS)) {
        Ok(rt) => rt,
        Err(e) => panic!("绑定失败：{e}"),
    }
}

// ─────────────────────────
// 验收③：quad>0 结构性证明+正常相位接线
// ─────────────────────────

/// 正常相位（WaitWorld）：显式投影态读数 /10 闭合+无结果码投影+ctor 四帧
/// quad 钉值>0（结构性证明——DrawList 实产，非截图）+GRD 隐藏位在身。
#[test]
fn wiring_normal_phase_readout_and_quads_positive() {
    let session = real_session();
    let mut rt = bound_runtime(&session);
    // 显式输入投影态（W2-D 未收口注记）：gold 域原值 5000（×10 编码）→读侧
    // /10=500；lumber 2500→250；结果码 0=未分胜负。
    let proj = ResourceProjection::explicit(&[(0, 0, 0), (0, 1, 5000), (0, 2, 2500)]);
    let mut link = HudSessionLink::new(0);
    let report = link.apply(&mut rt, &session, &proj);
    assert_eq!(report.phase, Phase::WaitWorld);
    assert_eq!(report.domain_origin, Some(ResourceOrigin::ExplicitSeed));
    let readout = report.readout.as_ref().expect("显式投影全槽在域");
    assert_eq!(readout.gold, 500, "×10 编码读侧 /10");
    assert_eq!(readout.lumber, 250);
    // E-0333 K3 改注：结果码不在读数面（另走 result_code）；读数站门＝OBSERVER
    // 格——观察槽＝本机槽时门不读（旧锚 readout.result／!game_over_armed 撤）。
    assert_eq!(report.result_code, Some(0));
    assert_eq!(readout.observer, None, "观察槽＝本机槽 ⇒ 门不读");
    assert!(report.result_projection.is_none(), "未触发不投影");

    // 结构性 quad 面：基线=CinematicPanel ctor 隐藏 ⇒ 零 quad（ctor 隐藏成员
    // 如实在表）；显式显示输入驱动 DrawList 实产（结构证明面——CinematicPanel
    // 2×9 九宫，E-0223 CornerSize 勘误同源），再回隐藏态。
    let (list, stats) = rt.first_frame();
    assert_eq!(stats.quads, BASELINE_QUADS, "ctor 隐藏基线=零 quad");
    assert_eq!(
        stats.ctor_hidden,
        vec!["CinematicPanel"],
        "ctor 隐藏成员在表"
    );
    assert_eq!(list.quads.len(), stats.quads);
    rt.apply_cinematic_visibility(true);
    let (shown_list, shown_stats) = rt.first_frame();
    assert_eq!(shown_stats.quads, CINE_SHOWN_QUADS, "显式显示=2×9 九宫发射");
    assert_eq!(shown_list.quads.len(), shown_stats.quads);
    assert!(
        shown_stats.missing_textures.is_empty(),
        "面板裸名纹理经解析域（resolved={} missing={:?})",
        shown_stats.skins_resolved.len(),
        shown_stats.missing_textures
    );
    rt.apply_cinematic_visibility(false);
    let (back_list, back_stats) = rt.first_frame();
    assert_eq!(back_stats.quads, BASELINE_QUADS, "隐藏恢复基线");
    assert_eq!(back_list, list, "隐藏恢复逐位同基线");
    // GRD 隐藏位在身（vt+0xd0 语义=置位0 隐）。
    let gr = rt
        .arena()
        .find_child("GameResultDialog")
        .expect("GRD 帧在场");
    assert_eq!(rt.arena().body(gr).flags_c & 1, 1, "非 Ending 隐藏位在身");
    // 幂等：同投影重施加=同报告（无重投影）。
    let report2 = link.apply(&mut rt, &session, &proj);
    assert_eq!(report2, report);
    assert_eq!(link.result_applied(), None);
}

// ─────────────────────────
// 验收②：结果码投影+Ending 链接线
// ─────────────────────────

/// 结果码 3（QuitOnly）→腿三工程判据（值域内非零∧一次性门；E-0333 K3：
/// 旧「读数站判据 armed」推翻）→apply_result_code 一次性施加→
/// 变体按钮显隐（Quit 恒显/Continue·Restart 隐）→Ending 投影经
/// apply_snapshot 同一通道显隐位在身→Ending quad 钉值 21。
#[test]
fn result_code_projection_drives_ending_chain() {
    let mut session = real_session();
    let mut rt = bound_runtime(&session);
    // 结果码 3=仅 Quit（E-0255 §2 值域定谳）；gold 8000→800。
    let proj = ResourceProjection::explicit(&[(0, 0, 3), (0, 1, 8000), (0, 2, 0)]);
    let mut link = HudSessionLink::new(0);
    let report = link.apply(&mut rt, &session, &proj);
    let readout = report.readout.as_ref().expect("投影在域");
    assert_eq!(
        report.result_code,
        Some(3),
        "结果码=本机槽 state 0 原值读（与读数站门无关——K3）"
    );
    assert_eq!(readout.observer, None);
    assert_eq!(
        report.result_projection,
        Some(Ok(3)),
        "结果码投影一次性施加"
    );
    // 层 4c 缓存站+层 4b 变体。
    assert_eq!(rt.result_code_cache(), Some(3));
    assert_eq!(rt.result_variant(), Some(Variant::QuitOnly));
    // 三按钮显隐位（变体 3：Quit 恒显、Continue/Restart 隐；同一承载=
    // arena flags_c 位0，E-0177 极性）。
    for b in war3::glue::gameover::GRD_BUTTONS {
        let frame = rt
            .arena()
            .find_child(b.name)
            .unwrap_or_else(|| panic!("{} 帧在场", b.name));
        let hidden = rt.arena().body(frame).flags_c & 1 == 1;
        match b.wire {
            ButtonWire::Cancel => assert!(!hidden, "{} Quit 恒显", b.name),
            _ => assert!(hidden, "{} 变体 QuitOnly 应隐", b.name),
        }
    }

    // Ending 输入态（投影规则构造显式注记——离场链原子三步不可驻留，
    // game_hud_e0209 同口径）：接线链腿一=会话相位直映（会话不可驻留
    // Ending），Ending 投影经 apply_snapshot 同一通道（腿一路由的同一层）。
    let ending_snap = HudSnapshot {
        phase: Phase::Ending,
        screen_enum: NO_SCREEN,
        ..session.hud_snapshot()
    };
    rt.apply_snapshot(&ending_snap);
    // Ending 显隐位断言（验收②）：vt+0xd4 显示位=arena flags_c 位0 清。
    let gr = rt
        .arena()
        .find_child("GameResultDialog")
        .expect("GRD 帧在场");
    assert!(
        rt.result_dialog_visible(),
        "Ending ⇒ 结果屏显示位在身（模型读面）"
    );
    assert_eq!(rt.arena().body(gr).flags_c & 1, 0, "显示位=清 +0xb0 位0");
    // Ending 动态发射：quad 钉值 21（基线 14+背板 7）+发射集含动态成员。
    let (_list, stats) = rt.first_frame();
    assert_eq!(stats.quads, ENDING_QUADS, "Ending=基线+GameResultBackdrop");
    assert!(stats.emission.contains(&"GameResultDialog"));

    // 真实离场链（ExitToMenu 原子三步穿 Ending）后：接线腿一驱动隐藏恢复
    // +一次性门不重投影（结果码仍 3 在域，但同码已施加）。
    match session.submit(SessionCommand::ExitToMenu) {
        CommandResult::Exited(phases) => assert_eq!(
            phases,
            vec![Phase::Ending, Phase::ScoreScreen, Phase::BackToGlue]
        ),
        other => panic!("离场链应 Exited：{other:?}"),
    }
    let report3 = link.apply(&mut rt, &session, &proj);
    assert_eq!(report3.phase, Phase::BackToGlue);
    assert!(!rt.result_dialog_visible(), "BackToGlue 隐藏恢复");
    assert_eq!(report3.result_projection, None, "一次性门：同码不重施加");
    assert_eq!(link.result_applied(), Some(3));
}

// ─────────────────────────
// 域外/缺席（结构化错误不猜）
// ─────────────────────────

/// 结果码域外（44=写方收窄沿留①污染面）：结果码原值保守透出（`result_code`），
/// 投影不投（值域门外显）、缓存站零扰动、GRD 保持隐藏、quad 结构面不变。
#[test]
fn out_of_domain_result_never_projects() {
    let session = real_session();
    let mut rt = bound_runtime(&session);
    let proj = ResourceProjection::explicit(&[(0, 0, 44), (0, 1, 5000), (0, 2, 0)]);
    let mut link = HudSessionLink::new(0);
    let report = link.apply(&mut rt, &session, &proj);
    let readout = report.readout.as_ref().expect("gold/lumber 在域");
    // E-0333 K3 改注：旧锚「域外按已分胜负保守读观察槽」推翻——读数站门＝
    // OBSERVER 格（观察槽＝本机槽时不读），与结果码值无关；原值自 result_code
    // 保守透出。
    assert_eq!(report.result_code, Some(44), "原值保守透出");
    assert_eq!(readout.observer, None, "门与结果码无关（K3）");
    assert_eq!(
        report.result_projection, None,
        "值域 0..=3 门外不投（写方收窄沿留①）"
    );
    assert_eq!(rt.result_code_cache(), None, "缓存站零扰动");
    let gr = rt
        .arena()
        .find_child("GameResultDialog")
        .expect("GRD 帧在场");
    assert_eq!(rt.arena().body(gr).flags_c & 1, 1, "GRD 保持隐藏");
    let (_l, stats) = rt.first_frame();
    assert_eq!(stats.quads, BASELINE_QUADS, "结构面不变");
    // 结构化行如实携带原值（HUD-WIRING 面可审计）。
    let line = session_hud::wiring_line(&report);
    assert!(line.contains("result=44"), "{line}");
    assert!(line.contains("result-code-projection=none"), "{line}");
}

/// 缺席域（空投影/缺车道）：读数结构化缺席（None 不猜 0）、无投影、
/// 结构 quad 面>0 不依赖域（ctor 四帧独立于资源域）。
#[test]
fn absent_domain_structural_none() {
    let session = real_session();
    let mut rt = bound_runtime(&session);
    let proj = ResourceProjection::absent();
    let mut link = HudSessionLink::new(0);
    let report = link.apply(&mut rt, &session, &proj);
    assert!(report.readout.is_none(), "缺席=None 不猜 0");
    assert_eq!(report.result_projection, None);
    assert_eq!(report.domain_origin, None, "缺席投影无来源");
    let (_l, stats) = rt.first_frame();
    assert_eq!(
        stats.quads, BASELINE_QUADS,
        "结构 quad 面独立于资源域（ctor 隐藏基线）"
    );
    assert_eq!(stats.ctor_hidden, vec!["CinematicPanel"]);
    // 结构化行缺席面。
    let line = session_hud::wiring_line(&report);
    assert!(line.contains("readout[absent]"), "{line}");
    assert!(line.contains("domain=absent"), "{line}");
}

// ─────────────────────────
// 域快照供给（车道两源）
// ─────────────────────────

/// 域快照供给（`domain_snapshot` 单一源）：缺车道=显式空投影（结构化缺席）；
/// 空核快照=ScriptLaneSnapshot 来源（值表空=缺席，不补零）。
#[test]
fn domain_snapshot_sources_fallback_and_lane_label() {
    let session = real_session();
    let mut rt = bound_runtime(&session);
    let slots = std::num::NonZeroUsize::new(1).unwrap();
    // 缺车道（未 install_script_lane）→ 显式空投影。
    let chain = WorldEntryChain::new(session, slots, 0);
    let proj = session_hud::domain_snapshot(&chain.world_state(), &[0]);
    assert_eq!(proj.origin(), None, "缺车道=缺席投影");
    let mut link = HudSessionLink::new(0);
    let report = link.apply(&mut rt, chain.session(), &proj);
    assert!(report.readout.is_none());
    let (_l, stats) = rt.first_frame();
    assert_eq!(stats.quads, BASELINE_QUADS);

    // 车道源标签：空核拷出=ScriptLaneSnapshot（值表空→读数缺席如实）。
    let core = TickExecCore::new();
    let snap = ResourceProjection::from_tick_core(&core, &[0]);
    assert_eq!(snap.origin(), Some(ResourceOrigin::ScriptLaneSnapshot));
    // E-0269 IsPlayerObserver 与 E-0333 H4 同读 +0xf0，保留原始缺格诊断。
    use war3::game_hud::resources::read_chain::{PS_GOLD, PS_OBSERVER};
    assert_eq!(proj.station_value(0, PS_OBSERVER), None);
    assert_eq!(snap.state_value(0, PS_OBSERVER), None);
    assert_eq!(snap.station_value(0, PS_OBSERVER), Some(0));
    assert_eq!(snap.station_value(1, PS_OBSERVER), None);
    assert_eq!(snap.station_value(0, PS_GOLD), None);
    let mut local_core = TickExecCore::new();
    local_core.map_host_mut().local_slot = Some(0);
    let local = ResourceProjection::from_tick_core(&local_core, &[0, 1]);
    assert_eq!(local.station_value(0, PS_GOLD), Some(0));
    assert_eq!(local.state_value(0, PS_GOLD), None);
    assert_eq!(local.station_value(1, PS_GOLD), None);
    let mut observing = TickExecCore::new();
    observing.set_player_observer(0, true);
    let observed = ResourceProjection::from_tick_core(&observing, &[0]);
    assert_eq!(observed.station_value(0, PS_OBSERVER), Some(1));
    assert_eq!(snap.station_value(0, PS_OBSERVER), Some(0));
    let raw = ResourceProjection::explicit(&[(0, PS_OBSERVER, 1)]);
    assert_eq!(raw.station_value(0, PS_OBSERVER), Some(1));
    let report = link.apply(&mut rt, chain.session(), &snap);
    assert!(report.readout.is_none(), "空核快照=缺席不猜 0");
    assert_eq!(
        report.domain_origin,
        Some(ResourceOrigin::ScriptLaneSnapshot)
    );
    let line = session_hud::wiring_line(&report);
    assert!(line.contains("domain=script-lane-snapshot"), "{line}");
}

/// 域槽集（本机槽+显式观察槽覆盖——快照拷贝面单一源）。
#[test]
fn domain_slots_dedup_local_and_observed() {
    assert_eq!(session_hud::domain_slots(0, None), vec![0]);
    assert_eq!(session_hud::domain_slots(2, Some(2)), vec![2]);
    assert_eq!(session_hud::domain_slots(2, Some(5)), vec![2, 5]);
}

#[test]
fn world_frame_projects_selection_without_interrupting_resources() {
    let session = real_session();
    let mut hud = bound_runtime(&session);
    let slots = std::num::NonZeroUsize::new(1).unwrap();
    let chain = WorldEntryChain::new(session, slots, 0);
    let mut snapshot = chain.world_state();
    let mut link = HudSessionLink::new(0);
    let domain = ResourceProjection::explicit(&[(0, 0, 0), (0, 1, 5000), (0, 2, 2500)]);

    let alpha = ScriptUnitFace {
        entity: EntityId::new(10),
        handle: 1010,
        obj_id: *b"u001",
        owner: 0,
        team_color: None,
        x: 24.0,
        y: -8.0,
        face: 90.0,
    };
    let beta = ScriptUnitFace {
        entity: EntityId::new(11),
        handle: 1011,
        obj_id: *b"u002",
        x: -5.0,
        ..alpha
    };
    snapshot.script_units.units = Box::new([alpha, beta]);
    snapshot.script_units.ledger = 2;

    let (_, initial) = link.apply_world(&mut hud, &snapshot, None, &domain);
    assert!(initial.first_apply);
    assert!(hud.world_data().unwrap().selection.is_empty());
    let (base_draw, _) = hud.first_frame();

    snapshot.selection.push(alpha.entity);
    let (_, selected) = link.apply_world(&mut hud, &snapshot, None, &domain);
    assert_eq!(&*selected.selection_added, &[alpha.entity]);
    assert_eq!(hud.world_data().unwrap().selection[0].unit, Some(alpha));

    snapshot.selection[0] = beta.entity;
    snapshot.clock.game_ms = 25;
    let (report, switched) = link.apply_world(&mut hud, &snapshot, None, &domain);
    assert_eq!(&*switched.selection_added, &[beta.entity]);
    assert_eq!(&*switched.selection_removed, &[alpha.entity]);
    assert_eq!(switched.game_ms, Some((0, 25)));
    let world = hud.world_data().unwrap();
    assert_eq!(world.selection.len(), 1);
    assert_eq!(world.selection[0].unit, Some(beta));
    assert!(world.unresolved_selection.is_empty());
    let readout = report.readout.expect("资源读数");
    assert_eq!((readout.gold, readout.lumber), (500, 250));

    snapshot.selection.clear();
    let (_, cleared) = link.apply_world(&mut hud, &snapshot, None, &domain);
    assert!(cleared.selection_cleared);
    assert_eq!(&*cleared.selection_removed, &[beta.entity]);
    assert!(hud.world_data().unwrap().selection.is_empty());
    assert_eq!(hud.first_frame().0, base_draw);
}
