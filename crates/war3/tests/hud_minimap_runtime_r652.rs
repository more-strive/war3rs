//! 小地图左键交互运行态套件（MINIMAP-RUNTIME-W R652；E-0333 §Q2② 按下/
//! 拖拽/释放体与 minimap-emu §4 相机移动体消费；2026-12-21；零 REA job）。
//!
//! 权威面＝`base_matrix::RebuildSlots::update_layout` 的宽/竖/方图缩放居中
//! 写站、`normbox_supply` 的 NormBox＋单位域矩阵真供给、`dispatch::norm_u/
//! norm_v`＋`click_route::click_world` 的 M(+0x72c) 直算式。局部域矩阵在
//! 本套件中为**显式输入夹具**（实时重建矩阵受 `FUN_6f1a8330` 等取证缺口
//! 阻塞，不猜矩阵）；期望世界坐标由显式仿射矩阵与布局偏移独立代数直算。
//! 真链相机面＝DotA v6.83d 两个本地槽（近卫/天灾槽位）空脚本车道的
//! `WorldEntryChain::camera_pan_to` 目标写入与选择模型不变。

use war3::fdf::layout::UiScale;
use war3::game_hud::minimap::base_matrix::RebuildSlots;
use war3::game_hud::minimap::dispatch::NormBox;
use war3::game_hud::minimap::interaction::{
    MinimapDrag, MinimapInputState, MinimapPanTarget, MinimapPress, MinimapScreenRect, BUTTON_LEFT,
};
use war3::game_hud::minimap::normbox_supply::{norm_box_from_scale, rect_size};
use war3::game_hud::minimap::Mat3;

fn close(a: f32, b: f32, eps: f32) -> bool {
    (a - b).abs() <= eps
}

fn assert_world(got: [f32; 2], want: [f32; 2], tag: &str) {
    assert!(
        close(got[0], want[0], 5e-3) && close(got[1], want[1], 5e-3),
        "{tag}: got=({}, {}) want=({}, {})",
        got[0],
        got[1],
        want[0],
        want[1]
    );
}

/// 框内底向上局部像素 `(lx, ly)` → ctx 像素点（y 向下）。
fn ctx_point(box_: &NormBox, host_h: f32, lx: f32, ly: f32) -> [f32; 2] {
    let bottom_ctx = host_h - box_.y0;
    [box_.x0 + lx, bottom_ctx - ly]
}

/// 显式仿射矩阵局部像素→世界：`wx=m0·lx+m3·ly+m6`、`wy=m1·lx+m4·ly+m7`。
fn expect_affine(m: &Mat3, lx: f32, ly: f32) -> [f32; 2] {
    [m[0] * lx + m[3] * ly + m[6], m[1] * lx + m[4] * ly + m[7]]
}

fn captured_target(press: MinimapPress, tag: &str) -> MinimapPanTarget {
    match press {
        MinimapPress::Captured { target } => target,
        MinimapPress::NotHit => panic!("{tag}: 框内按下不应 NotHit"),
    }
}

fn drag_target(drag: MinimapDrag, tag: &str) -> MinimapPanTarget {
    match drag {
        MinimapDrag::Move { target } => target,
        MinimapDrag::Idle => panic!("{tag}: 捕获中拖拽不应 Idle"),
    }
}

fn world_of(target: MinimapPanTarget, tag: &str) -> [f32; 2] {
    match target {
        MinimapPanTarget::World(w) => w,
        other => panic!("{tag}: 期望世界目标，得 {other:?}"),
    }
}

#[test]
fn t01_center_and_four_corners_use_box_norm_and_matrix() {
    let host = [800.0, 600.0];
    let rect = MinimapScreenRect::from_host(host[0], host[1]);
    // §A2 800×600 参考矩形（R469 推演基准）：(x0,x1)=(9.375,148.75)、
    // 底向上 (y0,y1)=(6.875,145.0) ⇒ y 向下 [top,bottom]=[455,593.125]。
    assert!(close(rect.x0, 9.375, 1e-4));
    assert!(close(rect.x1, 148.75, 1e-4));
    assert!(close(rect.top, 455.0, 1e-4));
    assert!(close(rect.bottom, 593.125, 1e-4));
    assert_eq!(rect.rect(), [rect.x0, rect.top, rect.x1, rect.bottom]);

    let box_ = norm_box_from_scale(UiScale::from_size(host[0], host[1]));
    let (rw, rh) = rect_size(&box_);
    let m: Mat3 = [2.0, 0.0, 0.0, 0.0, 3.0, 0.0, 100.0, 200.0, 0.0];
    let mut state = MinimapInputState::new(Some(m));

    // 中心。
    let center = ctx_point(&box_, host[1], rw * 0.5, rh * 0.5);
    let t = world_of(
        captured_target(state.press(BUTTON_LEFT, center, host), "center"),
        "center",
    );
    assert_world(t, expect_affine(&m, rw * 0.5, rh * 0.5), "center");
    assert_eq!(state.captured_button(), Some(BUTTON_LEFT));
    assert!(state.release(BUTTON_LEFT));

    // 四角：底左 ly=0、顶左 ly=rh（y 向下 top 对应 v=1 世界题高侧）。
    for (tag, lx, ly) in [
        ("bottom-left", 0.0, 0.0),
        ("bottom-right", rw, 0.0),
        ("top-left", 0.0, rh),
        ("top-right", rw, rh),
    ] {
        let p = ctx_point(&box_, host[1], lx, ly);
        let t = world_of(captured_target(state.press(BUTTON_LEFT, p, host), tag), tag);
        assert_world(t, expect_affine(&m, lx, ly), tag);
        assert!(state.release(BUTTON_LEFT), "{tag}: 释放捕获");
    }
    assert!(!state.is_captured());

    // 非对称点（1/4 宽、4/5 高）验证 x/y 独立与顶底方向。
    let (lx, ly) = (rw * 0.25, rh * 0.8);
    let p = ctx_point(&box_, host[1], lx, ly);
    let t = world_of(
        captured_target(state.press(BUTTON_LEFT, p, host), "asym"),
        "asym",
    );
    assert_world(t, expect_affine(&m, lx, ly), "asym");
    assert!(state.release(BUTTON_LEFT));
}

#[test]
fn t02_press_drag_release_continuous_and_outside_unclamped() {
    let host = [800.0, 600.0];
    let box_ = norm_box_from_scale(UiScale::from_size(host[0], host[1]));
    let (rw, rh) = rect_size(&box_);
    let m: Mat3 = [1.5, 0.25, 0.0, -0.5, 2.0, 0.0, -300.0, 400.0, 0.0];
    let mut state = MinimapInputState::new(Some(m));

    let p0 = ctx_point(&box_, host[1], rw * 0.5, rh * 0.5);
    let t0 = world_of(
        captured_target(state.press(BUTTON_LEFT, p0, host), "press"),
        "press",
    );
    assert_world(t0, expect_affine(&m, rw * 0.5, rh * 0.5), "press");

    // 连续拖动：每步目标随鼠标位置线性变化（同矩阵直算式，无累积状态）。
    for step in 0..6 {
        let frac = step as f32 / 5.0;
        let (lx, ly) = (rw * (0.1 + 0.16 * frac), rh * (0.2 + 0.5 * frac));
        let p = ctx_point(&box_, host[1], lx, ly);
        let t = world_of(drag_target(state.drag(p, host), "drag"), "drag");
        assert_world(t, expect_affine(&m, lx, ly), "drag");
    }

    // 框外拖动：拖拽体直接读鼠标坐标，不钳制到命中框。
    let outside_local = (rw * 1.5, -0.25 * rh);
    let p_out = ctx_point(&box_, host[1], outside_local.0, outside_local.1);
    assert!(!MinimapScreenRect::from_host(host[0], host[1]).contains(p_out));
    let t_out = world_of(drag_target(state.drag(p_out, host), "drag-out"), "drag-out");
    assert_world(
        t_out,
        expect_affine(&m, outside_local.0, outside_local.1),
        "drag-out",
    );

    // 异钮释放不改变捕获；同钮释放清捕获后拖动 Idle。
    assert!(!state.release(2), "异钮释放应忽略");
    assert_eq!(state.captured_button(), Some(BUTTON_LEFT));
    assert!(state.release(BUTTON_LEFT));
    assert_eq!(state.captured_button(), None);
    assert_eq!(state.drag(p_out, host), MinimapDrag::Idle);
}

#[test]
fn t03_press_outside_or_non_left_ignored_and_cancel_paths() {
    let host = [1920.0, 1080.0];
    let rect = MinimapScreenRect::from_host(host[0], host[1]);
    let m: Mat3 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0];
    let mut state = MinimapInputState::new(Some(m));

    // 框外（左/上/右/下）与右钮均不捕获。
    for p in [
        [rect.x0 - 1.0, rect.bottom - 1.0],
        [rect.x0 + 1.0, rect.top - 1.0],
        [rect.x1 + 1.0, rect.bottom - 1.0],
        [rect.x0 + 1.0, rect.bottom + 1.0],
    ] {
        assert!(!rect.contains(p));
        assert_eq!(state.press(BUTTON_LEFT, p, host), MinimapPress::NotHit);
        assert!(!state.is_captured());
    }
    let inside = [rect.x0 + 1.0, rect.bottom - 1.0];
    assert!(rect.contains(inside));
    assert_eq!(state.press(2, inside, host), MinimapPress::NotHit);
    assert!(!state.is_captured());

    // 取消路径（离窗/失焦/模态/非在局共用 cancel_capture）：清捕获、二次 false。
    let _ = captured_target(state.press(BUTTON_LEFT, inside, host), "press");
    assert!(state.is_captured());
    assert!(state.cancel_capture());
    assert!(!state.is_captured());
    assert!(!state.cancel_capture());
    assert_eq!(state.drag(inside, host), MinimapDrag::Idle);
}

#[test]
fn t04_matrix_absent_captures_without_pan_target() {
    // 产品当前缺实时 M(+0x72c)：结构化为 MatrixAbsent，但按下仍吞掉事件。
    let host = [800.0, 600.0];
    let box_ = norm_box_from_scale(UiScale::from_size(host[0], host[1]));
    let (rw, rh) = rect_size(&box_);
    let p = ctx_point(&box_, host[1], rw * 0.5, rh * 0.5);
    let mut state = MinimapInputState::new(None);
    assert_eq!(
        captured_target(state.press(BUTTON_LEFT, p, host), "absent-press"),
        MinimapPanTarget::MatrixAbsent
    );
    assert_eq!(state.captured_button(), Some(BUTTON_LEFT));
    assert_eq!(
        drag_target(state.drag(p, host), "absent-drag"),
        MinimapPanTarget::MatrixAbsent
    );
    assert!(state.release(BUTTON_LEFT));
    assert_eq!(state.drag(p, host), MinimapDrag::Idle);
}

#[test]
fn t05_wide_tall_square_maps_and_window_resolutions() {
    // 三种投影世界界矩形形状×三种窗口分辨率：布局写站（宽高比/居中偏移）
    // 消费真实 `RebuildSlots::update_layout`，显式仿射夹具把“内容带”映射到
    // 世界界框；验证中心/内容角/非对称点世界坐标均按内容带正确换算。
    let hosts = [[800.0_f32, 600.0_f32], [1920.0, 1080.0], [600.0, 900.0]];
    let shapes: [([f32; 2], [f32; 4], [f32; 2]); 3] = [
        // (投影界 w,h), 世界界 [xmin,ymin,xmax,ymax], 期望比例 rx,ry
        ([64.0, 32.0], [-1000.0, -500.0, 1000.0, 500.0], [1.0, 0.5]),
        ([32.0, 64.0], [-500.0, -1000.0, 500.0, 1000.0], [0.5, 1.0]),
        ([32.0, 32.0], [-1000.0, -1000.0, 1000.0, 1000.0], [1.0, 1.0]),
    ];
    for host in hosts {
        let box_ = norm_box_from_scale(UiScale::from_size(host[0], host[1]));
        let (rw, rh) = rect_size(&box_);
        for (proj, bounds, ratio) in shapes {
            let mut slots = RebuildSlots {
                m654: [0.0; 9],
                m678: [0.0; 9],
                m69c: [0.0; 9],
                m6c0: [0.0; 9],
                m6e4: [0.0; 9],
                m708: [0.0; 9],
            };
            let got_ratio = slots.update_layout(proj, [rw, rh], [0.0, 0.0], [0.0, 0.0]);
            assert_eq!(got_ratio, ratio, "投影比例");
            // 宽高比与居中偏移写站：内容带宽/高＝m69c[0]/m69c[4]，
            // 左下偏移＝m69c[6]/m69c[7]。
            let (span_w, span_h) = (slots.m69c[0], slots.m69c[4]);
            let (off_x, off_y) = (slots.m69c[6], slots.m69c[7]);
            assert!(close(span_w, ratio[0] * rw, 1e-3));
            assert!(close(span_h, ratio[1] * rh, 1e-3));
            assert!(close(off_x, (1.0 - ratio[0]) * 0.5 * rw, 1e-3));
            assert!(close(off_y, (1.0 - ratio[1]) * 0.5 * rh, 1e-3));

            let (xmin, ymin, xmax, ymax) = (bounds[0], bounds[1], bounds[2], bounds[3]);
            let sx = (xmax - xmin) / span_w;
            let sy = (ymax - ymin) / span_h;
            // 显式局部域矩阵夹具：内容带局部像素→世界界框线性映射。
            let m: Mat3 = [
                sx,
                0.0,
                0.0,
                0.0,
                sy,
                0.0,
                xmin - off_x * sx,
                ymin - off_y * sy,
                0.0,
            ];
            let mut state = MinimapInputState::new(Some(m));

            // 内容中心 → 世界界中心。
            let p_center = ctx_point(&box_, host[1], off_x + span_w * 0.5, off_y + span_h * 0.5);
            let t = world_of(
                captured_target(state.press(BUTTON_LEFT, p_center, host), "center"),
                "center",
            );
            assert_world(
                t,
                [(xmin + xmax) * 0.5, (ymin + ymax) * 0.5],
                "content-center",
            );
            assert!(state.release(BUTTON_LEFT));

            // 内容底左/顶右/非对称（1/4 宽、3/4 高）。
            for (lx, ly, wx, wy, tag) in [
                (off_x, off_y, xmin, ymin, "content-bl"),
                (off_x + span_w, off_y + span_h, xmax, ymax, "content-tr"),
                (
                    off_x + span_w * 0.25,
                    off_y + span_h * 0.75,
                    xmin + 0.25 * (xmax - xmin),
                    ymin + 0.75 * (ymax - ymin),
                    "content-asym",
                ),
            ] {
                let p = ctx_point(&box_, host[1], lx, ly);
                let t = world_of(captured_target(state.press(BUTTON_LEFT, p, host), tag), tag);
                assert_world(t, [wx, wy], tag);
                assert!(state.release(BUTTON_LEFT), "{tag}: 释放");
            }
        }
    }
}

#[test]
fn t06_dota_chain_camera_pan_tracks_press_and_drag_both_local_slots() {
    use std::num::NonZeroUsize;
    use std::path::Path;
    use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};
    use war3::world_entry::WorldEntryChain;

    let map = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/DotA v6.83d.w3x"
    ));
    if !map.exists() {
        eprintln!("SKIP_ENV 缺基准语料 DotA v6.83d.w3x");
        return;
    }
    let host = [800.0, 600.0];
    let box_ = norm_box_from_scale(UiScale::from_size(host[0], host[1]));
    let (rw, rh) = rect_size(&box_);
    let m: Mat3 = [4.0, 0.0, 0.0, 0.0, -3.0, 0.0, -2000.0, 1500.0, 0.0];

    // 本地槽 0/1＝DotA 近卫/天灾槽位（槽语义沿会话装载既有口径）。
    for local_slot in [0_i32, 1_i32] {
        let session = match LoadSession::new(
            map,
            LoadPolicy {
                base_files: &["war3map.w3i"],
            },
        )
        .run()
        {
            StartOutcome::Started(s) => s,
            other => panic!("slot {local_slot}: DotA 最小装载应 Started：{other:?}"),
        };
        let mut chain = WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), local_slot);
        chain
            .install_script_lane(Vec::new(), Vec::new())
            .expect("空车道装载");
        let selection_before = chain.selection().ids();
        let mut state = MinimapInputState::new(Some(m));

        let center = ctx_point(&box_, host[1], rw * 0.5, rh * 0.5);
        let t0 = world_of(
            captured_target(state.press(BUTTON_LEFT, center, host), "dota-press"),
            "dota-press",
        );
        assert!(chain.camera_pan_to(t0[0], t0[1]), "相机车道在场");
        let cam = chain.camera_state().expect("相机读面在场");
        assert_eq!(
            cam.target_pos[0], t0[0],
            "slot {local_slot}: press target.x"
        );
        assert_eq!(
            cam.target_pos[1], t0[1],
            "slot {local_slot}: press target.y"
        );

        for (lx, ly) in [
            (rw * 0.2, rh * 0.2),
            (rw * 0.8, rh * 0.6),
            (rw * 0.5, rh * 0.9),
        ] {
            let p = ctx_point(&box_, host[1], lx, ly);
            let t = world_of(drag_target(state.drag(p, host), "dota-drag"), "dota-drag");
            assert!(chain.camera_pan_to(t[0], t[1]));
            let cam = chain.camera_state().expect("相机读面在场");
            assert_eq!(cam.target_pos[0], t[0], "slot {local_slot}: drag target.x");
            assert_eq!(cam.target_pos[1], t[1], "slot {local_slot}: drag target.y");
        }
        assert!(state.release(BUTTON_LEFT));
        assert_eq!(
            chain.selection().ids(),
            selection_before,
            "slot {local_slot}: 小地图按下/拖动不得改变选择集"
        );
    }
}
