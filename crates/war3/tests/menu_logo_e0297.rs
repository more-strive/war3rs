//! E-0297 增补注记六「Logo 落屏落码契约」消费（2026-11-30 菜单台账第 73 轮）——
//! CSpriteFrame 无 Width/Height ⇒ 尺寸＝内容包围盒（事实㉕）；原点＝本帧布局
//! 矩形左下角、模型点落 UI 域 (p.x+c1, p.y+c0)（事实㉖）。
//!
//! 契约值全出自 `docs/evidence/e0297.md` 增补注记六（探针
//! `evidence/parsers/probe_e0297_logo_framepath.py` 摘要 61/61）：
//! - 主菜单 `MainMenu.fdf`：`Frame "SPRITE" "WarCraftIIILogo"` 仅
//!   `SetPoint TOPLEFT,"MainMenuFrame",TOPLEFT,0.13,0.04` ⇒ 锚 (0.13, 0.64)、
//!   矩形 {c0=0.5285, c1=0.13, c2=0.6, c3=0.35355}；
//! - 内容 W=0.22355（0.2235499918460846）、H=0.1115（0.1115000024437904）；
//! - 800×600 四顶点像素 (17.91, 18.20ᵗ) (17.91, 129.70ᵗ) (241.46, 18.20ᵗ)
//!   (241.46, 129.70ᵗ)（ᵗ＝距顶）；
//! - 同机制样本 `CampaignMenu.fdf` TOPRIGHT 0.08,0.04 ⇒ {0.5285, 0.65645, 0.6, 0.8}。
//!
//! 语料门：`testdata/WarcraftIIIFrozenThrone` 缺失＝skip-with-reason。

mod common;

use war3::fdf::layout::{factor_or_content, AnchorBinding, LayoutRect, SlotQuadEval};
use war3::mpq::{crypt::CryptTable, Archive};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
/// 内容包围盒宽高（E-0297 事实㉘：MODL 界位型；UI 域单位）。
const W: f32 = 0.223_55;
const H: f32 = 0.111_5;
/// 800×600 的 UI 尺度（0.8×0.6 UI 域 → 像素）。
const SCALE: f32 = 1000.0;

fn screen() -> LayoutRect {
    LayoutRect {
        c: [0.0, 0.0, 600.0, 800.0],
    }
}

fn close(a: f32, b: f32, eps: f32) -> bool {
    (a - b).abs() <= eps
}

/// T1：槽6/7 覆写的回退条件——声明因子×scale 为 0／NaN（含未声明）时取内容界。
#[test]
fn factor_falls_back_to_content_only_when_declared_extent_is_zero() {
    assert_eq!(factor_or_content(SCALE, None, Some(W)), Some(W));
    assert_eq!(factor_or_content(SCALE, Some(0.0), Some(W)), Some(W));
    assert_eq!(factor_or_content(SCALE, Some(f32::NAN), Some(W)), Some(W));
    assert_eq!(factor_or_content(SCALE, Some(0.5), Some(W)), Some(0.5));
    assert_eq!(
        factor_or_content(0.0, Some(0.5), Some(W)),
        Some(W),
        "scale 0 ⇒ 基类结果 0 ⇒ 回退"
    );
    assert_eq!(
        factor_or_content(SCALE, None, None),
        None,
        "无内容＝不可求值（零尺寸于锚点）"
    );
}

/// T2：主菜单 Logo 帧——TOPLEFT 单锚＋内容定尺寸 ⇒ {0.5285, 0.13, 0.64, 0.35355}
/// （上沿在屏外 0.04；提交时与屏求交钳到 0.6）。
#[test]
fn main_menu_logo_frame_rect_acceptance_vector() {
    let mut slots = [const { None }; 9];
    slots[0] = Some(AnchorBinding {
        anchor: 0,
        offset: [0.13, 0.04],
        relative: Some(screen()),
    });
    let eval = SlotQuadEval {
        slots,
        width_factor: factor_or_content(SCALE, None, Some(W)),
        height_factor: factor_or_content(SCALE, None, Some(H)),
        scale: SCALE,
    };
    let r = eval.solve().expect("内容定尺寸后矩形可求值");
    for (got, want, name) in [
        (r.c[0], 528.5, "c0"),
        (r.c[1], 130.0, "c1"),
        (r.c[2], 640.0, "c2"),
        (r.c[3], 353.55, "c3"),
    ] {
        assert!(close(got, want, 0.01), "{name}={got} want {want}");
    }
    // 与屏求交（提交面）：上沿钳到屏上沿。
    let s = screen();
    let submitted = [
        r.c[0].max(s.c[0]),
        r.c[1].max(s.c[1]),
        r.c[2].min(s.c[2]),
        r.c[3].min(s.c[3]),
    ];
    for (got, want) in [
        (submitted[0], 528.5),
        (submitted[1], 130.0),
        (submitted[2], 600.0),
        (submitted[3], 353.55),
    ] {
        assert!(close(got, want, 0.01), "submitted {submitted:?}");
    }
    // 落屏：原点＝矩形左下角 (c1, c0)；模型点 p → (c1+p.x·s, 距顶 H_px−(c0+p.y·s))。
    let (min_x, max_x, min_y, max_y) = (-0.11209, 0.11146, -0.0582, 0.0533);
    let x = [r.c[1] + min_x * SCALE, r.c[1] + max_x * SCALE];
    let y_top = [
        600.0 - (r.c[0] + max_y * SCALE),
        600.0 - (r.c[0] + min_y * SCALE),
    ];
    assert!(
        close(x[0], 17.91, 0.02) && close(x[1], 241.46, 0.02),
        "x {x:?}"
    );
    assert!(
        close(y_top[0], 18.20, 0.02) && close(y_top[1], 129.70, 0.02),
        "y_top {y_top:?}"
    );
}

/// T3：同机制第二样本（契约 10）——战役屏 TOPRIGHT 0.08,0.04 ⇒
/// {0.5285, 0.65645, 0.6, 0.8}、原点 (0.65645, 0.5285)。
#[test]
fn campaign_logo_frame_rect_second_sample() {
    let mut slots = [const { None }; 9];
    slots[2] = Some(AnchorBinding {
        anchor: 2,
        offset: [0.08, 0.04],
        relative: Some(screen()),
    });
    let eval = SlotQuadEval {
        slots,
        width_factor: factor_or_content(SCALE, None, Some(W)),
        height_factor: factor_or_content(SCALE, None, Some(H)),
        scale: SCALE,
    };
    let r = eval.solve().expect("TOPRIGHT 单锚＋内容定尺寸可求值");
    assert!(
        close(r.c[0], 528.5, 0.01)
            && close(r.c[1], 656.45, 0.01)
            && close(r.c[2], 640.0, 0.01)
            && close(r.c[3], 880.0, 0.01),
        "{:?}",
        r.c
    );
    let x = [r.c[1] + (-0.11209) * SCALE, r.c[1] + 0.11146 * SCALE];
    assert!(
        close(x[0], 544.36, 0.02) && close(x[1], 767.91, 0.02),
        "x {x:?}"
    );
}

/// T4：语料——两档 Logo MDX 几何逐位相同：MODL 界、四顶点＝界四角、UV 四角。
#[test]
fn corpus_logo_model_bounds_match_contract() {
    let crypt = CryptTable::new();
    let mut checked = 0;
    for (archive, path, sha16) in [
        (
            "War3x.mpq",
            "UI\\Glues\\MainMenu\\WarCraftIIILogo_exp\\WarCraftIIILogo_exp.mdx",
            "578245c64bc103b4",
        ),
        (
            "war3.mpq",
            "UI\\Glues\\MainMenu\\WarCraftIIILogo\\WarCraftIIILogo.mdx",
            "97f400788363da5e",
        ),
    ] {
        let p = std::path::Path::new(INSTALL).join(archive);
        let Ok(mut arc) = Archive::open(&p) else {
            println!("SKIP menu_logo_e0297: corpus missing ({INSTALL})");
            return;
        };
        let bytes = arc
            .read_file(&crypt, path.as_bytes())
            .unwrap_or_else(|e| panic!("{path}: {e}"));
        let hex = {
            let h = common::sha256(&bytes);
            h.iter().map(|b| format!("{b:02x}")).collect::<String>()
        };
        assert_eq!(&hex[..16], sha16, "{path} 身份（E-0297 事实㉘）");
        assert_eq!(bytes.len(), 1820);
        let m = war3::model::parse(&bytes).expect("parse");
        let h = m.header.as_ref().expect("MODL");
        assert_eq!(h.bounds_min, [-0.11209, -0.0582, 0.0]);
        assert_eq!(h.bounds_max, [0.11146, 0.0533, 0.0]);
        assert!((h.bounds_max[0] - h.bounds_min[0] - 0.2235499918460846).abs() < 1e-6);
        assert!((h.bounds_max[1] - h.bounds_min[1] - 0.11150000244379044).abs() < 1e-6);
        let g = &m.geosets[0];
        assert_eq!(m.geosets.len(), 1);
        assert_eq!(g.positions.len(), 4);
        for (i, (px, py, uv)) in [
            (0usize, (-0.11209, 0.0533, [0.0, 0.0])),
            (1, (-0.11209, -0.0582, [0.0, 1.0])),
            (2, (0.11146, 0.0533, [1.0, 0.0])),
            (3, (0.11146, -0.0582, [1.0, 1.0])),
        ] {
            assert_eq!(g.positions[i], [px, py, 0.0], "顶点 {i}");
            assert_eq!(g.uv_sets[0][i], uv, "UV {i}（v=0 在模型上沿）");
        }
        // 静态 Stand 发射的依据：层 alpha 轨 Stand 段恒 1；filter_mode=2（混合）。
        let layer = &m.materials[0].layers[0];
        assert_eq!(layer.filter_mode, 2);
        let track = layer.alpha_track.as_ref().expect("层 alpha 轨");
        let keys: Vec<(u32, f32)> = track.frames.iter().map(|f| (f.time, f.values[0])).collect();
        assert_eq!(
            keys,
            vec![
                (0, 0.0),
                (500, 1.0),
                (1333, 0.0),
                (2667, 0.0),
                (3167, 1.0),
                (65000, 1.0),
                (65500, 0.0)
            ]
        );
        let stand = m
            .sequences
            .iter()
            .find(|s| s.name == "Stand")
            .expect("Stand");
        assert_eq!(stand.interval, (5000, 60000));
        assert_eq!(stand.non_looping, 0, "Stand 循环");
        checked += 1;
    }
    assert_eq!(checked, 2);
}
