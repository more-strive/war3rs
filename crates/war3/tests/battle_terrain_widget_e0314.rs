//! E-0314 地形通行与形变＋Widget 生命与坐标首批契约 T1–T5 验收套件
//! （2026-12-02 T2-W 纯消费写码窗；零 REA job、零 War3.exe 启动）。
//!
//! 对拍面：
//! 1. 四份证据文件 LF 归一化 SHA-256 与自检行（234/234、190/190）。
//! 2. **T1**：275 点×3=825 地形读逐位 SHA-256、原点左侧负 dx、M=32/M=0 钳制、
//!    4 组非精确软浮点减；20 刷涂场景全表 16×12×7 dword SHA-256、通知数、
//!    `bit0`/`bit2`/`byte+0xb`/`load_flag` 尾段、内联权重表 13 组 rand 与计数门。
//! 3. **T2**：掩码跳表 16 例、2304 次 Set＋1152 次 Is 逐位 SHA-256、极性反转 5 例、
//!    越界 `pf_blocked_d0` 与 `pf_query_flag_d4` 恢复、低 24 位对象链不阻挡、
//!    与 `motion_pathfind::Pathfinder` 共享 `PathGrid` 实时绕障联动。
//! 4. **T3**：四高度函数逐位 SHA-256、13 条并发 26 帧逐位终态与烘焙/到期时刻、
//!    Stop/StopAll/淡出途中烘焙/叠加/负时长/负间隔全链（见 `terrain_widget_e0314::q3_q4`）。
//! 5. **T4 / T5**：四类 Widget 生命读/写（含 dstr `[9,9,9,2,9]`、item `[5,5,4,1]`
//!    0.4f+0.001f 致死门边界）、180 组坐标逐位 SHA-256、16 名 native 全量接入 JASS 桥。

#![allow(dead_code)]

mod common;
mod terrain_widget_e0314;

use std::path::Path;

use war3::jass::{self, slot_kind};
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_runtime::motion_pathfind::{
    OverlayObject, Pathfinder, CELL_EMPTY_WALKABLE, CELL_TAG_OBJECT,
};
use war3::world_runtime::terrain_widget::pathing_ops::{
    is_terrain_pathable, pathing_mask, set_terrain_pathable,
};
use war3::world_runtime::terrain_widget::terrain_tile::{
    weighted_pick, CornerRecord, TerrainGrid, FN_TAIL_BBOX_NOTIFY, FN_TAIL_BLOCK_POST,
    FN_TAIL_TRANSITION_REFRESH,
};
use war3::world_runtime::terrain_widget::widget::{WidgetKind, WidgetRecord};
use war3::world_runtime::terrain_widget::TerrainWidgetState;

pub fn sha256_hex(bytes: &[u8]) -> String {
    let d = common::sha256(bytes);
    let mut s = String::with_capacity(64);
    for b in d {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

fn read_lf_sha(rel: &str) -> (String, String) {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel);
    let raw = std::fs::read(&p).unwrap_or_else(|e| panic!("read {rel}: {e}"));
    let mut lf = Vec::with_capacity(raw.len());
    for &b in &raw {
        if b != b'\r' {
            lf.push(b);
        }
    }
    let hex = sha256_hex(&lf);
    let text = String::from_utf8(lf).expect("utf-8 evidence file");
    (hex, text)
}

pub fn fourcc_jass(cc: &[u8; 4]) -> u32 {
    u32::from_be_bytes(*cc)
}

pub fn make_test_terrain(
    z9_fn: impl Fn(u32, u32) -> u16,
    flags_fn: impl Fn(u32, u32) -> u32,
) -> TerrainGrid {
    let mut g = TerrainGrid::new(15, 11, -1024.0, -768.0);
    let w = g.width();
    let h = g.height();
    let ox = g.origin_x();
    let oy = g.origin_y();
    for row in 0..=h {
        for col in 0..=w {
            let idx = g.corner_index(col, row);
            g.records_mut()[idx] = CornerRecord::pack(
                col,
                row,
                w,
                ox,
                oy,
                ((col * 3 + row) % 16) as u8,
                ((col + 7 * row) % 32) as u8,
                ((col / 2 + row) % 16) as u8,
                z9_fn(col, row),
                flags_fn(col, row),
                0,
            );
        }
    }
    g.set_var_table(
        vec![
            (0, 5),
            (1, 3),
            (2, 2),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
            (0, 0),
        ],
        8,
    );
    g
}

#[test]
fn t0_evidence_pins_and_summary_headers() {
    let (h_st, t_st) = read_lf_sha("evidence/summaries/e0314-terrain-widget-static.txt");
    assert_eq!(
        h_st,
        "567d53a4f30607e0462edb35b2309ae8672168fd9e697eb060ac955064b526c3"
    );
    assert!(t_st.contains("PASS=234/234") || t_st.contains("234/234"));

    let (h_em, t_em) = read_lf_sha("evidence/summaries/e0314-terrain-widget-emu.txt");
    assert_eq!(
        h_em,
        "68f2acc06ce01ff5c8407f1045c61d9486c58218f5e97756ba1cd0f48ce9d093"
    );
    assert!(t_em.contains("PASS=190/190 FAIL=0"));
    assert!(t_em.contains(
        "probe_output_sha256=e9bc85ce81705cd2600b858c4d687bb21b78dfbab9c4a14277e9c07338eac9fd"
    ));

    let (h_mod, _) = read_lf_sha("evidence/parsers/e0314_models.py");
    assert_eq!(
        h_mod,
        "044af521bdc17db9aba84055e686165c6a166981651bcc58b4815662bdb2a14d"
    );
    let (h_pr, _) = read_lf_sha("evidence/parsers/probe_e0314_terrain_widget_emu.py");
    assert_eq!(
        h_pr,
        "92f5bace9fdc4935a1eaf23a7fba8ffbef712ee109bb30c0583837d46ef69a2d"
    );
}

#[test]
fn t1_terrain_reads_825_and_clamp_boundaries() {
    let mut g = make_test_terrain(|_, _| 128, |_, _| 0);
    const READ_DX: [f32; 25] = [
        -900.0, -129.0, -128.0, -64.0, -1.0, -0.5, 0.0, 0.5, 31.9, 32.0, 63.9, 64.0, 64.1, 127.9,
        128.0, 256.0, 512.0, 960.0, 1536.0, 1856.0, 1919.0, 1920.0, 1921.0, 2000.0, 3000.0,
    ];
    const READ_DY: [f32; 11] = [
        -2000.0, -128.0, -1.0, 0.0, 63.5, 63.9, 64.0, 300.25, 767.0, 768.0, 900.0,
    ];
    let mut buf = Vec::with_capacity(275 * 12);
    for &dx in &READ_DX {
        for &dy in &READ_DY {
            let x = g.origin_x() + dx;
            let y = g.origin_y() + dy;
            let gt = g.get_terrain_type(x, y);
            let gv = g.get_terrain_variance(x, y) as u32;
            let gc = g.get_terrain_cliff_level(x, y) as u32;
            buf.extend_from_slice(&gt.to_le_bytes());
            buf.extend_from_slice(&gv.to_le_bytes());
            buf.extend_from_slice(&gc.to_le_bytes());
        }
    }
    assert_eq!(
        sha256_hex(&buf),
        "5b05a03171d1a382f0541acb49d9b9bbdde3ab0221045e6d6f4250e38c497471"
    );
    // 原点左侧负 dx 查询不越界（摘要行 221 钉值）
    assert_eq!(
        g.get_terrain_type(g.origin_x() - 900.0, g.origin_y()),
        0x5647_7270
    );
    assert_eq!(
        g.get_terrain_type(g.origin_x() - 129.0, g.origin_y()),
        0x4C64_7274
    );
    assert_eq!(
        g.get_terrain_type(g.origin_x() - 0.5, g.origin_y()),
        0x4C64_7274
    );

    // 4 组非精确 softsub
    let inexact = [
        (
            g.origin_x() + 0.1f32,
            g.origin_y() + 0.7f32,
            0u32,
            0x4C64_7274u32,
        ),
        (g.origin_x() + 1e-4f32, g.origin_y() + 12345.678f32, 11, 0),
        (g.origin_x() + 0.3f32, g.origin_y() + 3.3f32, 0, 0x4C64_7274),
        (g.origin_x() + 16_777_217.0f32, g.origin_y(), 7, 0x4C64_7274),
    ];
    for (x, y, exp_c, exp_t) in inexact {
        assert_eq!(g.get_terrain_cliff_level(x, y) as u32, exp_c);
        assert_eq!(g.get_terrain_type(x, y), exp_t);
    }

    // M=32 vs M=0 上界钳制与低界钳制（摘要行 31–34）
    let x_hi = g.origin_x() + 128.0 * (g.width() as f32);
    assert_eq!(
        g.get_terrain_cliff_level(x_hi + 100.0, g.origin_y() + 100.0),
        8
    );
    assert_eq!(
        g.get_terrain_cliff_level(x_hi + 500.0, g.origin_y() + 100.0),
        8
    );
    g.domain_mut().margin = 0.0;
    assert_eq!(
        g.get_terrain_cliff_level(x_hi + 100.0, g.origin_y() + 100.0),
        8
    );
    assert_eq!(
        g.get_terrain_cliff_level(g.origin_x() - 500.0, g.origin_y() + 100.0),
        1
    );
    assert_eq!(
        g.get_terrain_cliff_level(g.origin_x() + 100.0, g.origin_y() - 500.0),
        0
    );
}

#[test]
fn t1_terrain_brush_20_scenarios_and_weighted_pick() {
    let cx = -1024.0f32 + 500.0;
    let cy = -768.0f32 + 300.0;
    let cases: &[(f32, f32, u32, i32, i32, i32, u32, bool, usize, Option<i32>)] = &[
        (cx, cy, fourcc_jass(b"Ldro"), 5, 2, 0, 0, false, 5, Some(1)),
        (
            cx,
            cy,
            fourcc_jass(b"VGrp"),
            -1,
            3,
            1,
            6,
            false,
            25,
            Some(2),
        ),
        (cx, cy, fourcc_jass(b"Zzzz"), 2, 1, 0, 0, false, 1, Some(-1)),
        (cx, cy, fourcc_jass(b"NOTH"), 0, 2, 0, 0, false, 5, Some(-1)),
        (cx, cy, fourcc_jass(b"NOTH"), 0, 2, 0, 0, true, 0, Some(-1)),
        (
            cx + 5000.0,
            cy,
            fourcc_jass(b"Ldro"),
            1,
            2,
            0,
            0,
            false,
            0,
            Some(1),
        ),
        (cx, cy, fourcc_jass(b"Ldro"), 1, 0, 0, 0, false, 0, Some(1)),
        (cx, cy, fourcc_jass(b"Ldro"), 1, -2, 0, 0, false, 0, Some(1)),
        (cx, cy, fourcc_jass(b"Ldro"), 1, 1, 0, 0, false, 1, Some(1)),
        (cx, cy, fourcc_jass(b"Ldro"), 1, 2, 0, 0, false, 5, Some(1)),
        (cx, cy, fourcc_jass(b"Ldro"), 1, 4, 0, 0, false, 28, Some(1)),
        (cx, cy, fourcc_jass(b"Ldro"), 1, 2, 7, 0, false, 9, Some(1)),
        (
            -1024.0,
            -768.0,
            fourcc_jass(b"VGrp"),
            3,
            2,
            1,
            0,
            false,
            4,
            Some(2),
        ),
        (
            -1024.0 + 128.0 * 15.0,
            -768.0 + 128.0 * 11.0,
            fourcc_jass(b"VGrp"),
            4,
            3,
            1,
            0,
            false,
            9,
            Some(2),
        ),
        (
            cx + 64.0,
            cy + 64.0,
            fourcc_jass(b"NotH"),
            -1,
            5,
            0,
            9,
            false,
            48,
            Some(3),
        ),
        (cx, cy, 0, 1, 2, 0, 0, false, 0, None),
    ];
    let mut buf = Vec::new();
    for &(x, y, tt, var, area, shape, rv, ctrl, exp_n, exp_tidx) in cases {
        let mut g = make_test_terrain(|_, _| 128, |_, _| 0);
        let res = g.set_terrain_type(x, y, tt, var, area, shape, rv, ctrl);
        assert_eq!(res.changed.len(), exp_n);
        assert_eq!(res.tile_index, exp_tidx);
        assert_eq!(g.dirty_log.corner_notifies.len(), exp_n);
        assert!(g.dirty_log.corner_notifies.iter().all(|&(_, f)| f == 4));
        assert_eq!(g.flag_938, u32::from(exp_n > 0));
        for rec in g.records() {
            for w in rec.as_dwords() {
                buf.extend_from_slice(&w.to_le_bytes());
            }
        }
    }
    assert_eq!(
        sha256_hex(&buf),
        "20eaea9f4ae2ce6c6248ce9054d5b5008124db18cdbbc958f10379bdeb3e4270"
    );

    // 场景 17: boundary bit0=1 锁定角点不动
    let mut g = make_test_terrain(|_, _| 128, |c, r| u32::from((c + r) % 3 == 0));
    let res = g.set_terrain_type(cx, cy, fourcc_jass(b"Ldro"), 6, 2, 0, 0, false);
    assert_eq!(res.changed.len(), 4);

    // 场景 18/19: 等价跳写 vs bit2 清位
    let mut g = make_test_terrain(|_, _| 128, |_, _| 0);
    let ci = g.corner_index(4, 2);
    g.records_mut()[ci].tile_word = (g.records()[ci].tile_word & 0xFFFF_E0F0) | 1 | (9 << 8);
    let r_eq = g.set_terrain_type(cx, cy, fourcc_jass(b"Ldro"), 9, 1, 0, 0, false);
    assert_eq!(r_eq.changed.len(), 0);
    assert_eq!(g.dirty_log.corner_notifies.len(), 0);
    assert_eq!(g.flag_938, 0);
    g.records_mut()[ci].flags |= 0x04;
    let r_b2 = g.set_terrain_type(cx, cy, fourcc_jass(b"Ldro"), 9, 1, 0, 0, false);
    assert_eq!(r_b2.changed.len(), 1);
    assert_eq!(g.records()[ci].flags & 0x04, 0);

    // 场景 20: byte+0xb 写回保留 + load_flag 尾段
    let mut g = make_test_terrain(|_, _| 128, |_, _| 0);
    g.records_mut()[ci].tile_word = (g.records()[ci].tile_word & 0x00FF_FFFF) | (0xA7 << 24);
    let _ = g.set_terrain_type(cx, cy, fourcc_jass(b"VGrp"), 2, 1, 0, 0, false);
    assert_eq!(g.records()[ci].tile_word >> 24, 0xA7);

    let mut g = make_test_terrain(|_, _| 128, |_, _| 0);
    g.load_flag = 1;
    let _ = g.set_terrain_type(cx, cy, fourcc_jass(b"Ldro"), 5, 2, 0, 0, false);
    assert_eq!(
        g.dirty_log.tail_calls,
        vec![FN_TAIL_TRANSITION_REFRESH, FN_TAIL_BBOX_NOTIFY]
    );
    assert_eq!(g.dirty_log.block_dirty_4c, 0);

    let mut g = make_test_terrain(|_, _| 128, |_, _| 0);
    g.load_flag = 1;
    let _ = g.set_terrain_type(cx, cy, fourcc_jass(b"NOTH"), 0, 2, 0, 0, false);
    assert_eq!(
        g.dirty_log.tail_calls,
        vec![
            FN_TAIL_BLOCK_POST,
            FN_TAIL_TRANSITION_REFRESH,
            FN_TAIL_BBOX_NOTIFY
        ]
    );
    assert_eq!(g.dirty_log.block_dirty_4c, 8);

    // 权重表 13 组 rand + 计数门（摘要行 81/94）
    let tbl = [
        (0u32, 5i32),
        (1, 3),
        (2, 2),
        (0, 0),
        (0, 0),
        (0, 0),
        (0, 0),
        (0, 0),
    ];
    let expected = [
        (0u32, 0u32),
        (1, 0),
        (2, 0),
        (3, 0),
        (4, 0),
        (5, 1),
        (6, 1),
        (7, 1),
        (8, 2),
        (9, 0),
        (17, 2),
        (26, 2),
        (44, 2),
    ];
    for &(rv, want) in &expected {
        assert_eq!(weighted_pick(&tbl, 8, rv), want);
    }
    assert_eq!([0, 5, 8].map(|rv| weighted_pick(&tbl, 7, rv)), [0, 1, 2]);
    assert_eq!([0, 5, 8].map(|rv| weighted_pick(&tbl, 3, rv)), [0, 1, 2]);
    assert_eq!([0, 5, 8].map(|rv| weighted_pick(&tbl, 0, rv)), [0, 0, 0]);
    assert_eq!([0, 5, 8].map(|rv| weighted_pick(&tbl, -1, rv)), [0, 0, 0]);
}

#[test]
fn t2_pathing_grid_2304_set_1152_is_and_astar_linkage() {
    // 掩码跳表 16 组
    let mask_cases: &[(i32, u8)] = &[
        (0, 0xFF),
        (1, 0x02),
        (2, 0x04),
        (3, 0x08),
        (4, 0x10),
        (5, 0x20),
        (6, 0x40),
        (7, 0x80),
        (8, 0),
        (9, 0),
        (10, 0),
        (11, 0),
        (255, 0),
        (i32::MAX, 0),
        (i32::MIN, 0),
        (-1, 0),
    ];
    for &(t, want) in mask_cases {
        assert_eq!(pathing_mask(t), want);
    }

    // 2304 Set + 1152 Is 逐位对拍
    let mut state = TerrainWidgetState::default();
    let dom = state.terrain.domain();
    let xs: [f32; 12] = [
        dom.min_x - 100.0,
        dom.min_x - 0.5,
        dom.min_x,
        dom.min_x + 0.5,
        dom.min_x + 31.9,
        dom.min_x + 32.0,
        dom.min_x + 100.0,
        dom.min_x + 300.25,
        dom.max_x - 1.0,
        dom.max_x,
        dom.max_x + 0.5,
        dom.min_x + 5000.0,
    ];
    let ys: [f32; 8] = [
        dom.min_y - 100.0,
        dom.min_y,
        dom.min_y + 31.9,
        dom.min_y + 32.0,
        dom.min_y + 77.7,
        dom.max_y - 1.0,
        dom.max_y,
        dom.min_y + 3000.0,
    ];
    let ts: [i32; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 100, -1];
    let mut set_buf = Vec::new();
    let mut is_buf = Vec::new();
    for flag in [false, true] {
        for &x in &xs {
            for &y in &ys {
                for &t in &ts {
                    let _ = set_terrain_pathable(
                        &mut state.pathing,
                        dom.min_x,
                        dom.min_y,
                        x,
                        y,
                        t,
                        flag,
                    );
                }
            }
        }
        for row in 0..state.pathing.height() {
            for col in 0..state.pathing.width() {
                set_buf.extend_from_slice(&state.pathing.get_cell(col, row).unwrap().to_le_bytes());
            }
        }
        if !flag {
            for &x in &xs {
                for &y in &ys {
                    for &t in &ts {
                        let (b, oob) = is_terrain_pathable(
                            &state.pathing,
                            dom.min_x,
                            dom.min_y,
                            x,
                            y,
                            t,
                            &mut state.pf_blocked_d0,
                            &mut state.pf_query_flag_d4,
                        );
                        is_buf.push(u8::from(b));
                        is_buf.push(u8::from(oob));
                    }
                }
            }
        }
    }
    assert_eq!(
        sha256_hex(&set_buf),
        "08145a6862757c583184b4bd4ef52bf1dac21cb2d30f2daf7350475aa8c2ce4b"
    );
    assert_eq!(
        sha256_hex(&is_buf),
        "476d415b66631d65b57c9953071b25a80480a54d8ecd1925ac38cbe101c4bea9"
    );

    // 极性 5 项 + 越界 + 对象链不阻挡
    let mut state = TerrainWidgetState::default();
    let dom = state.terrain.domain();
    set_terrain_pathable(
        &mut state.pathing,
        dom.min_x,
        dom.min_y,
        dom.min_x,
        dom.min_y,
        1,
        false,
    );
    assert_eq!(state.pathing.get_cell(0, 0), Some(0x02FF_FFFF));
    assert_eq!(
        is_terrain_pathable(
            &state.pathing,
            dom.min_x,
            dom.min_y,
            dom.min_x,
            dom.min_y,
            1,
            &mut state.pf_blocked_d0,
            &mut state.pf_query_flag_d4
        ),
        (true, false)
    );
    set_terrain_pathable(
        &mut state.pathing,
        dom.min_x,
        dom.min_y,
        dom.min_x,
        dom.min_y,
        1,
        true,
    );
    assert_eq!(state.pathing.get_cell(0, 0), Some(CELL_EMPTY_WALKABLE));
    assert_eq!(
        is_terrain_pathable(
            &state.pathing,
            dom.min_x,
            dom.min_y,
            dom.min_x,
            dom.min_y,
            1,
            &mut state.pf_blocked_d0,
            &mut state.pf_query_flag_d4
        ),
        (false, false)
    );
    let (oob_res, oob_flag) = is_terrain_pathable(
        &state.pathing,
        dom.min_x,
        dom.min_y,
        dom.min_x - 500.0,
        dom.min_y,
        1,
        &mut state.pf_blocked_d0,
        &mut state.pf_query_flag_d4,
    );
    assert!(oob_res && oob_flag && state.pf_blocked_d0);
    assert_eq!(state.pf_query_flag_d4, 0);

    // 低 24 位对象链在 IsTerrainPathable 通道永不阻挡
    let obj_idx = state.pathing.register_overlay_object(OverlayObject {
        mask_34: 0xFFFF_FFFF,
        byte_37: 1,
        stamp_38: 0,
        flags_40: 0,
    });
    state
        .pathing
        .push_overlay_entry(2, 2, CELL_TAG_OBJECT, obj_idx as u32);
    let (chain_blocked, _) = is_terrain_pathable(
        &state.pathing,
        dom.min_x,
        dom.min_y,
        dom.min_x + 64.0,
        dom.min_y + 64.0,
        1,
        &mut state.pf_blocked_d0,
        &mut state.pf_query_flag_d4,
    );
    assert!(!chain_blocked);

    // 与 A* 共享 PathGrid 实时联动：SetTerrainPathable(false) 建墙后 A* 即时绕障
    let mut state = TerrainWidgetState::default();
    let dom = state.terrain.domain();
    let mut pf = Pathfinder::new();
    let walk_mask = 0x0200_0000u32; // WALKABILITY (t=1 -> 0x02<<24)
    let straight = pf.search_cells(&mut state.pathing, (2, 10), (8, 10), walk_mask, 1024);
    assert!(straight.reached_goal, "建墙前 A* 必直达终点");
    assert!(straight
        .chain_cells()
        .iter()
        .any(|&(c, r)| c == 5 && r == 10));

    for row in 7..=13 {
        let wx = dom.min_x + 5.0 * 32.0 + 1.0;
        let wy = dom.min_y + (row as f32) * 32.0 + 1.0;
        set_terrain_pathable(&mut state.pathing, dom.min_x, dom.min_y, wx, wy, 1, false);
    }
    let detour = pf.search_cells(&mut state.pathing, (2, 10), (8, 10), walk_mask, 1024);
    assert!(detour.reached_goal, "建墙后 A* 必能绕过阻挡墙抵达终点");
    assert!(
        detour
            .chain_cells()
            .iter()
            .all(|&(c, r)| !(c == 5 && (7..=13).contains(&r))),
        "A* 必须实时绕过 SetTerrainPathable 写下的阻挡墙"
    );
}

#[test]
fn t3_deform_evaluators_26frames_and_stop_flows() {
    terrain_widget_e0314::run_q3_checks();
}

#[test]
fn t4_t5_widget_life_death_gate_and_pos_180() {
    terrain_widget_e0314::run_q4_checks();
}

#[test]
fn t6_jass_bridge_16_natives_all_armed() {
    const E0314_NATIVES: [&str; 16] = [
        "GetTerrainType",
        "GetTerrainVariance",
        "GetTerrainCliffLevel",
        "SetTerrainType",
        "IsTerrainPathable",
        "SetTerrainPathable",
        "TerrainDeformCrater",
        "TerrainDeformRandom",
        "TerrainDeformRipple",
        "TerrainDeformWave",
        "TerrainDeformStop",
        "TerrainDeformStopAll",
        "GetWidgetLife",
        "SetWidgetLife",
        "GetWidgetX",
        "GetWidgetY",
    ];
    let mut core = TickExecCore::new();
    for &name in &E0314_NATIVES {
        assert!(jass::native(name).is_some(), "{name} 必须在 NATIVE_TABLE");
        // 空参探针零 panic、返回 Ok
        assert!(
            core.try_call(name, &[]).is_ok(),
            "{name} 空参桥调用不得退回 Unsupported"
        );
    }

    // 真实桥交互：地形刷涂 + 通行极性 + 形变句柄从 0 递增 + Widget 生命与坐标
    let mut core = TickExecCore::new();
    let ox = core.terrain_widget().terrain.origin_x();
    let oy = core.terrain_widget().terrain.origin_y();
    let r = |v: f32| Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    };
    let i = |v: i32| Slot {
        kind: slot_kind::INTEGER,
        value: v,
    };
    let b = |v: bool| Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    };
    let h = |v: i32| Slot {
        kind: slot_kind::HANDLE,
        value: v,
    };

    core.try_call(
        "SetTerrainType",
        &[
            r(ox + 128.0),
            r(oy + 128.0),
            i(fourcc_jass(b"VGrp") as i32),
            i(7),
            i(1),
            i(0),
        ],
    )
    .unwrap();
    let got_t = core
        .try_call("GetTerrainType", &[r(ox + 128.0), r(oy + 128.0)])
        .unwrap();
    assert_eq!(got_t.value as u32, fourcc_jass(b"VGrp"));
    let got_v = core
        .try_call("GetTerrainVariance", &[r(ox + 128.0), r(oy + 128.0)])
        .unwrap();
    assert_eq!(got_v.value, 7);

    core.try_call("SetTerrainPathable", &[r(ox), r(oy), h(1), b(false)])
        .unwrap();
    let is_blk = core
        .try_call("IsTerrainPathable", &[r(ox), r(oy), h(1)])
        .unwrap();
    assert_eq!(is_blk.value, 1, "阻挡时 IsTerrainPathable 必返 true");

    let dh0 = core
        .try_call(
            "TerrainDeformCrater",
            &[r(ox), r(oy), r(128.0), r(32.0), i(500), b(false)],
        )
        .unwrap();
    let dh1 = core
        .try_call(
            "TerrainDeformRandom",
            &[r(ox), r(oy), r(128.0), r(-5.0), r(5.0), i(500), i(100)],
        )
        .unwrap();
    assert_eq!(dh0.value, 0);
    assert_eq!(dh1.value, 1);
    core.try_call("TerrainDeformStop", &[dh0, i(200)]).unwrap();
    core.try_call("TerrainDeformStopAll", &[]).unwrap();
    assert_eq!(core.terrain_widget().deform.active_count(), 0);

    // Widget null 门 + 真实登记 Widget
    assert_eq!(core.try_call("GetWidgetLife", &[h(0)]).unwrap().value, 0);
    assert_eq!(core.try_call("GetWidgetX", &[h(0x9999)]).unwrap().value, 0);
    core.terrain_widget_mut().register_widget(
        0x10_0001,
        WidgetRecord::new(
            WidgetKind::Destructable,
            100.0,
            0.0,
            1000.0,
            0.0,
            (10.0, 20.0),
            (0.0, 0.0),
        ),
    );
    let wx = f32::from_bits(core.try_call("GetWidgetX", &[h(0x10_0001)]).unwrap().value as u32);
    let wy = f32::from_bits(core.try_call("GetWidgetY", &[h(0x10_0001)]).unwrap().value as u32);
    assert_eq!(wx, ox + 320.0);
    assert_eq!(wy, oy + 640.0);
    core.try_call("SetWidgetLife", &[h(0x10_0001), r(0.4009)])
        .unwrap();
    assert_eq!(
        core.terrain_widget().widgets[&0x10_0001].last_events,
        vec![
            war3::world_runtime::terrain_widget::WidgetEvent::Death,
            war3::world_runtime::terrain_widget::WidgetEvent::Event
        ]
    );
}

#[test]
fn cunit_widget_and_unit_state_share_current_life() {
    let mut core = TickExecCore::new();
    let h = |value| Slot { kind: slot_kind::HANDLE, value };
    let i = |value| Slot { kind: slot_kind::INTEGER, value };
    let r = |value: f32| Slot { kind: slot_kind::REAL, value: value.to_bits() as i32 };
    let player = core.try_call("Player", &[i(0)]).unwrap();
    let unit = core.try_call(
        "CreateUnit", &[player, i(fourcc_jass(b"hfoo") as i32), r(0.0), r(0.0), r(0.0)],
    ).unwrap();
    assert_ne!(unit.value, 0);
    core.try_call("SetUnitState", &[unit, h(1), r(100.0)]).unwrap();
    core.try_call("SetUnitState", &[unit, h(0), r(55.0)]).unwrap();
    assert_eq!(core.try_call("GetWidgetLife", &[unit]).unwrap().value, r(55.0).value);

    for (requested, expected) in [(125.0, 100.0), (-4.0, 0.0), (32.0, 32.0), (f32::NAN, 0.0)] {
        core.try_call("SetWidgetLife", &[unit, r(requested)]).unwrap();
        assert_eq!(core.try_call("GetUnitState", &[unit, h(0)]).unwrap().value, r(expected).value);
        assert_eq!(core.try_call("GetWidgetLife", &[unit]).unwrap().value, r(expected).value);
    }
    core.try_call("SetUnitState", &[unit, h(0), r(25.0)]).unwrap();
    core.try_call("RemoveUnit", &[unit]).unwrap();
    assert_eq!(core.try_call("GetWidgetLife", &[unit]).unwrap().value, 0);
}

// ===== T6 水面两名（E-0314 增补一；2026-12-04 REMAIN7-W 消费窗） =====

/// T6 水面状态与形变门（E-0314 增补一契约，真字节 `Q3-COL/DEF/GATE` 逐项）：
///
/// 1. **默认值**：新建地形 `water_base_color == 0xFFFF_FFFF`（`[0x6fb6a508]`
///    静态只读全局复制）、`water_deforms == 0`（ctor `0x6f70c61a`）。
/// 2. **打包式**（`SetWaterBaseColor@0x6f1f7d60`）：逐参取低 8 位 `AARRGGBB`，
///    **无钳位**——`Q3-COL` 六组向量（含 `(256,512,768,1024)→0x00000000` 与
///    `(287454020,-128,300,2147483819)→0xab44802c`）。
/// 3. **原样 u32**（`SetWaterDeforms@0x6f1f7da0`）：`0/1/42/-1/0x100` 逐位落槽，
///    门判式按 `!= 0`（真字节 `Q3-DEF`／`Q3-GATE`）。
/// 4. **下游读点**（`FUN_6f72f790@0x6f72f7cb` 门）：`flag == 0` 零采样、Z 不变；
///    `flag != 0` 且活形变存在 → 逐顶点采样并 `fadd` 到 Z（采样数＝顶点数）；
///    `flag != 0` 但活形变数 `0` → 零采样、Z 不变。
#[test]
fn t6_water_base_color_and_deforms_gate() {
    use war3::render::terrain_water_geom::{
        update_water_frame, update_water_frame_gated, WaterBlockSlot, WaterDeformGate,
    };
    use war3::world_runtime::terrain_widget::terrain_tile::{
        pack_water_base_color, WATER_BASE_COLOR_DEFAULT, WATER_DEFORMS_DEFAULT,
    };

    let i = |v: i32| Slot {
        kind: slot_kind::INTEGER,
        value: v,
    };
    let real = |v: f32| Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    };
    let mut core = TickExecCore::new();

    // 1) 默认值（构造器两写站）。
    assert_eq!(WATER_BASE_COLOR_DEFAULT, 0xFFFF_FFFF);
    assert_eq!(WATER_DEFORMS_DEFAULT, 0);
    assert_eq!(core.terrain_widget().terrain.water_base_color, 0xFFFF_FFFF);
    assert_eq!(core.terrain_widget().terrain.water_deforms, 0);
    assert!(!core.terrain_widget().terrain.water_deforms_enabled());

    // 2) 打包向量（真字节 Q3-COL-*；桥 ↔ 纯函数 ↔ 期望值三方对齐）。
    let col_vectors: [([i32; 4], u32); 6] = [
        ([255, 255, 255, 255], 0xFFFF_FFFF),
        ([18, 52, 86, 120], 0x7812_3456),
        // 通道截断（低 8 位）：256→0, 257→1, 513→1, 258→2。
        ([256, 257, 513, 258], 0x0200_0101),
        // 负数取低 8 位：-1→0xFF, -2→0xFE, -3→0xFD, -4→0xFC。
        ([-1, -2, -3, -4], 0xFCFF_FEFD),
        // 256 的整数倍全截为零——**证明非 [0,255] 饱和钳位**。
        ([256, 512, 768, 1024], 0x0000_0000),
        // 0x11223344 取低字节 0x44；alpha 0x800000AB 取 0xAB。
        (
            [287_454_020, -128, 300, 2_147_483_819u32 as i32],
            0xAB44_802C,
        ),
    ];
    for (args, want) in col_vectors {
        assert_eq!(
            pack_water_base_color(args[0], args[1], args[2], args[3]),
            want,
            "纯函数打包 {args:?}"
        );
        core.try_call(
            "SetWaterBaseColor",
            &[i(args[0]), i(args[1]), i(args[2]), i(args[3])],
        )
        .unwrap();
        assert_eq!(
            core.terrain_widget().terrain.water_base_color,
            want,
            "桥写 +0x324 {args:?}"
        );
    }

    // 3) 形变旗标原样 u32（不归一化）。
    for v in [0i32, 1, 42, -1, 0x100] {
        core.try_call("SetWaterDeforms", &[i(v)]).unwrap();
        assert_eq!(
            core.terrain_widget().terrain.water_deforms,
            v as u32,
            "SetWaterDeforms({v}) 原样落槽"
        );
        assert_eq!(
            core.terrain_widget().terrain.water_deforms_enabled(),
            v != 0,
            "门判式按 != 0（{v}）"
        );
    }

    // 4) 下游读点：`FUN_6f72f790@0x6f72f7cb`。
    let slot = WaterBlockSlot {
        layer_idx: 0,
        positions: vec![[0.0, 0.0, 10.0], [128.0, 0.0, 10.0], [0.0, 128.0, 10.0]],
        uvs: vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
        colors: vec![0xFFFF_FFFF; 3],
        indices: vec![0, 1, 2],
    };
    let sample = |_p: [f32; 3]| 7.5f32;

    // 无门（不传 gate）与 flag=0：零采样、Z 只叠 z_off。
    let plain = update_water_frame(&slot, 0.0, 0.0, 2.5, &[0xAA], 0);
    assert_eq!(plain.deform_samples, 0);
    assert_eq!(plain.positions[0][2], 12.5);

    let closed = WaterDeformGate {
        water_deforms: 0,
        active_deforms: 1,
        sample: &sample,
    };
    assert!(!closed.open(), "flag=0 门关（cmp [edi+0x73c],0; je skip）");
    let f0 = update_water_frame_gated(&slot, 0.0, 0.0, 2.5, &[0xAA], 0, Some(&closed));
    assert_eq!(f0.deform_samples, 0, "flag=0 采样次数必 0");
    assert_eq!(f0.positions[0][2], 12.5, "flag=0 Z 不叠形变");

    // flag≠0 但活形变数 0：门仍关（`[deform+0x1c] != 0`）。
    let no_live = WaterDeformGate {
        water_deforms: 1,
        active_deforms: 0,
        sample: &sample,
    };
    assert!(!no_live.open());
    let f1 = update_water_frame_gated(&slot, 0.0, 0.0, 2.5, &[0xAA], 0, Some(&no_live));
    assert_eq!(f1.deform_samples, 0);
    assert_eq!(f1.positions[0][2], 12.5);

    // flag≠0（真值 1 与 42）且活形变存在：逐顶点叠加（真字节 12.5+7.5=20.0）。
    for flag in [1u32, 42] {
        let open = WaterDeformGate {
            water_deforms: flag,
            active_deforms: 1,
            sample: &sample,
        };
        assert!(open.open());
        let f = update_water_frame_gated(&slot, 0.0, 0.0, 2.5, &[0xAA], 0, Some(&open));
        assert_eq!(
            f.deform_samples,
            slot.positions.len(),
            "flag={flag} 逐顶点采样"
        );
        for p in &f.positions {
            assert_eq!(p[2], 20.0, "flag={flag} water_z=10.0+2.5+7.5");
        }
    }

    // 5) 真实形变管理器经由 `FUN_6f727660` 采样面：corner_height/height_at 自洽，
    //    且门开的 Z 叠加取自活跃条目格网。
    let mut core = TickExecCore::new();
    let ox = core.terrain_widget().terrain.origin_x();
    let oy = core.terrain_widget().terrain.origin_y();
    let dh = core
        .try_call(
            "TerrainDeformCrater",
            &[
                real(ox + 128.0),
                real(oy + 128.0),
                real(128.0),
                real(32.0),
                i(500),
                Slot {
                    kind: slot_kind::BOOLEAN,
                    value: 0,
                },
            ],
        )
        .unwrap();
    assert_eq!(dh.value, 0);
    // 单步求值把高度写进条目格网（`eval_entry`），其后 `corner_height` 可读。
    let widget = core.terrain_widget_mut();
    let mut raws = std::iter::repeat(0u32);
    let events = widget.deform.step(&mut widget.terrain, 0.016, &mut raws);
    assert!(!events.is_empty());
    assert_eq!(widget.deform.active_count(), 1, "单条 crater 活跃");
    let (col, row) = widget
        .terrain
        .corner_cell(ox + 128.0, oy + 128.0)
        .expect("域内角点");
    let h = widget.deform.corner_height(col, row);
    assert!(h != 0.0, "圆心角点形变高度非零（实得 {h}）");
    assert_eq!(
        widget
            .deform
            .height_at(&widget.terrain, ox + 128.0, oy + 128.0),
        h,
        "取点式与角点式同源"
    );

    // 门开的采样取自真实管理器（顶点位在圆心 → 高度非零）。
    let live_slot = WaterBlockSlot {
        layer_idx: 0,
        positions: vec![[ox + 128.0, oy + 128.0, 10.0]],
        uvs: vec![[0.0, 0.0]],
        colors: vec![0xFFFF_FFFF],
        indices: vec![0],
    };
    {
        let deform = &widget.deform;
        let terrain = &widget.terrain;
        let real_sample = |p: [f32; 3]| deform.height_at(terrain, p[0], p[1]);
        let gate = WaterDeformGate {
            water_deforms: widget.terrain.water_deforms,
            active_deforms: deform.active_count(),
            sample: &real_sample,
        };
        assert!(!gate.open(), "默认 flag=0 门关（ctor 默认）");
        let g0 = update_water_frame_gated(&live_slot, 0.0, 0.0, 2.5, &[0xAA], 0, Some(&gate));
        assert_eq!(g0.positions[0][2], 12.5);
    }
    widget.terrain.set_water_deforms(1);
    {
        let deform = &widget.deform;
        let terrain = &widget.terrain;
        let real_sample = |p: [f32; 3]| deform.height_at(terrain, p[0], p[1]);
        let gate = WaterDeformGate {
            water_deforms: widget.terrain.water_deforms,
            active_deforms: deform.active_count(),
            sample: &real_sample,
        };
        assert!(gate.open());
        let g1 = update_water_frame_gated(&live_slot, 0.0, 0.0, 2.5, &[0xAA], 0, Some(&gate));
        assert_eq!(g1.deform_samples, 1);
        assert_eq!(g1.positions[0][2], 12.5 + h, "Z 叠加实际形变高度");
    }
}
