//! E-0255 §1/§2/§3 消费刀（对局 HUD 动态面写方；2026-11-17 P2 写码班线E，
//! 纯消费零新取证）。
//!
//! 验收面（quad 计数>0 结构性证明，非截图）：
//! 1. **CONTROL 绑定趟普查**（E-0255 §1 FUN_6f080680 消费）——GRD 三按钮五
//!    绑定全命中+consumed、型门（BACKDROP=7 前四槽/HIGHLIGHT↔0x12 第五槽
//!    语料对合）、槽六沿留⑥恒空；
//! 2. **CONTROL 面帧 quad 结构证明**——预建承载模型（bd750 填满控件：面帧
//!    几何恒取控件宿主矩形）以控件矩形为走查宿主 → **9 quads**（1 平铺背景
//!    +8 九宫片）dst/纹理钉值；
//! 3. **in-situ 零贡献归因改写**（0-quad 断言面第三案）——GRD Ending 发射
//!    走查按钮面零贡献=按钮布局链哨兵失败（GLUETEXTBUTTON SetPoint 依赖
//!    GameResultText→文本帧布局因子缺→SlotQuadEval 哨兵）+consumed 语义
//!    （面帧=预建承载非独立布局帧），非「机制未取证」（前车两例：SIMPLEFRAME
//!    树零 Backdrop 面/DialogBackdrop 0x153=t20）；
//! 4. **结果码投影接线**（E-0255 §2）——apply_result_code 值域门/缓存站模型/
//!    变体链；
//! 5. BACKDROP 施加体运行背板配置面（语料载体）。

mod common;

use std::path::Path;
use war3::game_hud::backdrop::{
    backdrop_runtime_config, control_binding_census, control_binding_trip, ControlSlotGate,
};
use war3::game_hud::{HudAssetContext, HudRuntime};
use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};
use war3::glue::ingame::screen::NO_SCREEN;
use war3::glue::ingame::Phase;
use war3::render::frameui::walk_screen;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const DOTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);

fn ending_runtime() -> Option<(HudRuntime, war3::fdf::layout::LayoutRect)> {
    if !Path::new(DOTA).exists() {
        eprintln!("SKIP_ENV: 缺基准语料 DotA v6.83d.w3x：{DOTA}");
        return None;
    }
    let session = match LoadSession::new(
        Path::new(DOTA),
        LoadPolicy {
            base_files: &["war3map.w3i"],
        },
    )
    .run()
    {
        StartOutcome::Started(s) => s,
        other => panic!("DotA 会话链应 Started：{other:?}"),
    };
    let mut rt = HudRuntime::bind(&session, HudAssetContext::new(INSTALL)).expect("HUD 绑定");
    // Ending 快照 ⇒ GameResultDialog 显示位在身（bind 期非 Ending=隐藏位，
    // E-0193 层 4 同一规则）。
    rt.apply_snapshot(&war3::game_session::HudSnapshot {
        phase: Phase::Ending,
        screen_enum: NO_SCREEN,
        ..session.hud_snapshot()
    });
    let host = war3::fdf::layout::LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    };
    let scale = 800.0f32;
    let rect = rt
        .ending_emission_rect("GameResultDialog", host, scale)
        .expect("锚契约成员应有发射根矩形");
    Some((rt, rect))
}

/// E-0255 §1 CONTROL 绑定趟普查（语料级）：GRD 三 GLUETEXTBUTTON（INHERITS
/// WITHCHILDREN EscMenuButtonTemplate）五绑定全命中。
#[test]
fn control_binding_trip_corpus_census() {
    let Some((rt, _)) = ending_runtime() else {
        return;
    };
    let gr = rt.binding("GameResultDialog").unwrap();
    let tree = gr.tree.as_ref().unwrap();
    let census = control_binding_census(tree);
    assert_eq!(
        census.len(),
        3,
        "三按钮各一绑定槽表：{:?}",
        census.iter().map(|(n, _)| *n).collect::<Vec<_>>()
    );
    let names: Vec<&str> = census.iter().map(|(n, _)| *n).collect();
    assert_eq!(
        names,
        vec![
            "GameResultContinueButton",
            "GameResultRestartButton",
            "GameResultQuitButton"
        ]
    );
    for (name, slots) in &census {
        assert_eq!(slots.len(), 6, "{name} 六槽");
        // 前四槽：BACKDROP 型门+绑定面名（WITHCHILDREN 继承模板子帧，四钮同名
        // 模板面——语料形 ButtonBackdropTemplate 族）+consumed。
        for (i, s) in slots.iter().take(4).enumerate() {
            assert_eq!(s.gate, ControlSlotGate::Backdrop, "{name} 槽{i}");
            assert!(s.consumed, "{name} 槽{i} 应命中：{s:?}");
        }
        assert_eq!(
            slots[0].bound_child.as_deref(),
            Some("ButtonBackdropTemplate"),
            "{name} 常态背板绑定面"
        );
        assert_eq!(
            slots[1].bound_child.as_deref(),
            Some("ButtonPushedBackdropTemplate")
        );
        assert_eq!(
            slots[2].bound_child.as_deref(),
            Some("ButtonDisabledBackdropTemplate")
        );
        assert_eq!(
            slots[3].bound_child.as_deref(),
            Some("ButtonDisabledPushedBackdropTemplate")
        );
        // 第五槽：0x12 门（语料对合 HIGHLIGHT 型名）+consumed。
        assert_eq!(slots[4].gate, ControlSlotGate::Highlight);
        assert_eq!(
            slots[4].bound_child.as_deref(),
            Some("ButtonMouseOverHighlightTemplate"),
            "{name} 悬停高亮绑定面（语料对合名）"
        );
        // 第六槽沿留⑥：名缺恒空（consumed=false）。
        assert_eq!(slots[5].gate, ControlSlotGate::Unstated);
        assert!(slots[5].bind_name.is_none());
        assert!(!slots[5].consumed);
        // consumed 与命中一一对应。
        for s in slots {
            assert_eq!(s.consumed, s.bound_child.is_some());
        }
    }
    // 直接子比对（trip 对根）：对 GRD 根（DIALOG，无绑定属性）跑=全空槽。
    let root_slots = control_binding_trip(tree, tree.root());
    assert!(
        root_slots.iter().all(|s| !s.consumed),
        "DIALOG 根无 CONTROL 绑定"
    );
}

/// E-0255 §1 CONTROL 面帧 quad 结构证明：预建承载模型（每态
/// `Ordinal_401(0x1dc)` 建 CBackdropFrame→`FUN_6f0bd750(背板+0xb4, 控件
/// +0xb4,1)`=SetAllPoints 填满控件）——面帧几何恒取控件宿主矩形。以控件
/// 矩形为走查宿主 ⇒ 面帧发 **9 quads**（1 平铺背景+8 九宫片，全屏宿主下
/// 八片全有空间）。dst/纹理钉值（EscMenuButtonBackdropTemplate 语料结构：
/// BackgroundSize 0.256×800=204.8、Insets 0.005×800=4）。
#[test]
fn control_face_quad_structural_proof() {
    let Some((rt, _)) = ending_runtime() else {
        return;
    };
    let gr = rt.binding("GameResultDialog").unwrap();
    let tree = gr.tree.as_ref().unwrap();
    let host = war3::fdf::layout::LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    };
    let btn = rt
        .arena()
        .find_child("GameResultQuitButton")
        .expect("Quit 按钮应在 arena");
    let sub = walk_screen(&rt.arena(), tree, btn, host, 800.0, |node| {
        war3::render::backdrop_background(node).map(str::to_owned)
    });
    // quad 计数>0 结构性证明（非截图）：9=1 背景+8 边框片（发射序
    // E-0223④ 背景→BR→TR→BL→TL→B→T→R→L）。
    assert_eq!(sub.quads.len(), 9, "常态背板面 1+8 片（全屏宿主）");
    // 几何=控件宿主矩形（bd750 填满控件模型）：背景片=insets 4 内缩。
    let q0 = sub.quads[0].dst;
    assert!(
        q0.iter()
            .zip([4.0, 4.0, 796.0, 596.0])
            .all(|(a, b)| (a - b).abs() < 0.01),
        "背景片 dst={q0:?} 应为宿主矩形 insets 4 内缩"
    );
    // 角片 10.0（CornerSize 0.0125×800，E-0223 2026-12-01 勘误；发射序 UL/UR/BL/BR）：
    // UL 角=[0,0,10,10]、BR 角（片4）=[790,590,800,600]。
    let ul = sub.quads[1].dst;
    assert!(
        ul.iter()
            .zip([0.0, 0.0, 10.0, 10.0])
            .all(|(a, b)| (a - b).abs() < 0.01),
        "UL 角片 dst={ul:?}"
    );
    let br = sub.quads[4].dst;
    assert!(
        br.iter()
            .zip([790.0, 590.0, 800.0, 600.0])
            .all(|(a, b)| (a - b).abs() < 0.01),
        "BR 角片 dst={br:?}"
    );
    // 纹理面=按钮族皮肤键（语料 EscMenuButtonBackdropTemplate 值域）。
    assert!(sub
        .textures
        .iter()
        .any(|t| t.ends_with("EscMenuButtonBackground.blp")));
    assert!(sub
        .textures
        .iter()
        .any(|t| t.ends_with("EscMenuButtonBorder.blp")));
    for q in &sub.quads {
        assert!((q.texture as usize) < sub.textures.len());
    }
    // 三按钮同构（Pushed/Disabled 面=同模板族同几何——绑定面名互异仅纹理
    // 键异；此处 Quit 常态面已钉，重启/继续钮同走查同形）。
    for bname in ["GameResultContinueButton", "GameResultRestartButton"] {
        let f = rt.arena().find_child(bname).expect("按钮在 arena");
        let sub = walk_screen(&rt.arena(), tree, f, host, 800.0, |node| {
            war3::render::backdrop_background(node).map(str::to_owned)
        });
        assert_eq!(sub.quads.len(), 9, "{bname} 同构 9 quads");
    }
}

/// 0-quad 断言面改写（第三案）：GRD Ending 发射走查（发射根矩形=对话框
/// 矩形）按钮面**零贡献**=归因档钉定——按钮布局链哨兵失败（GLUETEXTBUTTON
/// SetPoint 依赖 GameResultText→标题文本帧布局因子缺→SlotQuadEval 哨兵；
/// bounds=None ⇒ 槽11/ControlBackdrop 发射段不达）+consumed 语义（面帧=
/// 预建承载非独立布局帧，零布局输入）。前车两案：SIMPLEFRAME 树零 Backdrop
/// 面（E-0209 首帧窗）/DialogBackdrop 0x153=t20（E-0193 动态班）。
#[test]
fn in_situ_button_face_zero_contribution_attribution() {
    let Some((rt, rect)) = ending_runtime() else {
        return;
    };
    // 发射走查（对话框根矩形=walk 宿主，机制④ 同源）：全树=背板 carrier
    // 7 片（1 背景+6 边框；153.6<2×102.4 上下边片无空间不发），按钮面零贡献。
    let gr = rt.binding("GameResultDialog").unwrap();
    let sub = walk_screen(
        &rt.arena(),
        gr.tree.as_ref().unwrap(),
        gr.frame,
        rect,
        800.0,
        |node| war3::render::backdrop_background(node).map(str::to_owned),
    );
    assert_eq!(
        sub.quads.len(),
        9,
        "Ending 发射=carrier 9 片（E-0223 2026-12-01 CornerSize 勘误，按钮面零贡献）"
    );
    // 归因载体钉值：纹理面只含对话框 carrier 皮肤键（EscMenuBackground/
    // Border），无按钮族键（EscMenuButtonBackground 零入表=in-situ 零贡献）。
    assert!(sub
        .textures
        .iter()
        .all(|t| t.ends_with("EscMenuBackground.blp") || t.ends_with("EscMenuBorder.blp")));
    // 归因上游：按钮 frame 的布局矩形在 GRD 子树走查上下文=哨兵失败
    // （layout_px_rects 无发射变体同引擎——按钮不入表）。
    let rects = war3::render::frameui::layout_px_rects(
        &rt.arena(),
        gr.tree.as_ref().unwrap(),
        gr.frame,
        rect,
        800.0,
    );
    let btn = rt.arena().find_child("GameResultQuitButton").unwrap();
    assert!(
        rects.iter().all(|(f, _)| *f != btn),
        "按钮帧应因布局哨兵不入矩形表（归因=布局链未解）"
    );
    // 对照：对话框 carrier 帧（set_all_points 机制②载体）在表且=根矩形。
    let carrier = rt.arena().find_child("GameResultBackdrop").unwrap();
    let (_f, c) = rects
        .iter()
        .find(|(f, _)| *f == carrier)
        .expect("机制②载体应在表");
    let close =
        |a: &[f32; 4], b: &[f32; 4]| a.iter().zip(b.iter()).all(|(x, y)| (x - y).abs() < 0.01);
    // 表=像素空间相对宿主原点：根矩形→[0,0,W,H]。
    let root_px = [0.0, 0.0, rect.c[3] - rect.c[1], rect.c[2] - rect.c[0]];
    assert!(
        close(c, &root_px),
        "carrier px 矩形=根矩形（set_all_points）：{c:?} vs {root_px:?}"
    );
    // 幂等：同走查重复=同值。
    let sub2 = walk_screen(
        &rt.arena(),
        gr.tree.as_ref().unwrap(),
        gr.frame,
        rect,
        800.0,
        |node| war3::render::backdrop_background(node).map(str::to_owned),
    );
    assert_eq!(sub, sub2);
}

/// E-0255 §2 结果码投影接线（层 4c）：值域门 {0,1,2,3}+缓存站模型+变体链；
/// 域外=结构化错误不猜。
#[test]
fn result_code_projection_wiring() {
    use war3::game_hud::HudVariantError;
    use war3::glue::gameover::Variant;

    let Some((mut rt, _)) = ending_runtime() else {
        return;
    };
    // 未施加：缓存/变体双 None。
    assert_eq!(rt.result_code_cache(), None);
    assert_eq!(rt.result_variant(), None);
    // 码 3（仅 Quit）：缓存=3 原值+变体 QuitOnly。
    rt.apply_result_code(3).expect("3 在值域");
    assert_eq!(rt.result_code_cache(), Some(3));
    assert_eq!(rt.result_variant(), Some(Variant::QuitOnly));
    // 码 0（Continue）：同源链（变体+缓存幂等覆写）。
    rt.apply_result_code(0).expect("0 在值域");
    assert_eq!(rt.result_code_cache(), Some(0));
    assert_eq!(rt.result_variant(), Some(Variant::ContinueOnly));
    // 域外（4/-1）：结构化错误不猜——缓存与变体零扰动。
    assert_eq!(
        rt.apply_result_code(4),
        Err(HudVariantError::UnprovenCode(4))
    );
    assert_eq!(
        rt.apply_result_code(-1),
        Err(HudVariantError::UnprovenCode((-1i32) as u32))
    );
    assert_eq!(rt.result_code_cache(), Some(0), "域外不进缓存");
    assert_eq!(rt.result_variant(), Some(Variant::ContinueOnly));
    // stats 读面：first_frame 携缓存（层 4c 落账进首帧统计）。
    let (_list, stats) = rt.first_frame();
    assert_eq!(stats.result_code_cache, Some(0));
    assert_eq!(stats.result_variant, Some(Variant::ContinueOnly));
    assert!(stats.result_dialog_visible, "Ending 相位显示位在身");
    // summary_line 携缓存字段（结构化单行审计面）。
    assert!(stats.summary_line().contains("result-code=Some(0)"));
}

/// BACKDROP 施加体运行背板配置面（E-0255 §1 语料载体）：GameResultBackdrop
/// 定义节点（机制②载体）→ 配置面（背景/边缘文件+脏标）。
#[test]
fn backdrop_runtime_config_corpus_carrier() {
    let Some((rt, _)) = ending_runtime() else {
        return;
    };
    let gr = rt.binding("GameResultDialog").unwrap();
    let tree = gr.tree.as_ref().unwrap();
    let carrier = tree
        .nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some("GameResultBackdrop"))
        .expect("机制②载体节点应在树");
    let cfg = backdrop_runtime_config(carrier).expect("载体有纹理配置");
    assert_eq!(cfg.background.as_deref(), Some("EscMenuBackground"));
    assert_eq!(cfg.edge_file.as_deref(), Some("EscMenuBorder"));
    assert!(cfg.dirty, "施加即置脏标（+0x1d8=1）");
    // 无纹理配置节点=None（STRSET 空回落空串的模型面）。
    let text_node = tree
        .nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some("GameResultText"))
        .expect("TEXT 节点在树");
    assert!(backdrop_runtime_config(text_node).is_none());
}
