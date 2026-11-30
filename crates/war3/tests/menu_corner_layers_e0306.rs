//! E-0306 胶合层面板模型的文件域事实锁（2026-11-30 菜单台账第 74 节取证窗；纯测试，零行为码）。
//!
//! 对象：主菜单左右两块面板 artwork＝`GlueSpriteLayerTopLeft/TopRight` 的内容模型
//! `TopLeftPanel-Expansion.mdx`（War3x.mpq）／`TopRightPanel-Expansion.mdx`（War3Patch.mpq）。
//! 事实（`docs/evidence/e0306.md`）：
//! - 两模型多屏共用：62 条序列按屏命名（`MainMenu Birth/Stand/Death`、`Options …`、
//!   `SinglePlayer …`…），每屏只显示自己那组几何集；
//! - 可见性按区间内采样规则（E-0302 事实⑦：只取当前序列闭区间内的 KGAO 键，无键取静态
//!   alpha）：`Death`（SEQS[0]）下 TopRight 仅 11 件；`MainMenu *` 下多出 G[02]–G[06]、G[08]
//!   （按钮列那块带挂链的面板）；
//! - 模型坐标域＝UI 域 0.8×0.6（右缘条 x 止于 0.800、通高条 y 恰 0.600）；
//! - 主菜单面板件绑定姿态在屏上方之外（y_min > 0.6），靠序列内骨骼位移滑入。
//!
//! 语料门：`testdata/WarcraftIIIFrozenThrone` 缺失＝skip-with-reason。

mod common;

use std::collections::HashMap;

use war3::model::MdlxModel;
use war3::mpq::{crypt::CryptTable, Archive};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn load(archive: &str, path: &str) -> Option<(Vec<u8>, MdlxModel)> {
    let p = std::path::Path::new(INSTALL).join(archive);
    let Ok(mut arc) = Archive::open(&p) else {
        println!("SKIP menu_corner_layers_e0306: corpus missing ({INSTALL})");
        return None;
    };
    let crypt = CryptTable::new();
    let bytes = arc.read_file(&crypt, path.as_bytes()).expect("read");
    let model = war3::model::parse(&bytes).expect("parse");
    Some((bytes, model))
}

fn hex16(bytes: &[u8]) -> String {
    common::sha256(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// 区间内采样可见性：无几何集动画＝恒可见；闭区间内无键＝静态 alpha；否则取区间中点处键值
/// （首个键晚于中点时取首键）。
fn visible(model: &MdlxModel, seq: usize) -> Vec<usize> {
    let s = &model.sequences[seq];
    let (a, b) = (s.interval.0, s.interval.1);
    let mid = (a + b) / 2;
    let ga: HashMap<u32, &war3::model::GeosetAnimation> = model
        .geoset_animations
        .iter()
        .map(|g| (g.geoset_id, g))
        .collect();
    (0..model.geosets.len())
        .filter(|&i| match ga.get(&(i as u32)) {
            None => true,
            Some(g) => match &g.alpha_track {
                None => g.alpha > 0.0,
                Some(t) => {
                    let inside: Vec<(u32, f32)> = t
                        .frames
                        .iter()
                        .filter(|f| a <= f.time && f.time <= b)
                        .map(|f| (f.time, f.values[0]))
                        .collect();
                    if inside.is_empty() {
                        g.alpha > 0.0
                    } else {
                        let v = inside
                            .iter()
                            .rev()
                            .find(|(t, _)| *t <= mid)
                            .or(inside.first())
                            .map(|(_, v)| *v)
                            .unwrap_or(0.0);
                        v > 0.0
                    }
                }
            },
        })
        .collect()
}

fn bounds(g: &war3::model::Geoset) -> ([f32; 3], [f32; 3]) {
    let mut mn = [f32::MAX; 3];
    let mut mx = [f32::MIN; 3];
    for p in &g.positions {
        for k in 0..3 {
            mn[k] = mn[k].min(p[k]);
            mx[k] = mx[k].max(p[k]);
        }
    }
    (mn, mx)
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

const RIGHT: &str = "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx";
const LEFT: &str = "UI\\Glues\\SpriteLayers\\Expansion\\TopLeftPanel-Expansion.mdx";

/// 两模型的序列表同构（62 条；SEQS[0]＝Death [0,667] 非循环；MainMenu Birth/Stand/Death）。
#[test]
fn sequence_tables_are_screen_named() {
    let (Some((rb, right)), Some((lb, left))) =
        (load("War3Patch.mpq", RIGHT), load("War3x.mpq", LEFT))
    else {
        return;
    };
    assert!(
        hex16(&rb).starts_with("cc779477"),
        "TopRight 身份前缀 cc779477"
    );
    assert!(
        hex16(&rb).ends_with("44fa6"),
        "TopRight 身份尾 44fa6（E-0304 增补六 事实㊵）"
    );
    assert!(
        hex16(&lb).starts_with("b028fb84") && hex16(&lb).ends_with("2f0e4"),
        "TopLeft 身份 b028fb84…2f0e4"
    );
    for m in [&right, &left] {
        assert_eq!(m.sequences.len(), 62);
        for (i, (name, iv)) in [
            (0usize, ("Death", (0u32, 667u32))),
            (1, ("Stand Alternate", (833, 1167))),
            (2, ("Birth", (1333, 2000))),
            (3, ("Stand", (2167, 2333))),
            (4, ("MainMenu Birth", (2500, 3500))),
            (5, ("MainMenu Stand", (3667, 4667))),
            (6, ("MainMenu Death", (4833, 5500))),
            (56, ("Options Birth", (56833, 57833))),
            (57, ("Options Stand", (58000, 59000))),
        ] {
            assert_eq!(m.sequences[i].name, name, "SEQS[{i}]");
            assert_eq!(m.sequences[i].interval, iv, "SEQS[{i}] 区间");
        }
        assert_eq!(m.sequences[0].non_looping, 1, "Death 非循环");
        // 序列名的词全在引擎胶合词表内（屏词＋birth/death/stand/morph/alternate）。
        for s in &m.sequences {
            for w in s.name.split(' ') {
                assert!(
                    [
                        "MainMenu",
                        "RealmSelection",
                        "SinglePlayer",
                        "MainCancelPanel",
                        "SinglePlayerSkirmish",
                        "BattlenetChatRoom",
                        "BattlenetUserlist",
                        "BattlenetWelcome",
                        "BattlenetChannel",
                        "BattlenetProfile",
                        "BattlenetAMM",
                        "BattlenetCustom",
                        "BattlenetCustomCreate",
                        "BattlenetAdvancedOptions",
                        "BattlenetTeamChat",
                        "MultiplayerSubmenu",
                        "MultiplayerPreGameChat",
                        "Options",
                        "Birth",
                        "Death",
                        "Morph",
                        "Alternate",
                        "Stand",
                        "Found"
                    ]
                    .contains(&w),
                    "序列 {:?} 的词 {:?} 不在引擎胶合词表",
                    s.name,
                    w
                );
            }
        }
        assert!(
            m.geoset_animations.iter().all(|g| g.alpha == 1.0),
            "几何集动画静态 alpha 全 1"
        );
    }
}

/// 区间内采样可见性：Death 与 MainMenu Stand 的可见集合。
#[test]
fn interval_local_visibility_by_sequence() {
    let (Some((_, right)), Some((_, left))) =
        (load("War3Patch.mpq", RIGHT), load("War3x.mpq", LEFT))
    else {
        return;
    };
    assert_eq!(right.geosets.len(), 57);
    assert_eq!(left.geosets.len(), 79);
    // 无几何集动画＝恒可见：右缘条、右下角饰、左下角饰、左缘条。
    let always = |m: &MdlxModel| -> Vec<usize> {
        let ids: Vec<u32> = m.geoset_animations.iter().map(|g| g.geoset_id).collect();
        (0..m.geosets.len())
            .filter(|i| !ids.contains(&(*i as u32)))
            .collect()
    };
    assert_eq!(always(&right), [1, 9, 10, 11, 12, 13]);
    assert_eq!(always(&left), [0, 1, 2, 3, 5, 6]);
    // SEQS[0]＝Death：产品现行「恒 SEQS[0] 钳尾」态下可见的集合。
    assert_eq!(
        visible(&right, 0),
        [0, 1, 9, 10, 11, 12, 13, 20, 21, 22, 23],
        "TopRight Death 可见 11 件"
    );
    assert_eq!(
        visible(&left, 0),
        [0, 1, 2, 3, 4, 5, 6],
        "TopLeft Death 可见 7 件"
    );
    // MainMenu Birth/Stand/Death：TopRight 多出按钮列面板 6 件；TopLeft 不变。
    let mut mm = visible(&right, 0);
    mm.extend([2, 3, 4, 5, 6, 8]);
    mm.sort_unstable();
    for seq in [4usize, 5, 6] {
        assert_eq!(visible(&right, seq), mm, "TopRight SEQS[{seq}]");
        assert_eq!(
            visible(&left, seq),
            [0, 1, 2, 3, 4, 5, 6],
            "TopLeft SEQS[{seq}]"
        );
    }
    // 裸 Stand／Birth（无屏词）：只见基础集合——「恒 SEQS[0]」或「请求裸 stand」都画不出主菜单面板。
    for seq in [2usize, 3] {
        assert_eq!(
            visible(&right, seq),
            visible(&right, 0),
            "TopRight 裸 SEQS[{seq}]"
        );
    }
}

/// 坐标域＝UI 域 0.8×0.6；主菜单面板件绑定姿态在屏上方之外。
#[test]
fn coordinate_domain_is_ui_units_and_panels_start_offscreen() {
    let (Some((_, right)), Some((_, left))) =
        (load("War3Patch.mpq", RIGHT), load("War3x.mpq", LEFT))
    else {
        return;
    };
    let (mn, mx) = bounds(&right.geosets[1]);
    assert!(
        close(mn[0], 0.785) && close(mx[0], 0.800) && close(mn[1], 0.0) && close(mx[1], 0.600),
        "TopRight G[01] 右缘通高条 {mn:?}..{mx:?}"
    );
    let (mn, mx) = bounds(&right.geosets[0]);
    assert!(
        close(mn[1], 0.0) && close(mx[1], 0.600),
        "TopRight G[00] 通高条 {mn:?}..{mx:?}"
    );
    let (mn, mx) = bounds(&left.geosets[5]);
    assert!(
        close(mn[0], -0.003) && close(mx[0], 0.0116) && close(mn[1], 0.0) && close(mx[1], 0.60029),
        "TopLeft G[05] 左缘通高条 {mn:?}..{mx:?}"
    );
    let (mn, mx) = bounds(&right.geosets[2]);
    assert!(
        mn[1] > 0.6 && mx[1] <= 1.25,
        "TopRight G[02] 主菜单面板绑定姿态在屏上方之外 {mn:?}..{mx:?}"
    );
    // z 域（E-0304 增补六 事实㊵：四档角层顶点 z∈[497.896,498.621]）
    let zmin = right
        .geosets
        .iter()
        .flat_map(|g| g.positions.iter().map(|p| p[2]))
        .fold(f32::MAX, f32::min);
    let zmax = right
        .geosets
        .iter()
        .flat_map(|g| g.positions.iter().map(|p| p[2]))
        .fold(f32::MIN, f32::max);
    assert!(
        (zmin - 497.896).abs() < 2e-3 && (zmax - 498.621).abs() < 2e-3,
        "TopRight z 域 {zmin}..{zmax}"
    );
}
