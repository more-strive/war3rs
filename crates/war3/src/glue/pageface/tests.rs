use super::*;

/// 闭合：页集==支持域 16 屏全等（与 screenmgr 支持门同一域）。
#[test]
fn pages_match_supported_domain() {
    let mut want: Vec<u8> = crate::glue::screenmgr::SUPPORTED_SCREENS.to_vec();
    want.sort_unstable();
    let mut got: Vec<u8> = PAGES.iter().map(|p| p.screen).collect();
    got.sort_unstable();
    assert_eq!(got, want, "pageface 页集与 SUPPORTED_SCREENS 全等");
}

/// 全页 hit_area 恒 Pending（鼠标命中面全页共性空洞——无页冒充闭合）。
#[test]
fn hit_area_pending_everywhere() {
    for p in PAGES.iter() {
        assert!(
            matches!(p.hit_area, FaceState::Pending { .. }),
            "屏 {} hit_area 必须 Pending（E-0101 未决⑥）",
            p.screen
        );
    }
}

/// 派生面单一源：fdf/class 与 builders/vtables 表一致。
#[test]
fn derived_names_single_source() {
    for p in PAGES.iter() {
        assert!(!p.fdf().is_empty(), "屏 {} fdf 名非空", p.screen);
        assert!(!p.class().is_empty(), "屏 {} 类名非空", p.screen);
    }
    assert_eq!(PAGES[0].fdf(), "Title");
    assert_eq!(PAGES[2].fdf(), "MainMenuFrame");
}

/// FDF 通道屏资源面恒闭合；Title 恒纯代码屏（两形态不混）。
#[test]
fn resource_face_shapes() {
    for p in PAGES.iter() {
        let closed = matches!(p.resource, FaceState::Closed { .. });
        assert!(closed, "屏 {} 资源面必须 Closed 或显式另型", p.screen);
    }
    // Title 纯代码屏：资源面 surface 不指向 FDF 通道。
    let surface = match PAGES[0].resource {
        FaceState::Closed { surface, .. } => surface,
        _ => panic!("Title 资源面闭合"),
    };
    assert!(surface.contains("纯代码屏"), "Title 资源面=纯代码屏口径");
}

/// 纵向三面表与八面表同屏集同序（两表单一源，缺一屏即红）。
#[test]
fn flow_faces_match_pages() {
    let eight: Vec<u8> = PAGES.iter().map(|p| p.screen).collect();
    let three: Vec<u8> = FLOW_FACES.iter().map(|f| f.screen).collect();
    assert_eq!(three, eight, "FLOW_FACES 与 PAGES 同屏同序");
    for p in PAGES.iter() {
        assert_eq!(p.flow().screen, p.screen);
    }
}

/// 11 面视图逐面有登记；命中面仍恒 Pending（鼠标解析链缺口不外溢）。
#[test]
fn eleven_face_view_complete() {
    for p in PAGES.iter() {
        let faces = p.faces();
        assert_eq!(faces.len(), 11);
        for (name, state) in faces {
            match state {
                FaceState::Pending { blocker, hole } => {
                    assert!(
                        !blocker.is_empty() && !hole.is_empty(),
                        "{name} 空洞须有因有据"
                    );
                }
                FaceState::Closed { surface, evidence } => {
                    assert!(
                        !surface.is_empty() && !evidence.is_empty(),
                        "{name} 闭合须有面有据"
                    );
                }
                FaceState::Unsupported { reason } => {
                    assert!(!reason.is_empty(), "{name} 不支持须有理由");
                }
            }
        }
    }
}

/// 任务七页（Title/Loading/MainMenu/SinglePlayer/LMJoin/LMCreate/Options）
/// 的按钮与状态机面必须闭合——「实现过的页」不允许以 Pending 冒充。
#[test]
fn task_pages_button_and_state_faces_closed() {
    for screen in [0u8, 1, 2, 3, 4, 8, 9] {
        let p = page(screen).unwrap_or_else(|| panic!("屏 {screen} 页登记"));
        let f = p.flow();
        assert!(
            matches!(f.buttons, FaceState::Closed { .. }),
            "屏 {screen} 按钮面必须闭合"
        );
        assert!(
            matches!(f.state_machine, FaceState::Closed { .. }),
            "屏 {screen} 状态机面必须闭合"
        );
        assert!(
            !matches!(f.return_path, FaceState::Pending { .. }),
            "屏 {screen} 返回面不得留空洞（闭合或显式 Unsupported）"
        );
    }
}
