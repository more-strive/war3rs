//! menuflow 运行期单元测＋语料门集成测（2026-12-11 第三轮拆分班自根文件外移；`use super::*` 语义不变）。

use super::*;

#[test]
fn ui_scale_is_host_width_over_point_eight() {
    // E-0235 定标面勘误②：0.8 FDF 单位=宿主满宽 ⇒ 800/0.8=1000。
    assert!((UI_SCALE - 1000.0).abs() < f32::EPSILON);
}

#[test]
fn frame_composition_keeps_active_atlas_and_remaps_dialog_textures() {
    let atlas = "atlas://frizqt/page0";
    let art = "button.blp";
    let stale = (1, 1, vec![255, 255, 255, 0]);
    let active = (1, 1, vec![255, 255, 255, 128]);
    let backdrop = (1, 1, vec![0, 0, 0, 255]);
    let quad = |texture| crate::render::frameui::DrawQuad {
        dst: [0.0; 4],
        uv: [0.0; 4],
        uv_corners: None,
        texture,
        color: [1.0; 4],
        frame_alpha: 1.0,
        z: None,
    };
    let screen = DrawList {
        textures: vec![atlas.into()],
        quads: vec![quad(0)],
        ..Default::default()
    };
    let dialog = DrawList {
        textures: vec![art.into(), atlas.into()],
        texture_flags: vec![0x19, UI_TEXTURE_FLAGS_BASE],
        quads: vec![quad(0), quad(1)],
        ..Default::default()
    };
    let mut frame = FrameVisual::default();
    frame.append(&screen, &HashMap::from([(atlas.into(), active.clone())]));
    frame.append(
        &dialog,
        &HashMap::from([(art.into(), backdrop.clone()), (atlas.into(), stale)]),
    );
    assert_eq!(frame.list.textures, [atlas, art]);
    assert_eq!(frame.list.texture_flags, [UI_TEXTURE_FLAGS_BASE, 0x19]);
    assert_eq!(frame.list.texture_modes, [2, 0]);
    assert_eq!(frame.payloads, [active, backdrop]);
    assert_eq!(
        frame
            .list
            .quads
            .iter()
            .map(|q| q.texture)
            .collect::<Vec<_>>(),
        [0, 1, 0],
    );
}

/// LMCREATE-W K5：合成纯色载体 [`crate::render::SOLID_WHITE_TEX_KEY`] 的逐纹理档＝
/// [`crate::render::frameui::SOLID_FILL_BLEND_MODE`]（载体所承载的是 ARGB 半透色
/// 〔E-0317④ `0x990000ff`／E-0315⑤ `0xaa000000`〕，半透明度在顶点色上——载荷不透明位
/// 不表达其混合语义）；不透明载荷→0、含 α 载荷→2 的既有承载不变；同一载体二次并入
/// 沿用首见档（不重复入表）。
#[test]
fn frame_composition_solid_fill_carrier_uses_fill_blend_mode() {
    let quad = |texture| crate::render::frameui::DrawQuad {
        dst: [0.0; 4],
        uv: [0.0; 4],
        uv_corners: None,
        texture,
        color: [0.0, 0.0, 1.0, 0.6],
        frame_alpha: 1.0,
        z: None,
    };
    let solid = crate::render::SOLID_WHITE_TEX_KEY;
    let fill_mode = crate::render::frameui::SOLID_FILL_BLEND_MODE;
    // 哨兵不占用原版 AlphaMode 枚举域（E-0085②/E-0100⑤：0..5）。
    assert!(fill_mode > 5);
    let list = DrawList {
        textures: vec![solid.into(), "art.blp".into(), "alpha.blp".into()],
        quads: vec![quad(0), quad(1), quad(2)],
        ..Default::default()
    };
    let cache = HashMap::from([
        (solid.to_string(), (1, 1, vec![255, 255, 255, 255])),
        ("art.blp".to_string(), (1, 1, vec![0, 0, 0, 255])),
        ("alpha.blp".to_string(), (1, 1, vec![255, 255, 255, 128])),
    ]);
    let mut frame = FrameVisual::default();
    frame.append(&list, &cache);
    assert_eq!(frame.list.textures, [solid, "art.blp", "alpha.blp"]);
    assert_eq!(frame.list.texture_modes, [fill_mode, 0, 2]);

    let again = DrawList {
        textures: vec![solid.into()],
        quads: vec![quad(0)],
        ..Default::default()
    };
    frame.append(&again, &cache);
    assert_eq!(frame.list.textures.len(), 3, "载体不重复入表");
    assert_eq!(frame.list.texture_modes, [fill_mode, 0, 2]);
    assert_eq!(
        frame
            .list
            .quads
            .iter()
            .map(|q| q.texture)
            .collect::<Vec<_>>(),
        [0, 1, 2, 0]
    );
}
// ── 屏 4 ProfilePanel 石台/编辑框背板（2026-12-08 SP4-LEFTPANEL-W 消费刀）──
// E-0315 C1 求解器面消费验收：refresh 帧走查带自适应叠层后 StandardTitleTextTemplate
// 族锚链可解——War3xLocal.mpq SinglePlayerMenu.fdf ProfilePanel 三枚
// StandardMenuSmallButtonBaseBackdrop（BackdropBackground=GlueScreen-Button1-SmallBorder.blp，
// Add/Delete/Select；BackdropMirrored 沿守）与编辑框 StandardEditBoxBackdrop
// （bnet-inputbox-back）quad 在列。几何期待=屏 4 布局真测动态求取（不自抄坐标）。
const SP4_TEST_CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn sp4_rect_near(a: [f32; 4], b: [f32; 4]) -> bool {
    (0..4).all(|i| (a[i] - b[i]).abs() <= 1.0)
}

#[test]
fn sp4_profile_panel_backdrops_walk_with_adaptive_overlay() {
    if !std::path::Path::new(SP4_TEST_CORPUS)
        .join("War3.mpq")
        .is_file()
    {
        println!("SKIP sp4_profile_panel: corpus missing");
        return;
    }
    let cfg = crate::menuflow::MenuConfig {
        datadir: Some(SP4_TEST_CORPUS.to_string()),
        prefs_store: crate::menuflow::PrefsStoreKind::Memory,
        boot_screen: Some(2),
        ..Default::default()
    };
    let mut m = crate::menuflow::assemble::assemble(&cfg).expect("assemble");
    assert_eq!(m.rt.mgr.current, Some(2));
    // 屏 2 点 SinglePlayerButton 走真实入场（delayed-main-0x250 延迟切换经泵）。
    let slot2 = m.slots[2].as_ref().expect("screen 2 slot");
    let rects2 = crate::render::frameui::layout_px_rects(
        &m.rt.mgr.arena,
        &slot2.tree,
        slot2.root,
        m.host,
        1000.0,
    );
    let (cx, cy) = rects2
        .iter()
        .rev()
        .find(|(fid, _)| {
            m.rt.mgr.arena.body(*fid).fdf_name.as_deref() == Some("SinglePlayerButton")
        })
        .map(|(_, r)| (((r[0] + r[2]) * 0.5) as i32, ((r[1] + r[3]) * 0.5) as i32))
        .expect("SinglePlayerButton rect");
    crate::menuflow::mouse::feed_button(
        &mut m,
        crate::game_input::source::InputOrigin::Host,
        1,
        true,
        cx,
        cy,
    );
    crate::menuflow::mouse::feed_button(
        &mut m,
        crate::game_input::source::InputOrigin::Host,
        1,
        false,
        cx,
        cy,
    );
    for step in 0..80u32 {
        if m.rt.mgr.current == Some(4) {
            break;
        }
        m.pump_case_timers(0.25 * (step as f64 + 1.0));
    }
    assert_eq!(m.rt.mgr.current, Some(4), "should enter screen 4");
    m.refresh();
    let slot = m.slots[4].as_ref().expect("screen 4 slot");

    // 动态布局真测（同一求解器面）取四件承载矩形。
    let wrects = crate::render::frameui::layout_px_rects_with_widgets(
        &m.rt.mgr.arena,
        &slot.tree,
        slot.root,
        m.host,
        1000.0,
        &crate::render::frameui::WidgetRenderOverlay {
            enable_adaptive_text: true,
            ..Default::default()
        },
    );
    let rect_of = |name: &str| {
        wrects
            .iter()
            .rev()
            .find(|(fid, _)| m.rt.mgr.arena.body(*fid).fdf_name.as_deref() == Some(name))
            .map(|(_, r)| *r)
    };
    let del = rect_of("DeleteProfileBackdrop").expect("DeleteProfileBackdrop rect");
    let add = rect_of("AddProfileBackdrop").expect("AddProfileBackdrop rect");
    let sel = rect_of("SelectProfileBackdrop").expect("SelectProfileBackdrop rect");
    let edit = rect_of("NewProfileEditBox").expect("NewProfileEditBox rect");

    // 石台背景 quad＝dst 对位（模板无 Insets ⇒ 背景片=帧全矩形）＋贴图=SmallBorder。
    let small = "UI\\Widgets\\Glues\\GlueScreen-Button1-SmallBorder.blp";
    let small_idx = slot
        .list
        .textures
        .iter()
        .position(|t| t == small)
        .expect("SmallBorder texture in list") as u32;
    for (name, rect) in [
        ("DeleteProfileBackdrop", del),
        ("AddProfileBackdrop", add),
        ("SelectProfileBackdrop", sel),
    ] {
        assert!(
            slot.list
                .quads
                .iter()
                .any(|q| { q.texture == small_idx && sp4_rect_near(q.dst, rect) }),
            "{name} 石台背景 quad 缺失（dst 期待 {rect:?}）；textures={:?}",
            slot.list.textures
        );
    }
    // 编辑框背板 quad＝bnet-inputbox-back 且与编辑框矩形相交。
    let input = "UI\\Widgets\\BattleNet\\bnet-inputbox-back.blp";
    let input_idx = slot
        .list
        .textures
        .iter()
        .position(|t| t == input)
        .expect("bnet-inputbox-back texture in list") as u32;
    assert!(
        slot.list.quads.iter().any(|q| {
            q.texture == input_idx
                && q.dst[0] < edit[2]
                && q.dst[2] > edit[0]
                && q.dst[1] < edit[3]
                && q.dst[3] > edit[1]
        }),
        "编辑框背板 quad 缺失（编辑框矩形 {edit:?}）"
    );
}

// ── 屏 4 档案板交互（2026-12-08 R127 PROFILE-BOARD-W 消费刀）──
// 契约：E-0122 事实④／E-0273 事实⑤（Add `FUN_6f2c7060`、Delete `FUN_6f2cdf80` 两体
// 逐支）＋E-0166 事实②（槽 55 编辑框初始化三站＋`SetMaxChars(0xf)`＋`SetText("")`）＋
// E-0315 事实⑤（`CEditBox` 槽 20/21 字符与编辑键）＋E-0334 事实②（`+0x254` 字号 0.015）。
// 驱动一律真实点击（`mouse::feed_button` 按下→抬起），不直调体函数。

fn sp4_corpus_ready() -> bool {
    std::path::Path::new(SP4_TEST_CORPUS)
        .join("War3.mpq")
        .is_file()
}

fn sp4_assemble_boot2() -> MenuRuntime {
    let cfg = crate::menuflow::MenuConfig {
        datadir: Some(SP4_TEST_CORPUS.to_string()),
        prefs_store: crate::menuflow::PrefsStoreKind::Memory,
        boot_screen: Some(2),
        ..Default::default()
    };
    crate::menuflow::assemble::assemble(&cfg).expect("assemble")
}

/// 屏 2 点 `SinglePlayerButton` 走真实入场（延迟切换经泵）。
fn sp4_enter(m: &mut MenuRuntime) {
    let slot2 = m.slots[2].as_ref().expect("screen 2 slot");
    let rects2 = crate::render::frameui::layout_px_rects(
        &m.rt.mgr.arena,
        &slot2.tree,
        slot2.root,
        m.host,
        1000.0,
    );
    let (cx, cy) = rects2
        .iter()
        .rev()
        .find(|(fid, _)| {
            m.rt.mgr.arena.body(*fid).fdf_name.as_deref() == Some("SinglePlayerButton")
        })
        .map(|(_, r)| (((r[0] + r[2]) * 0.5) as i32, ((r[1] + r[3]) * 0.5) as i32))
        .expect("SinglePlayerButton rect");
    sp4_click(m, cx as f32, cy as f32);
    for step in 0..80u32 {
        if m.rt.mgr.current == Some(4) {
            break;
        }
        m.pump_case_timers(0.25 * (step as f64 + 1.0));
    }
    assert_eq!(m.rt.mgr.current, Some(4), "should enter screen 4");
    m.refresh();
}

fn sp4_click(m: &mut MenuRuntime, x: f32, y: f32) {
    crate::menuflow::mouse::feed_button(
        m,
        crate::game_input::source::InputOrigin::Host,
        1,
        true,
        x as i32,
        y as i32,
    );
    crate::menuflow::mouse::feed_button(
        m,
        crate::game_input::source::InputOrigin::Host,
        1,
        false,
        x as i32,
        y as i32,
    );
}

/// 屏 4 布局矩形（自适应文字叠层＝refresh／命中测试同一求解面）。
fn sp4_rects(m: &MenuRuntime) -> Vec<(crate::fdf::cframe::FrameId, [f32; 4])> {
    let slot = m.slots[4].as_ref().expect("screen 4 slot");
    #[cfg(feature = "fontraster")]
    let ov = crate::render::WidgetRenderOverlay::adaptive(
        m.text_measurer.as_ref().map(|mm| mm.handle().0),
    );
    #[cfg(not(feature = "fontraster"))]
    let ov = crate::render::WidgetRenderOverlay::adaptive(None);
    crate::render::frameui::layout_px_rects_with_widgets(
        &m.rt.mgr.arena,
        &slot.tree,
        slot.root,
        m.host,
        m.ui_scale(),
        &ov,
    )
}

fn sp4_rect(m: &MenuRuntime, name: &str) -> Option<[f32; 4]> {
    sp4_rects(m)
        .iter()
        .rev()
        .find(|(fid, _)| m.rt.mgr.arena.body(*fid).fdf_name.as_deref() == Some(name))
        .map(|(_, r)| *r)
}

/// 点帧中心（帧缺席＝`false`）。
fn sp4_click_frame(m: &mut MenuRuntime, name: &str) -> bool {
    let Some(r) = sp4_rect(m, name) else {
        return false;
    };
    let (cx, cy) = ((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5);
    sp4_click(m, cx, cy);
    true
}

fn sp4_text(m: &MenuRuntime) -> String {
    m.sp_profile
        .as_ref()
        .map(|pb| pb.edit.text.clone())
        .unwrap_or_default()
}

#[test]
fn sp4_profile_board_editbox_add_delete_and_screen_guard() {
    if !sp4_corpus_ready() {
        println!("SKIP sp4_profile_board: corpus missing");
        return;
    }
    use crate::glue::cases::{PROFILE_ADD_POPUP, PROFILE_DELETE_POPUP};
    use crate::glue::evtrt::ActionEvent;
    use crate::menuflow::sp_profile::ProfileBoardOutcome;

    let mut m = sp4_assemble_boot2();
    assert_eq!(m.rt.mgr.current, Some(2));

    // ① 屏号守卫：非屏 4 的字符/编辑键零消费，两体不落档。
    assert!(!m.feed_profile_char('A'), "非屏 4 字符零消费");
    assert!(!m.feed_profile_key(0x202), "非屏 4 编辑键零消费");
    let pb = m.sp_profile.as_ref().expect("sp_profile assembled");
    assert!(pb.last_outcome.is_none(), "屏号守卫：未进入屏 4 不派发");
    assert_eq!(pb.edit.text, "", "屏 2 期间编辑框零写入");

    sp4_enter(&mut m);

    // ② 槽 55 初始化（E-0166 事实② 原始汇编三站）：15 字上限／空串／未聚焦。
    {
        let pb = m.sp_profile.as_ref().expect("sp_profile");
        assert_eq!(pb.edit.max_chars, 0xf, "FUN_6f0b05f0(0xf)");
        assert_eq!(pb.edit.text, "", "FUN_6f0b0450(&DAT_6f950d90,1)");
        assert_eq!(pb.edit.cursor, 0);
        assert!(!pb.edit.focused, "初始无焦点（未决⑦）");
        assert_eq!(pb.field_204, 0, "[editbox+0x204]=0 写站");
        assert_eq!(pb.edit.border_size, 0.009, "EditBorderSize 0.009");
        assert_eq!(pb.edit.text_height, 0.015, "NewProfileEditBoxText 0.015");
        assert_eq!(pb.add_button_enable_write, None, "尚未写使能实参");
    }

    // ③ 真实点击编辑框中心 → 获焦＋光标帧显（E-0315 事实⑤ 焦点面）。
    assert!(sp4_click_frame(&mut m, "NewProfileEditBox"), "编辑框帧在场");
    {
        let pb = m.sp_profile.as_ref().unwrap();
        assert!(pb.edit.focused, "框内按下＝获焦");
        assert!(pb.edit.caret_visible, "聚焦即光标帧显");
    }

    // ④ 文本输入与 15 字节上限（槽 20 `len+utf8<=max_chars` 字节门）。
    for ch in "Hero".chars() {
        assert!(m.feed_profile_char(ch), "{ch} 应被接收");
    }
    assert_eq!(sp4_text(&m), "Hero");
    for _ in 0..11 {
        assert!(m.feed_profile_char('x'), "补到 15 字节");
    }
    assert_eq!(sp4_text(&m).len(), 0xf);
    assert!(!m.feed_profile_char('y'), "第 16 字节拒收");
    assert_eq!(sp4_text(&m).len(), 0xf, "拒收不改变正文");
    for _ in 0..11 {
        assert!(m.feed_profile_key(0x202), "退格（槽 21 0x202）");
    }
    assert_eq!(sp4_text(&m), "Hero", "回到 4 字节新名");

    // ⑤ Add：新名 → 建档支（`FUN_6f209e60`→`FUN_6f229930(name,0)`→
    // `FUN_6f2de470`→`(+0x10c)(0)`→批站→`FUN_6f2ec6b0(1,1)`）。落盘基目录
    // 覆写临时目录（testdata 只读；`FUN_6f153f60` 推导链沿留＝显式字段）。
    let temp_root = std::env::temp_dir().join(format!("war3-sp4rt-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp_root);
    // Save\ 预建（引擎环境不变量＝存档目录恒在；FUN_6f20a6b0 体沿留＝
    // 单层建目录）。
    std::fs::create_dir_all(temp_root.join("Save")).expect("temp Save root");
    let temp_root_str = format!("{}\\", temp_root.display());
    m.sp_profile.as_mut().unwrap().install_root = Some(temp_root_str.clone());
    m.sp_profile.as_mut().unwrap().store.rows = [crate::glue::profile_store::ProfileRow {
        name: "Other".to_string(),
        full_path: String::new(),
        dir_path: String::new(),
    }]
    .into();
    assert!(sp4_click_frame(&mut m, "AddProfileButton"), "Add 钮帧在场");
    {
        let pb = m.sp_profile.as_ref().unwrap();
        assert_eq!(
            pb.last_outcome,
            Some(ProfileBoardOutcome::AddAccepted {
                name: "Hero".to_string(),
                button_enable_write: 0,
                mode_notify: (1, 1),
            }),
            "Add case 7 建档支实参"
        );
        assert_eq!(pb.last_mode_notify, Some((1, 1)));
        assert_eq!(
            pb.add_button_enable_write,
            Some(0),
            "`vt+0x10c(0)` 实参原样承载（0 的语义未证，未决⑥）"
        );
        // 建档支产物：journal＝Profile1 落盘成功；选当前＋行生成＋批站实参
        // （SP4ROWS-EV 事实⑧⑪⑬；期望值自证据链序非实现输出）。
        match pb.last_add_disk.as_ref().expect("disk journal") {
            crate::glue::profile_store::AddDiskJournal::Created { dir_name, write_ok } => {
                assert_eq!(dir_name, "Profile1", "首个空位（1..=99999）");
                assert!(write_ok);
            }
            other => panic!("unexpected disk journal {other:?}"),
        }
        assert_eq!(
            pb.store.current_row().map(|r| r.name.as_str()),
            Some("Hero"),
            "FUN_6f229930(name,0) 选当前"
        );
        assert_eq!(
            pb.rows,
            ["Other".to_string(), "Hero".to_string()],
            "FUN_6f2de470 行生成（追加在册行尾）"
        );
        assert_eq!(pb.profile_name_text, "Hero");
        assert_eq!(pb.selected, Some(1));
        assert_eq!(pb.last_batch_focus_arg, Some(1), "批站实参＝行数>0");
        assert!(
            temp_root.join("Save\\Profile1\\Campaigns.w3p").is_file(),
            "w3p 落盘于临时根"
        );
    }
    // 事件面：case 7 经槽 55 事件表真实分派（`0x40090064` → Dispatched）。
    assert!(
        m.rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::Dispatched {
                screen: 4,
                case: 0x07
            }
        )),
        "Add 点击应分派出 case 7"
    );

    // ⑥ Add：已存在名 → 体全落空（无弹窗、无建档、无通知）。
    {
        let pb = m.sp_profile.as_mut().unwrap();
        pb.store.append_row(crate::glue::profile_store::ProfileRow {
            name: "Hero".to_string(),
            full_path: String::new(),
            dir_path: String::new(),
        });
        pb.add_button_enable_write = None; // 使能实参未落命中门（未决⑥）
        pb.last_mode_notify = None;
        pb.last_add_disk = None;
    }
    m.rt.log.clear();
    assert!(sp4_click_frame(&mut m, "AddProfileButton"));
    {
        let pb = m.sp_profile.as_ref().unwrap();
        assert_eq!(
            pb.last_outcome,
            Some(ProfileBoardOutcome::AddNameExists {
                name: "Hero".to_string()
            })
        );
        assert!(pb.last_mode_notify.is_none(), "已存在支不写模式通知");
        assert_eq!(pb.add_button_enable_write, None, "已存在支不写使能");
    }

    // ⑦ Delete：空选中 → 体全落空（`FUN_6f291d50()==0`）。
    m.sp_profile.as_mut().unwrap().selected = None;
    assert!(
        sp4_click_frame(&mut m, "DeleteProfileButton"),
        "Delete 钮帧在场"
    );
    assert_eq!(
        m.sp_profile.as_ref().unwrap().last_outcome,
        Some(ProfileBoardOutcome::DeleteNoSelection)
    );
    assert!(
        m.rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::Dispatched {
                screen: 4,
                case: 0x08
            }
        )),
        "Delete 点击应分派出 case 8"
    );

    // ⑧ Delete：有选中 → 确认请求（取串 0x200＋`Ordinal_578(...,row+8)`＋
    //   `FUN_6f29e8f0(0xe,this,2,4,1)`；`text=None`＝模板键未取证）。
    m.sp_profile.as_mut().unwrap().selected = Some(1);
    assert!(sp4_click_frame(&mut m, "DeleteProfileButton"));
    match m.sp_profile.as_ref().unwrap().last_outcome.clone() {
        Some(ProfileBoardOutcome::DeleteConfirm {
            name,
            popup,
            string_buffer,
            text,
        }) => {
            assert_eq!(name, "Hero", "行名取自选中档（`row+8`）");
            assert_eq!(popup.kind, 0xe, "弹窗 kind=0xe");
            assert_eq!(popup.mode, 2, "p3=2＝question 模板");
            assert_eq!(popup.p4, 4);
            assert_eq!(popup.p5, 1);
            assert_eq!(string_buffer, 0x200);
            assert_eq!(popup, PROFILE_DELETE_POPUP);
            assert!(text.is_none(), "本地化模板键未取证（未决④）");
        }
        other => panic!("unexpected delete outcome {other:?}"),
    }

    // ⑨ Add：空名 → `Ordinal_506(name)==0` 支（取串 0x200＋`FUN_6f29e8f0(0x1c,this,0,4,1)`）。
    assert!(sp4_click_frame(&mut m, "NewProfileEditBox"));
    for _ in 0..4 {
        assert!(m.feed_profile_key(0x202), "清空 4 字节正文");
    }
    assert_eq!(sp4_text(&m), "");
    assert!(sp4_click_frame(&mut m, "AddProfileButton"));
    match m.sp_profile.as_ref().unwrap().last_outcome.clone() {
        Some(ProfileBoardOutcome::AddNameEmpty {
            popup,
            string_buffer,
        }) => {
            assert_eq!(popup, PROFILE_ADD_POPUP);
            assert_eq!(popup.kind, 0x1c);
            assert_eq!(popup.mode, 0, "p3=0＝message 模板");
            assert_eq!(popup.p4, 4);
            assert_eq!(popup.p5, 1);
            assert_eq!(string_buffer, 0x200);
        }
        other => panic!("unexpected empty-name outcome {other:?}"),
    }

    // ⑩ 编辑框失焦后字符零消费（`CEditBox` 未聚焦面）。
    m.sp_profile.as_mut().unwrap().edit.set_focused(false);
    assert!(!m.feed_profile_char('Z'), "失焦不接收字符");
    assert_eq!(sp4_text(&m), "");
}
