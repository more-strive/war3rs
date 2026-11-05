//! R5.5 贴图 mip 链的单测：链的构造、级别选择、三线性过渡、光栅足迹。
//!
//! 守的是三件事，都不依赖真资产：
//! 1. 链本身合法（尺寸减半到 1×1、每级字节数对得上、盒式平均是真平均）
//! 2. `lod <= 0` 与旧 `sample` 逐位相同（不能悄悄改近景）
//! 3. 光栅器按三角形的屏幕足迹选级——同一个棋盘贴图，铺得越小越平

use super::*;

/// 1 像素一格的棋盘（黑白），边长必须是 2 的幂
fn checker(n: u32) -> ModelTexture {
    let mut px = Vec::with_capacity((n * n * 4) as usize);
    for y in 0..n {
        for x in 0..n {
            let v = if (x + y) % 2 == 0 { 255u8 } else { 0 };
            px.extend_from_slice(&[v, v, v, 255]);
        }
    }
    ModelTexture::new(n, n, px)
}

fn gray(t: &ModelTexture, level: usize) -> f32 {
    let (d, area) = if level == 0 {
        (&t.rgba, t.width * t.height)
    } else {
        let m = &t.mips[level - 1];
        (&m.rgba, m.width * m.height)
    };
    let sum: u32 = d.iter().step_by(4).map(|b| *b as u32).sum();
    sum as f32 / (area * 255) as f32
}

/// 64 → 32 → 16 → 8 → 4 → 2 → 1：一共 7 级（含第 0 级）
#[test]
fn mip_chain_halves_down_to_one() {
    let t = checker(64);
    assert_eq!(t.level_count(), 7);
    let mut expect = 64u32;
    for (i, m) in t.mips.iter().enumerate() {
        expect /= 2;
        assert_eq!((m.width, m.height), (expect, expect), "第 {} 级尺寸", i + 1);
        assert_eq!(m.rgba.len(), (m.width * m.height * 4) as usize);
    }
    assert_eq!(
        (t.mips.last().unwrap().width, t.mips.last().unwrap().height),
        (1, 1)
    );
}

/// 盒式平均要真的是平均：棋盘每一级都该是 0.5 灰
#[test]
fn mip_levels_are_box_average() {
    let t = checker(8);
    for level in 0..t.level_count() {
        let g = gray(&t, level);
        assert!(
            (g - 0.5).abs() < 0.02,
            "第 {level} 级平均灰度 {g}，应为 0.5"
        );
    }
}

/// 非正方形且奇数边：8×3 → 4×1 → 2×1 → 1×1
#[test]
fn odd_and_non_square_sizes() {
    let t = ModelTexture::new(8, 3, vec![128u8; 8 * 3 * 4]);
    let dims: Vec<(u32, u32)> = t.mips.iter().map(|m| (m.width, m.height)).collect();
    assert_eq!(dims, vec![(4, 1), (2, 1), (1, 1)]);
}

/// `lod <= 0` 必须与旧采样逐位相同（近景一个像素都不能变）
#[test]
fn lod_zero_is_bit_identical_to_plain_sample() {
    let t = checker(16);
    for i in 0..40 {
        let u = i as f32 * 0.037;
        let v = i as f32 * 0.061;
        assert_eq!(t.sample_lod(u, v, 0.0), t.sample(u, v));
        assert_eq!(t.sample_lod(u, v, -3.0), t.sample(u, v));
    }
}

/// 级间线性过渡：lod=0.5 正好落在第 0 级与第 1 级之间
#[test]
fn trilinear_sits_between_two_levels() {
    let t = checker(4);
    // 取一个在两级上取值不同的 uv
    let (u, v) = (0.13, 0.61);
    let a = t.sample_lod(u, v, 0.0);
    let b = t.sample_lod(u, v, 1.0);
    let mid = t.sample_lod(u, v, 0.5);
    assert!(
        (mid.r as i32).abs_diff(a.r as i32) <= 255 && (mid.r as i32).abs_diff(b.r as i32) <= 255
    );
    let lo = a.r.min(b.r) as i32;
    let hi = a.r.max(b.r) as i32;
    assert!(
        (mid.r as i32) >= lo - 1 && (mid.r as i32) <= hi + 1,
        "中点 {} 不应跑出 {}..{} 之外",
        mid.r,
        lo,
        hi
    );
    // 同一个 lod 两次采样逐位相同
    assert_eq!(mid, t.sample_lod(u, v, 0.5));
}

/// 关卡：贴图只有一级时 lod 再大也不能越界
#[test]
fn lod_is_clamped_at_last_level() {
    let t = ModelTexture::new(1, 1, vec![7, 8, 9, 255]);
    assert_eq!(t.level_count(), 1);
    assert_eq!(t.sample_lod(0.0, 0.0, 9.0), t.sample(0.0, 0.0));
}

/// 屏幕足迹 → mip 级：`log2(每像素跨多少纹素)`
///
/// 这条钉的是导数算法本身：三角形上 uv 对屏幕是仿射的，导数必须精确等于
/// 「uv 跨度 ÷ 屏幕跨度 × 贴图边长」，差一点就会选错级（近景变糊/远景照噪）。
#[test]
fn footprint_picks_the_expected_level() {
    let tex = checker(128);
    let quad = |side: f32| {
        [
            Vertex {
                x: 0.0,
                y: 0.0,
                z: 1.0,
                u: 0.0,
                v: 0.0,
                shade: 1.0,
                a: 1.0,
            },
            Vertex {
                x: side,
                y: 0.0,
                z: 1.0,
                u: 1.0,
                v: 0.0,
                shade: 1.0,
                a: 1.0,
            },
            Vertex {
                x: side,
                y: side,
                z: 1.0,
                u: 1.0,
                v: 1.0,
                shade: 1.0,
                a: 1.0,
            },
        ]
    };
    // 128 纹素铺进 128 像素 = 1 纹素/像素 → 第 0 级
    assert_eq!(super::tri::triangle_lod(&quad(128.0), &tex), 0.0);
    // 铺进 16 像素 = 8 纹素/像素 → 第 3 级
    assert!((super::tri::triangle_lod(&quad(16.0), &tex) - 3.0).abs() < 1e-4);
    // 铺进 8 像素 = 16 纹素/像素 → 第 4 级
    assert!((super::tri::triangle_lod(&quad(8.0), &tex) - 4.0).abs() < 1e-4);
    // 放大到 512 像素（纹素/像素 = 0.25）→ 仍取第 0 级，不能出现负级
    assert_eq!(super::tri::triangle_lod(&quad(512.0), &tex), 0.0);
    // 退化三角形不产生 inf/nan
    let degenerate = [
        Vertex {
            x: 0.0,
            y: 0.0,
            z: 1.0,
            u: 0.0,
            v: 0.0,
            shade: 1.0,
            a: 1.0,
        },
        Vertex {
            x: 1.0,
            y: 1.0,
            z: 1.0,
            u: 1.0,
            v: 0.0,
            shade: 1.0,
            a: 1.0,
        },
        Vertex {
            x: 2.0,
            y: 2.0,
            z: 1.0,
            u: 1.0,
            v: 1.0,
            shade: 1.0,
            a: 1.0,
        },
    ];
    assert_eq!(super::tri::triangle_lod(&degenerate, &tex), 0.0);
}

/// 1 个纹素对 1 个像素：开不开 mip 必须逐位相同（近景不能糊）
#[test]
fn unit_footprint_is_bit_identical() {
    let tex = checker(128);
    let draw = |mip: bool| -> Target {
        let mut t = Target::new(128, 128, Rgba::rgb(0, 0, 0));
        t.mip = mip;
        let v = |x: f32, y: f32| Vertex {
            x,
            y,
            z: 1.0,
            u: x / 128.0,
            v: y / 128.0,
            shade: 1.0,
            a: 1.0,
        };
        let quad = [v(0.0, 0.0), v(128.0, 0.0), v(128.0, 128.0), v(0.0, 128.0)];
        for tri in [[0, 1, 2], [0, 2, 3]] {
            t.triangle(
                [quad[tri[0]], quad[tri[1]], quad[tri[2]]],
                &tex,
                Blend::Opaque,
                1.0,
                [1.0, 1.0, 1.0],
                true,
            );
        }
        t
    };
    assert_eq!(draw(true).rgba, draw(false).rgba);
}

/// 同一帧两次出图逐位相同（mip 选择不许带随机）
#[test]
fn mip_is_deterministic() {
    let render = || -> Vec<u8> {
        let tex = checker(32);
        let mut t = Target::new(48, 48, Rgba::rgb(0, 0, 0));
        let v = |x: f32, y: f32, u: f32, w: f32| Vertex {
            x,
            y,
            z: 1.0,
            u,
            v: w,
            shade: 1.0,
            a: 1.0,
        };
        t.triangle(
            [
                v(0.0, 0.0, 0.0, 0.0),
                v(48.0, 0.0, 1.0, 0.0),
                v(48.0, 48.0, 1.0, 1.0),
            ],
            &tex,
            Blend::Opaque,
            1.0,
            [1.0, 1.0, 1.0],
            false,
        );
        t.rgba
    };
    assert_eq!(render(), render());
}
