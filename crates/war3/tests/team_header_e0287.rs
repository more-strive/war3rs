//! E-0287 增补 L 事实㊿／增补 P 定谳①–⑤ 消费：势力标题帧样式模型＋悬停变白＋标题
//! 文本三支（TEAMHDR-W 菜单台账 R430；纯消费零 REA job 零 War3.exe 启动/attach 零
//! 运行期探针 零视觉判读；全量未跑〔多窗口令〕）。
//!
//! 验收向量母本（只读引用，不运行探针）＝`evidence/summaries/prefs-pagebind-ev.txt`
//! （44 PASS／85 行 LF）＋`evidence/summaries/prefs-fontflag-ev.txt`（29 PASS／41 行
//! LF；`--write`/`--check` 双跑同哈希 `7190407a…5cccb`）：色站族 imm32 主色
//! `0xfffed312`／高亮 `0xffffffff`／禁用 `0xff666666`（S1.color_stations）、影偏位型
//! `0x3a83126f(+0.001)`／`0xba83126f(−0.001)`（S1.shadow_imms）、位名 0x200=
//! HIGHLIGHTONMOUSEOVER／0x8=FIXEDSIZE（S1.verdict_names／E-0111③ 八名表）、
//! ChatroomHeaders=0.011＋0.003＝0.014（S3.chatroomheaders_value／S3.fadd_bits）、
//! 标题文本三支（增补 L 事实㊿ 站 0x6f299c83–cdb）。

use std::path::Path;

use war3::fdf::layout::UiScale;
use war3::font::{fontflags_flag, statecolor};
use war3::glue::mapinfo::MapLobbyMeta;
use war3::glue::teamsetup::{
    SlotRecord9B, TEAMSETUP_HEADER_COLOR_ARGB, TEAMSETUP_HEADER_DISABLED_ARGB,
    TEAMSETUP_HEADER_FLAG_FIXEDSIZE, TEAMSETUP_HEADER_FLAG_HIGHLIGHT_ON_MOUSEOVER,
    TEAMSETUP_HEADER_FONT_FLAGS, TEAMSETUP_HEADER_FONT_HEIGHT_UI, TEAMSETUP_HEADER_HEIGHT_PAD_UI,
    TEAMSETUP_HEADER_HIGHLIGHT_ARGB, TEAMSETUP_HEADER_JUSTV, TEAMSETUP_HEADER_SHADOW_ARGB,
    TEAMSETUP_HEADER_SHADOW_OFFSET_UI, TEAM_OBSERVER_SENTINEL,
};
use war3::menuflow::lan::teamsetup_ui::{
    compute_teamsetup_layout_xy, handle_teamsetup_hover_xy, teamsetup_header_title,
    ActiveSlotPopup, PopupCMenuFace, PopupFace, SlotPopupKind, TeamHeaderStyle, TeamSetupStrings,
    TeamSetupUiState, TEAMSETUP_HEADER_STYLE,
};

/// 800×600 宿主分轴定标（`W/0.8`＝`H/0.6`＝1000；E-0321 既有测试同值）。
const UI_SCALE: UiScale = UiScale {
    x: 1000.0,
    y: 1000.0,
};
/// 测试 `TeamSetupContainer` 矩形（px-down `[左, 顶, 右, 底]`）。
const TS_PX: [f32; 4] = [100.0, 200.0, 500.0, 500.0];

fn read_lf(rel: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel);
    let raw = std::fs::read(&path).unwrap_or_else(|e| panic!("读 {rel}: {e}"));
    raw.into_iter().filter(|&b| b != b'\r').collect()
}

fn slot(team: u8) -> SlotRecord9B {
    SlotRecord9B {
        player_id: 0,
        download_percent: 100,
        slot_status: 2,
        is_computer: 0,
        team,
        color: team.min(11),
        race: 0x20,
        ai_difficulty: 1,
        handicap: 100,
    }
}

/// 双势力＋观察者槽组（DotA 形：team 0/1 各一行＋观察者 0xc 一行）。
fn dota_slots() -> Vec<SlotRecord9B> {
    vec![slot(0), slot(1), slot(TEAM_OBSERVER_SENTINEL)]
}

fn dota_meta() -> MapLobbyMeta {
    MapLobbyMeta {
        is_custom_forces: true,
        fixed_player_settings: false,
        force_names: vec!["近卫军团".to_string(), "天灾军团".to_string()],
        initial_slots: dota_slots(),
        slot_fixed_player: vec![false; 3],
        team_count: 2,
    }
}

/// T0：验收向量母本在档（摘要行数＋PASS 计数尾行＝探针 `--write` 落档读数）。
#[test]
fn t0_evidence_acceptance_summary_anchors() {
    let pagebind = read_lf("evidence/summaries/prefs-pagebind-ev.txt");
    let text = String::from_utf8(pagebind).expect("utf8");
    assert_eq!(
        text.lines().count(),
        85,
        "pagebind 摘要 85 行（增补 L 登记值）"
    );
    assert!(
        text.contains("PASS 44 FAIL 0"),
        "pagebind 探针 44/44 尾行应在档"
    );

    let fontflag = read_lf("evidence/summaries/prefs-fontflag-ev.txt");
    let text = String::from_utf8(fontflag).expect("utf8");
    assert_eq!(
        text.lines().count(),
        41,
        "fontflag 摘要 41 行（增补 P 登记值）"
    );
    assert!(
        text.contains("总计：29 PASS / 0 FAIL"),
        "fontflag 探针 29/29 尾行应在档"
    );
    assert!(
        text.contains("主色 0xfffed312／高亮色 0xffffffff／禁用色 0xff666666"),
        "色站族 imm32 验收行应在档"
    );
    assert!(
        text.contains("字体旗 0x200=HIGHLIGHTONMOUSEOVER（表[4]）、0x8=FIXEDSIZE（表[0]）"),
        "位名定谳行应在档"
    );
    assert!(
        text.contains("生效标题高=0.011+0.003=0.014"),
        "ChatroomHeaders 高度闭合行应在档"
    );
}

/// T1：样式常量钉（C-TH-1；位型＝探针 S1.shadow_imms／S3.fadd_bits 读数）＋位名互证。
#[test]
fn t1_header_style_constant_pins() {
    assert_eq!(TEAMSETUP_HEADER_COLOR_ARGB, 0xfffed312, "主色金");
    assert_eq!(TEAMSETUP_HEADER_HIGHLIGHT_ARGB, 0xffff_ffff, "高亮白");
    assert_eq!(TEAMSETUP_HEADER_DISABLED_ARGB, 0xff66_6666, "禁用色");
    assert_eq!(TEAMSETUP_HEADER_SHADOW_ARGB, 0xff00_0000, "影色黑");
    assert_eq!(
        TEAMSETUP_HEADER_SHADOW_OFFSET_UI.map(f32::to_bits),
        [0x3a83126f, 0xba83126f],
        "影偏位型（S1.shadow_imms 探针钉）"
    );
    assert_eq!(TEAMSETUP_HEADER_JUSTV, 1, "JustV=1（站 0x6f299bbc push 1）");
    assert_eq!(
        TEAMSETUP_HEADER_FONT_HEIGHT_UI, 0.011,
        "ChatroomHeaders 语料生效值（增补 P 定谳④）"
    );
    assert_eq!(
        TEAMSETUP_HEADER_HEIGHT_PAD_UI.to_bits(),
        0x3b449ba6,
        "高加项位型（S3.fadd_bits 探针钉 0x6f97b458）"
    );
    assert_eq!(TEAMSETUP_HEADER_FLAG_HIGHLIGHT_ON_MOUSEOVER, 0x200);
    assert_eq!(TEAMSETUP_HEADER_FLAG_FIXEDSIZE, 0x8);
    assert_eq!(
        TEAMSETUP_HEADER_FONT_FLAGS,
        TEAMSETUP_HEADER_FLAG_HIGHLIGHT_ON_MOUSEOVER | TEAMSETUP_HEADER_FLAG_FIXEDSIZE
    );
    // 位名互证：font::FONTFLAGS_TABLE 八名表（E-0111③）与 statecolor 旗位常量同值。
    assert_eq!(
        fontflags_flag("HIGHLIGHTONMOUSEOVER"),
        Some(TEAMSETUP_HEADER_FLAG_HIGHLIGHT_ON_MOUSEOVER)
    );
    assert_eq!(
        fontflags_flag("FIXEDSIZE"),
        Some(TEAMSETUP_HEADER_FLAG_FIXEDSIZE)
    );
    assert_eq!(
        statecolor::FLAG_HIGHLIGHT_ON_MOUSEOVER,
        TEAMSETUP_HEADER_FLAG_HIGHLIGHT_ON_MOUSEOVER
    );
}

/// T2：样式模型色挑支真值表（C-TH-2；slot66 态门次序＝禁用优先于高亮，E-0275⑤／
/// 增补 P 定谳②）＋旗标 0x200 未置时悬停不生效。
#[test]
fn t2_header_style_color_truth_table() {
    let style = TEAMSETUP_HEADER_STYLE;
    // 字段全钉（E0287 单源＝常量透传）。
    assert_eq!(style.color_argb, TEAMSETUP_HEADER_COLOR_ARGB);
    assert_eq!(style.highlight_argb, TEAMSETUP_HEADER_HIGHLIGHT_ARGB);
    assert_eq!(style.disabled_argb, TEAMSETUP_HEADER_DISABLED_ARGB);
    assert_eq!(style.shadow_argb, TEAMSETUP_HEADER_SHADOW_ARGB);
    assert_eq!(style.shadow_offset_ui, TEAMSETUP_HEADER_SHADOW_OFFSET_UI);
    assert_eq!(style.justify_v, TEAMSETUP_HEADER_JUSTV);
    assert_eq!(style.font_flags, TEAMSETUP_HEADER_FONT_FLAGS);
    assert_eq!(style.font_height_ui, TEAMSETUP_HEADER_FONT_HEIGHT_UI);
    assert_eq!(style.height_pad_ui, TEAMSETUP_HEADER_HEIGHT_PAD_UI);

    // 真值表四态：激活主色金／激活∧悬停高亮白／禁用禁色／禁用∧悬停仍禁色
    // （禁用优先于高亮＝slot66 非置位支先于态门组）。
    assert_eq!(
        style.text_color(false, false),
        0xfffed312,
        "激活无悬停＝主色"
    );
    assert_eq!(
        style.text_color(true, false),
        0xffffffff,
        "激活悬停＝高亮白"
    );
    assert_eq!(style.text_color(false, true), 0xff666666, "禁用＝禁用色");
    assert_eq!(
        style.text_color(true, true),
        0xff666666,
        "禁用∧悬停仍禁用色（禁用优先于高亮）"
    );

    // 旗标块 0x200 未置（他帧样式面）：悬停不生效回主色（slot66 旗标假跳过态门组）。
    let no_hilite_flag = TeamHeaderStyle {
        font_flags: style.font_flags & !TEAMSETUP_HEADER_FLAG_HIGHLIGHT_ON_MOUSEOVER,
        ..style
    };
    assert_eq!(
        no_hilite_flag.text_color(true, false),
        0xfffed312,
        "0x200 未置＝悬停不生效"
    );
    // 0x8 FIXEDSIZE 位单独在场不携带色语义（增补 P 定谳③：不入色挑支）。
    let only_fixedsize = TeamHeaderStyle {
        font_flags: TEAMSETUP_HEADER_FLAG_FIXEDSIZE,
        ..style
    };
    assert_eq!(only_fixedsize.text_color(true, false), 0xfffed312);
}

/// T3：标题文本三支（C-TH-3；增补 L 事实㊿ 站 0x6f299c83–cdb）：
/// 观察者／势力名（含空名＝串拷贝不过滤）／越界 TEAM_FORMAT(team+1)。
#[test]
fn t3_header_text_three_branches() {
    let strings = TeamSetupStrings::default();
    assert_eq!(strings.colon_observers, "Observers:");
    assert_eq!(strings.team_format, "Team %u");

    let forces = ["近卫军团".to_string(), "天灾军团".to_string()];
    assert_eq!(
        teamsetup_header_title(0, &forces, 2, &strings),
        "近卫军团",
        "team<势力数＝势力名"
    );
    assert_eq!(teamsetup_header_title(1, &forces, 2, &strings), "天灾军团");
    assert_eq!(
        teamsetup_header_title(TEAM_OBSERVER_SENTINEL, &forces, 2, &strings),
        "Observers:",
        "team==0xc＝COLON_OBSERVERS"
    );
    assert_eq!(
        teamsetup_header_title(2, &forces, 2, &strings),
        "Team 3",
        "越界＝TEAM_FORMAT(team+1)（产品既有格式化函数）"
    );
    assert_eq!(
        teamsetup_header_title(11, &forces, 2, &strings),
        "Team 12",
        "越界上界支"
    );

    // 空势力名＝串拷贝承载空串（证据分支条件＝索引<势力数，无 is_empty 过滤；
    // 旧承载对空名回退 TEAM_FORMAT＝本刀对齐删除）。
    let empty_first = [String::new(), "天灾军团".to_string()];
    assert_eq!(
        teamsetup_header_title(0, &empty_first, 2, &strings),
        "",
        "空势力名＝串拷贝空串"
    );
    // 势力数 0（w3i 零势力记录）＝全 TEAM_FORMAT。
    assert_eq!(
        teamsetup_header_title(0, &[], 0, &strings),
        "Team 1",
        "零势力数＝全越界支"
    );
}

/// T4：标题几何与 y 推进（C-TH-4；增补 P 定谳⑤ 生效高 0.014×scale；增补 M 事实 M4
/// 条目下标＝team 值）。DotA 形三组：标题(14px)→行(25px) 交替推进。
#[test]
fn t4_header_layout_geometry_and_y_advance() {
    let strings = TeamSetupStrings::default();
    let meta = dota_meta();
    let slots = dota_slots();
    let layout = compute_teamsetup_layout_xy(TS_PX, UI_SCALE, &slots, Some(&meta), &strings);

    // 标题高＝生效标题高 0.014×1000＝14px（> 12px 产品像素下限＝纯证据形）。
    let hdr_h = (TEAMSETUP_HEADER_FONT_HEIGHT_UI + TEAMSETUP_HEADER_HEIGHT_PAD_UI) * UI_SCALE.y;
    assert!((hdr_h - 14.0).abs() < 1e-3, "生效标题高 14px，got {hdr_h}");
    let row_h = (0.025f32 * UI_SCALE.y).max(16.0);
    assert!((row_h - 25.0).abs() < 1e-3);

    assert_eq!(layout.headers.len(), 3, "三组各一标题");
    assert_eq!(layout.rows.len(), 3);
    // 条目序＝team 升幂（0、1、观察者 0xc；增补 M 事实 M4 条目下标＝team 值）。
    assert_eq!(
        layout.headers.iter().map(|h| h.team).collect::<Vec<_>>(),
        [0, 1, TEAM_OBSERVER_SENTINEL]
    );

    // y 推进链：y 起点＝容器顶（+0.0025 起算被钳制）；标题→行→标题→行→标题→行。
    let y0 = (TS_PX[1] - 0.0025 * UI_SCALE.y).max(TS_PX[1]);
    let expect_headers: [(f32, f32); 3] = [
        (y0, y0 + hdr_h),
        (y0 + hdr_h + row_h, y0 + 2.0 * hdr_h + row_h),
        (
            y0 + 2.0 * hdr_h + 2.0 * row_h,
            y0 + 3.0 * hdr_h + 2.0 * row_h,
        ),
    ];
    for (i, hdr) in layout.headers.iter().enumerate() {
        assert!(
            (hdr.rect_px[1] - expect_headers[i].0).abs() < 1e-3
                && (hdr.rect_px[3] - expect_headers[i].1).abs() < 1e-3,
            "标题{i} y 推进 {:?}≠{:?}",
            hdr.rect_px,
            expect_headers[i]
        );
        assert!(
            (hdr.rect_px[3] - hdr.rect_px[1] - hdr_h).abs() < 1e-3,
            "标题高 14px"
        );
    }
    // 行紧跟其组标题底沿（y 按标题文本高推进）。
    assert!(
        (layout.rows[0].rect_px[1] - layout.headers[0].rect_px[3]).abs() < 1e-3,
        "组 0 行顶＝标题底"
    );
    assert!(
        (layout.rows[1].rect_px[1] - layout.headers[1].rect_px[3]).abs() < 1e-3,
        "组 1 行顶＝标题底"
    );
    assert!(
        (layout.rows[2].rect_px[1] - layout.headers[2].rect_px[3]).abs() < 1e-3,
        "观察者行顶＝标题底"
    );
    // 三支文本经布局出口复核（helper 同源）。
    assert_eq!(layout.headers[0].text, "近卫军团");
    assert_eq!(layout.headers[1].text, "天灾军团");
    assert_eq!(layout.headers[2].text, "Observers:");
}

/// T5：悬停状态机（C-TH-5；增补 P 定谳② 悬停变白）：入→Some(team) 变更报真、
/// 同矩形内移动零变化、离→None、弹窗展开优先消费（标题悬停清空）。
#[test]
fn t5_header_hover_state_machine() {
    let strings = TeamSetupStrings::default();
    let meta = dota_meta();
    let slots = dota_slots();
    let layout = compute_teamsetup_layout_xy(TS_PX, UI_SCALE, &slots, Some(&meta), &strings);
    let hdr = |i: usize| layout.headers[i].rect_px;
    let center = |r: [f32; 4]| ((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5);

    let mut ui = TeamSetupUiState::default();
    assert_eq!(ui.hovered_header, None, "ctor 缺省无悬停");

    // 入标题 0：变更报真、悬停 team=0。
    let (x, y) = center(hdr(0));
    assert!(
        handle_teamsetup_hover_xy(&mut ui, &slots, Some(TS_PX), UI_SCALE, Some(&meta), x, y),
        "入标题应报变更"
    );
    assert_eq!(ui.hovered_header, Some(0));
    // 同矩形内移动：零变化。
    assert!(!handle_teamsetup_hover_xy(
        &mut ui,
        &slots,
        Some(TS_PX),
        UI_SCALE,
        Some(&meta),
        x + 5.0,
        y + 2.0
    ));
    assert_eq!(ui.hovered_header, Some(0));
    // 移到观察者标题：变更 team=0xc。
    let (x3, y3) = center(hdr(2));
    assert!(
        handle_teamsetup_hover_xy(&mut ui, &slots, Some(TS_PX), UI_SCALE, Some(&meta), x3, y3),
        "入观察者标题应报变更"
    );
    assert_eq!(ui.hovered_header, Some(TEAM_OBSERVER_SENTINEL));
    // 移到槽行区（非标题）：离开→None 变更报真。
    let row = layout.rows[0].rect_px;
    let (x4, y4) = center(row);
    assert!(
        handle_teamsetup_hover_xy(&mut ui, &slots, Some(TS_PX), UI_SCALE, Some(&meta), x4, y4),
        "离标题应报变更"
    );
    assert_eq!(ui.hovered_header, None, "离标题＝None");
    // 容器外：保持 None 零变更。
    assert!(
        !handle_teamsetup_hover_xy(
            &mut ui,
            &slots,
            Some(TS_PX),
            UI_SCALE,
            Some(&meta),
            10.0,
            10.0
        ),
        "容器外零变更"
    );
    // 容器矩形缺席（模板未装载体）：无标题可悬停。
    assert!(
        !handle_teamsetup_hover_xy(&mut ui, &slots, None, UI_SCALE, Some(&meta), x, y),
        "容器缺席零命中"
    );
    assert_eq!(ui.hovered_header, None);
    // 标准布局（meta 无自定义势力）＝headers 空，容器内亦 None。
    assert!(
        !handle_teamsetup_hover_xy(&mut ui, &slots, Some(TS_PX), UI_SCALE, None, x, y),
        "标准布局零标题"
    );
    assert_eq!(ui.hovered_header, None);

    // 弹窗展开＝弹窗优先：标题悬停清空、项悬停照旧。
    ui.active_popup = Some(ActiveSlotPopup {
        slot_idx: 0,
        kind: SlotPopupKind::Name,
        menu_px: [150.0, 220.0, 260.0, 300.0],
        item_pxs: vec![[150.0, 220.0, 260.0, 248.0], [150.0, 248.0, 260.0, 276.0]],
        labels: vec!["Open".to_string(), "Closed".to_string()],
        color_indices: Vec::new(),
        team_values: Vec::new(),
        hover_idx: None,
        face: PopupFace::CMenu(PopupCMenuFace {
            backdrop_frame: None,
            highlight_argb: 0xfffcd211,
            item_font_height: 0.0,
        }),
    });
    // 移到项 1：项悬停变更报真、标题悬停保持 None。
    assert!(
        handle_teamsetup_hover_xy(
            &mut ui,
            &slots,
            Some(TS_PX),
            UI_SCALE,
            Some(&meta),
            200.0,
            260.0
        ),
        "入弹窗项应报变更"
    );
    assert_eq!(
        ui.active_popup.as_ref().unwrap().hover_idx,
        Some(1),
        "弹窗项悬停照旧"
    );
    assert_eq!(ui.hovered_header, None, "弹窗展开＝标题悬停 None");
    // 移到标题 0 中心（弹窗仍展开）：标题不悬停、弹窗项悬停退出（外→None）报变更。
    let (x, y) = center(hdr(0));
    assert!(
        handle_teamsetup_hover_xy(&mut ui, &slots, Some(TS_PX), UI_SCALE, Some(&meta), x, y),
        "弹窗外移应报项悬停退出变更"
    );
    assert_eq!(ui.hovered_header, None, "弹窗展开时标题不悬停");
    assert_eq!(ui.active_popup.as_ref().unwrap().hover_idx, None);
}

/// T6：容器矩形边界钉（悬停命中＝布局标题矩形闭区间；顶沿外＝离开）。
#[test]
fn t6_header_hover_rect_edges() {
    let strings = TeamSetupStrings::default();
    let meta = dota_meta();
    let slots = dota_slots();
    let layout = compute_teamsetup_layout_xy(TS_PX, UI_SCALE, &slots, Some(&meta), &strings);
    let h0 = layout.headers[0].rect_px;

    let mut ui = TeamSetupUiState::default();
    // 矩形四角含边界（point_in_rect 闭区间）；悬停态恒 Some(0)。
    for (x, y) in [
        (h0[0], h0[1]),
        (h0[2], h0[1]),
        (h0[0], h0[3]),
        (h0[2], h0[3]),
    ] {
        handle_teamsetup_hover_xy(&mut ui, &slots, Some(TS_PX), UI_SCALE, Some(&meta), x, y);
        assert_eq!(ui.hovered_header, Some(0), "角点 ({x},{y}) 应命中标题 0");
    }
    // 顶沿外 1px：离开→None 变更报真。
    assert!(
        handle_teamsetup_hover_xy(
            &mut ui,
            &slots,
            Some(TS_PX),
            UI_SCALE,
            Some(&meta),
            (h0[0] + h0[2]) * 0.5,
            h0[1] - 1.0
        ),
        "顶沿外应报离开变更"
    );
    assert_eq!(ui.hovered_header, None, "顶沿外＝离开");
}
