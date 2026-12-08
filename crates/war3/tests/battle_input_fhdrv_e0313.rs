//! INPUT-W5 验收套件（E-0313 增补 INPUT-FHDRV-EV2，2026-12-08）。
//!
//! - 权威面：`docs/evidence/e0313.md`「增补（INPUT-FHDRV-EV2）」§A–§G。
//! - 验收向量：`evidence/summaries/e0313j-fhdrv-ev2-static.txt`（95/95 PASS，LF 归一 sha256 钉）。
//! - 消费窗零 REA job、零 War3.exe 启动/attach；期望值全部自摘要机械解析。

#![allow(dead_code)]

use std::path::PathBuf;
use war3::game_input::layout_anchors::world_render_boundary as wrb;
use war3::game_input::modes::{
    HoverModeLifecycle, CBUILD_MODE_VT, CGAMEUI_CTOR_INIT_HOVER_REG, FN_REPICK_CACHED_CURSOR,
    HOVER_MODE_REGISTRATIONS,
};
use war3::game_input::mouse_event::{
    anchors as me, clear_layout_out, scale_os_to_ui, CMouseEvent, MouseEventMirror, Slot46Kind,
    Slot48Kind,
};
use war3::game_input::router_arms::mouse_codes;
use war3::game_input::world_pick::{
    track_events as te, trackable_on_track, world_hover_clear, world_pick_hover_step, HoverEmit,
    HoverTrackState, HoveredEntity, PickEntityKind, WorldPickInput, WorldPickResult,
};

mod common;

const SUMMARY_REL: &str = "evidence/summaries/e0313j-fhdrv-ev2-static.txt";
const SUMMARY_LF_SHA256: &str = "c992dfde4b417db87e1254ad4800ec96f59f1c5b870716c16e8ddd8dbc070804";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn load_pinned_summary() -> String {
    let raw = std::fs::read(repo_root().join(SUMMARY_REL)).expect("read summary");
    let lf: Vec<u8> = raw.into_iter().filter(|&b| b != b'\r').collect();
    let got: String = common::sha256(&lf)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(
        got, SUMMARY_LF_SHA256,
        "e0313j-fhdrv-ev2-static.txt LF sha256 钉失配"
    );
    let text = String::from_utf8(lf).expect("utf-8 summary");
    assert!(
        text.lines().any(|l| l.trim() == "checks: 95 / 95"),
        "摘要计数行必须为 checks: 95 / 95"
    );
    text
}

fn hex_after(line: &str, key: &str) -> u32 {
    let idx = line
        .find(key)
        .unwrap_or_else(|| panic!("missing {key} in {line}"));
    let rest = &line[idx + key.len()..];
    let rest = rest.strip_prefix("0x").unwrap_or(rest);
    let hex: String = rest.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
    u32::from_str_radix(&hex, 16).unwrap_or_else(|e| panic!("bad hex {hex} in {line}: {e}"))
}

fn find_line<'a>(text: &'a str, needle: &str) -> &'a str {
    text.lines()
        .find(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("summary missing line containing `{needle}`"))
}

// ─────────────────────────
// C-EV2-1：输入域 / 世界渲染选圈域边界登记（零 render/ 改动）
// ─────────────────────────

#[test]
fn c_ev2_1_world_render_boundary_anchors() {
    let s = load_pinned_summary();
    let l_sel = find_line(&s, ".?AVCSelectable@@");
    assert_eq!(wrb::VT_CSELECTABLE, hex_after(l_sel, "vt="));
    assert_eq!(wrb::FN_CSELECTABLE_SLOT96, hex_after(l_sel, "slot96="));
    assert_eq!(wrb::FN_CSELECTABLE_SLOT104, hex_after(l_sel, "slot104="));

    let l_item = find_line(&s, ".?AVCItem@@");
    assert_eq!(wrb::VT_CITEM, hex_after(l_item, "vt="));
    assert_eq!(wrb::FN_CSELECTABLE_SLOT104, hex_after(l_item, "slot104="));

    let l_dest = find_line(&s, ".?AVCDestructable@@");
    assert_eq!(wrb::VT_CDESTRUCTABLE, hex_after(l_dest, "vt="));

    let l_unit = find_line(&s, ".?AVCUnit@@");
    assert_eq!(wrb::VT_CUNIT, hex_after(l_unit, "vt="));
    assert_eq!(wrb::FN_CUNIT_SLOT96, hex_after(l_unit, "slot96="));
    assert_eq!(wrb::FN_CUNIT_SLOT104, hex_after(l_unit, "slot104="));

    let l_batch = find_line(&s, "-> @0x6f36884c (唯一 E8) FUN_6f368e90");
    assert_eq!(wrb::SITE_SLOT11_CALL_BATCH_SYNC, hex_after(l_batch, "@"));
    assert_eq!(wrb::FN_WORLD_BATCH_SYNC, hex_after(l_batch, "FUN_"));
    assert_eq!(wrb::FN_SYNC_UNIT, 0x6f37_0920);
    assert_eq!(wrb::FN_SYNC_DESTRUCTABLE, 0x6f36_f950);
    assert_eq!(wrb::FN_SYNC_ITEM, 0x6f37_0160);
}

// ─────────────────────────
// C-EV2-2：FUN_6f36ec40 业务名翻案＋三路实体分流＋CTrackable::OnTrack＋FUN_6f36c240
// ─────────────────────────

#[test]
fn c_ev2_2_world_pick_and_trackable_on_track() {
    let s = load_pinned_summary();

    // 四事件类 RTTI 与 ctor 对拍。
    let l_gclick = find_line(&s, ".?AVCGhostSpriteClickEvent@@");
    assert_eq!(te::VT_GHOST_SPRITE_CLICK, hex_after(l_gclick, "vt="));
    assert_eq!(te::CTOR_GHOST_SPRITE_CLICK, hex_after(l_gclick, "ctor "));

    let l_strack = find_line(&s, ".?AVCSpriteTrackEvent@@");
    assert_eq!(te::VT_SPRITE_TRACK, hex_after(l_strack, "vt="));
    assert_eq!(te::CTOR_SPRITE_TRACK, hex_after(l_strack, "ctor "));

    let l_gtrack = find_line(&s, ".?AVCGhostSpriteTrackEvent@@");
    assert_eq!(te::VT_GHOST_SPRITE_TRACK, hex_after(l_gtrack, "vt="));
    assert_eq!(te::CTOR_GHOST_SPRITE_TRACK, hex_after(l_gtrack, "ctor "));

    let l_ttrack = find_line(&s, ".?AVCTrackableTrackEvent@@");
    assert_eq!(te::VT_TRACKABLE_TRACK, hex_after(l_ttrack, "vt="));
    assert_eq!(te::CTOR_TRACKABLE_TRACK, hex_after(l_ttrack, "ctor "));

    let l_host = find_line(&s, "泛用事件 ctor 0x6f35edb0");
    assert_eq!(te::SITE_GHOST_SPRITE_CLICK_SLOT14, hex_after(l_host, "= "));

    // FUN_6f3655d0 严格值域 {0, 1, 2}。
    assert_eq!(
        WorldPickResult::assemble(true, true, false, false).as_u32(),
        0
    );
    assert_eq!(
        WorldPickResult::assemble(true, true, true, false).as_u32(),
        1
    );
    assert_eq!(
        WorldPickResult::assemble(true, true, true, true).as_u32(),
        2
    );
    assert!(WorldPickResult::SpriteHit.writes_cursor_entity());
    assert!(!WorldPickResult::TerrainHit.writes_cursor_entity());

    // 三路实体分流：普通实体→0x1a0066、GhostImage→0x1a0067、Trackable→0x1a006a→0x80208。
    let mut st = HoverTrackState::default();
    let trk = HoveredEntity {
        handle: 0x33,
        kind: PickEntityKind::Trackable,
    };
    let out = world_pick_hover_step(&mut st, WorldPickInput::SpriteHit(trk), true);
    assert_eq!(out.ret, 1);
    assert_eq!(out.emits.len(), 1);
    match out.emits[0] {
        HoverEmit::TrackableOnTrack {
            tag,
            entity,
            enter,
            fired,
        } => {
            assert_eq!(tag, te::TAG_TRACKABLE_TRACK);
            assert_eq!(entity, trk);
            assert!(enter);
            let f = fired.expect("subscribed 0x80208 must fire");
            assert_eq!(f.vt, te::VT_CEVENT);
            assert_eq!(f.event_id, te::EVENT_GAME_TRACKABLE_TRACK);
        }
        other => panic!("unexpected emit: {other:?}"),
    }

    // CTrackable::OnTrack 门控。
    assert!(trackable_on_track(false, true).is_none());
    assert!(trackable_on_track(true, false).is_none());

    // TerrainHit 触发离场并清空；FUN_6f36c240 清旧 hover 并发离场 0x1a0066。
    let sp = HoveredEntity {
        handle: 0x77,
        kind: PickEntityKind::Sprite,
    };
    let _ = world_pick_hover_step(&mut st, WorldPickInput::SpriteHit(sp), false);
    let cleared = world_hover_clear(&mut st).expect("clear emits 0x1a0066 leave");
    assert_eq!(
        cleared,
        HoverEmit::WorldFrameFire {
            tag: te::TAG_SPRITE_TRACK,
            entity: sp,
            enter: false,
        }
    );
    assert!(st.hovered.is_none());
}

// ─────────────────────────
// C-EV2-3：三模式注册/注销对称对＋slot3 跳表锚
// ─────────────────────────

#[test]
fn c_ev2_3_mode_hover_registrations() {
    let s = load_pinned_summary();
    let l_sel = find_line(&s, "2. CSelectMode (vt 0x6f98e0ec)");
    let l_tgt = find_line(&s, "3. CTargetMode (vt 0x6f98be80)");
    let l_bld = find_line(&s, "4. CBuildMode  (vt 0x6f99556c)");

    assert_eq!(HOVER_MODE_REGISTRATIONS[0].vt, hex_after(l_sel, "vt "));
    assert_eq!(HOVER_MODE_REGISTRATIONS[1].vt, hex_after(l_tgt, "vt "));
    assert_eq!(HOVER_MODE_REGISTRATIONS[2].vt, hex_after(l_bld, "vt "));
    assert_eq!(CBUILD_MODE_VT, 0x6f99_556c);
    assert_eq!(CGAMEUI_CTOR_INIT_HOVER_REG.0, 0x6f34_9fa0);
    assert_eq!(FN_REPICK_CACHED_CURSOR, 0x6f36_f210);

    let mut lc = HoverModeLifecycle::default();
    lc.activate(&HOVER_MODE_REGISTRATIONS[0], 0);
    assert!(lc.sprite_track_registered && lc.ghost_track_registered);
    assert!(lc.repick_requested);
    assert!(lc.cleared_hover_on_zero_f1c0);
    assert!(!lc.wf_f1c4);

    lc.deactivate(&HOVER_MODE_REGISTRATIONS[0]);
    assert!(!lc.sprite_track_registered && !lc.ghost_track_registered);

    lc.activate(&HOVER_MODE_REGISTRATIONS[1], 1);
    assert!(lc.wf_f1c4, "CTargetMode::slot9 激活兼置 [wf+0x1c4]=1");
    assert!(!lc.repick_requested);
}

// ─────────────────────────
// C-EV2-4 & C-EV2-5：CMouseEvent 0.5f / slot46+slot48 157 类 / 0x6fb66308 镜像域 / 0.8f+0.6f
// ─────────────────────────

#[test]
fn c_ev2_4_and_5_cmouseevent_mirror_and_slots() {
    let s = load_pinned_summary();
    let l_vt = find_line(&s, "vt 0x6f956574：COL=");
    assert_eq!(me::VT_CMOUSEEVENT, hex_after(l_vt, "vt "));
    assert_eq!(me::COL_CMOUSEEVENT, hex_after(l_vt, "COL="));
    assert_eq!(me::TD_CMOUSEEVENT, hex_after(l_vt, "TD="));

    // 默认值：0x3f000000 = 0.5f（勘正 R188 1.0f）。
    let ev = CMouseEvent::default();
    assert_eq!(ev.ui_x.to_bits(), me::DEFAULT_UI_COORD_BITS);
    assert_eq!(ev.ui_y.to_bits(), me::DEFAULT_UI_COORD_BITS);
    assert_eq!(ev.event_id, 0xffff_ffff);
    assert_eq!(ev.to_dwords().len(), 13);

    // FUN_6f097310 清零 12 dword。
    let mut layout_out = [0xaa55_aa55u32; 12];
    clear_layout_out(&mut layout_out);
    assert_eq!(layout_out, [0u32; 12]);

    // 0x6fb66308 仅 ca 移动臂写入，c8/c9/cb/cc/cd 零写。
    let mut mirror = MouseEventMirror::default();
    let press = CMouseEvent {
        event_id: mouse_codes::C9_PRESS,
        btn_mask: 2,
        ..CMouseEvent::default()
    };
    assert!(!mirror.apply_router_arm(mouse_codes::C9_PRESS, &press));
    assert_eq!(mirror.frame_tail_event().event_id, 0xffff_ffff);

    let mv = CMouseEvent {
        event_id: mouse_codes::CA_MOVE,
        ui_x: 0.4,
        ui_y: 0.3,
        ..CMouseEvent::default()
    };
    assert!(mirror.apply_router_arm(mouse_codes::CA_MOVE, &mv));
    assert_eq!(mirror.frame_tail_event().event_id, mouse_codes::CA_MOVE);
    assert_eq!(mirror.frame_tail_event().vtable, me::VT_CMOUSEEVENT);

    // FUN_6f78a2d0 固定乘 (0.8f, 0.6f)。
    let l_uix = find_line(&s, "+0x24 (0x6fb6632c)");
    let l_uiy = find_line(&s, "+0x28 (0x6fb66330)");
    assert_eq!(me::SCALE_X_BITS, hex_after(l_uix, "[0x6f97b49c]="));
    assert_eq!(me::SCALE_Y_BITS, hex_after(l_uiy, "[0x6f97b498]="));
    let (ux, uy) = scale_os_to_ui(1.0, 1.0);
    assert_eq!(ux.to_bits(), me::SCALE_X_BITS);
    assert_eq!(uy.to_bits(), me::SCALE_Y_BITS);

    // slot46 / slot48 157 类普查。
    assert_eq!(
        Slot46Kind::CFrameBase.census_count()
            + Slot46Kind::CLayerZero.census_count()
            + Slot46Kind::CModelCinematicThunk.census_count()
            + Slot46Kind::CPortraitButtonThunk.census_count(),
        me::CFRAME_VT_CENSUS_COUNT
    );
    assert_eq!(Slot48Kind::StubZero.query_scroll_offset(), None);
    assert_eq!(
        Slot48Kind::CScrollFrameOffset {
            off_x: 3.0,
            off_y: 4.0
        }
        .query_scroll_offset(),
        Some((3.0, 4.0))
    );
}
