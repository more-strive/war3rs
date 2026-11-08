//! R3 单位 3D 模型供给的真档探针测（`watch --models` 宿主半边）。
//!
//! 真安装/真图缺席即跳过（`watch_art.rs`/`art.rs` 级联测试同款纪律）。
//! 锁三件事：kind 档种子成规模、惰性探针两队真出模型、查无 rawcode
//! 如实 None（记缺不重试的语义在窗口侧，这里只锁供给的诚实性）。

use std::path::Path;

#[test]
fn supply_seeds_and_probe_from_real_install() {
    let game = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    let map = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x");
    if !game.is_dir() || !map.is_file() {
        eprintln!("跳过：缺少 {} 或 {}", game.display(), map.display());
        return;
    }
    let s = w3cli::watch_models::supply(&game, &map, b'A').expect("供给装配");

    // kind 档种子：四 kind × 两队（个别档缺也不至于全军覆没）
    assert!(
        s.seeds.len() >= 6,
        "kind 档种子应至少 6 档（理想 8 = 4 kind × 2 队），实际 {}",
        s.seeds.len()
    );

    // 惰性探针：真 rawcode（hfoo 步兵）两队各出一档，序列与贴图非空
    let hfoo = u32::from_be_bytes(*b"hfoo");
    for team in [0u8, 1u8] {
        let (mdx, textures) = (s.probe)(hfoo, team).expect("hfoo 模型装载");
        assert!(!mdx.sequences.is_empty(), "hfoo 应有序列表");
        assert!(
            textures.iter().any(|t| t.is_some()),
            "hfoo 至少一张贴图可解"
        );
    }

    // 查无 rawcode：如实 None
    assert!((s.probe)(u32::from_be_bytes(*b"ZZZZ"), 0).is_none());
    // 单位圆影随供给装载（缺图降级为无影，真安装应恒在场）
    assert!(s.shadow.is_some(), "Shadow.blp 应可解");
    // 影宽探针（ADR-0015 逐单位影真值）：hfoo=140（世界单位）在册，
    // 查无 rawcode 如实 None——消费侧 impostor 键的真数据通道
    let shadow_w = s.shadow_w.as_ref().expect("影宽探针应随供给装配");
    assert_eq!(shadow_w(hfoo), Some(140.0), "hfoo 影宽真值（shadowW）");
    assert_eq!(
        shadow_w(u32::from_be_bytes(*b"ZZZZ")),
        None,
        "查无如实 None"
    );
    // 选择圈半径探针（collision×scale 真值）：hfoo=31/kni=44.8（32×1.4），
    // 建筑族（htow 176×6.3 公式存疑 #1b）让位回退如实 None
    let sel_r = s.selection_r.as_ref().expect("选择圈探针应随供给装配");
    assert_eq!(sel_r(hfoo), Some(31.0), "hfoo 选择圈真径");
    assert_eq!(
        sel_r(u32::from_be_bytes(*b"hkni")),
        Some(44.8),
        "hkni 32×1.4"
    );
    assert_eq!(
        sel_r(u32::from_be_bytes(*b"htow")),
        None,
        "建筑族让位（#1b 公式存疑）"
    );
    // 事件特效对（278）：两档真模型可解、序列非空（一次性时轴），
    // 且命中特效帧桶画布真出像素（粒子链在窗口外也锁得住）
    for (name, fx) in [("命中", &s.fx.hit), ("死亡", &s.fx.death)] {
        let (mdx, textures) = fx.as_ref().unwrap_or_else(|| panic!("{name} 特效应装载"));
        assert!(!mdx.sequences.is_empty(), "{name} 特效应有序列");
        assert!(textures.iter().any(|t| t.is_some()), "{name} 特效应有贴图");
    }
    let (mdx, textures) = s.fx.hit.as_ref().unwrap();
    let key = w3render::scene::model::impostor::ImpostorKey {
        model: w3render::scene::model::impostor::ModelRef::Fx(
            w3render::scene::model::impostor::FxKind::Hit,
        ),
        act: 0,
        frame: Some(3),
        yaw_bucket: 0,
        shadow_w: 0,
    };
    let im = w3render::scene::model::impostor::render(&key, mdx, textures, None);
    let opaque = im
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|p| p[3] > 40)
        .count();
    assert!(opaque > 200, "命中特效第 3 桶应出粒子像素，实际 {opaque}");
}

/// impostor 画布的透明背景账目：模型外的画布区必须 a=0（窗口精灵靠它
/// 透出地形），模型区应有不透明像素——黑底板类回归的 headless 钉子
#[test]
fn impostor_canvas_background_is_transparent() {
    let game = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    let map = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/DotA v6.83d.w3x");
    if !game.is_dir() || !map.is_file() {
        eprintln!("跳过：缺少 {} 或 {}", game.display(), map.display());
        return;
    }
    use w3render::scene::model::impostor::{self, ImpostorKey, ModelRef};
    let s = w3cli::watch_models::supply(&game, &map, b'A').expect("供给装配");
    let (mdx, textures) = (s.probe)(u32::from_be_bytes(*b"hfoo"), 0).expect("hfoo 模型");
    let key = ImpostorKey {
        model: ModelRef::Typed(u32::from_be_bytes(*b"hfoo"), 0),
        act: impostor::act_index(w3render::scene::model::Act::Stand),
        frame: None,
        yaw_bucket: 0,
        shadow_w: 0,
    };
    let im = impostor::render(&key, &mdx, &textures, None);
    assert_eq!(
        im.rgba.len(),
        (impostor::CANVAS_W * impostor::CANVAS_H * 4) as usize
    );
    let (mut transparent, mut opaque) = (0usize, 0usize);
    for px in im.rgba.as_chunks::<4>().0 {
        if px[3] == 0 {
            transparent += 1;
        } else if px[3] == 255 {
            opaque += 1;
        }
    }
    let total = (impostor::CANVAS_W * impostor::CANVAS_H) as usize;
    // 模型居中取景：透明背景应占多数（模型不是满幅方块）
    assert!(
        transparent * 100 / total > 40,
        "透明背景应过半，实际 {transparent}/{total}"
    );
    assert!(opaque > 0, "模型区应有不透明像素");
}
