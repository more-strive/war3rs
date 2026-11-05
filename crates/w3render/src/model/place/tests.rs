//! 特效接进摆放（R5.2）的验收：**粒子必须跟着模型走**。
//!
//! 抓手选的是岸浪 `Shoreline0.mdx`——它是一个"零网格"模型（`geoset 0 / 材质 0`，
//! 1990 字节里全是 PRE2 发射器），所以它能同时证明三件事：
//!
//! 1. **纯粒子模型画得出来**（以前 `place::draw` 在"没有几何"处直接返回，
//!    这类模型永远是一张空图）；
//! 2. **粒子吃到摆放矩阵**（挪 400 单位，画出来的位置必须跟着挪）；
//! 3. **`time: None` 不自播**（R5 的纪律：时刻由调用方给，绑定姿势没有"正在播"）。
//!
//! 岸浪为什么是粒子模型这件事记在 ART3D.md 的 R4.7 结论里：`Water.slk` 的
//! `shoreSFile/ShoreICFile/ShoreOCFile` 指向的 `Shoreline*.mdx` 里没有一张面片。

use super::*;

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
/// 岸浪直线段（`shoreSFile` + `shoreSVar`=1 的解）
const SHORE: &str = r"Doodads\LordaeronSummer\Water\Shoreline\Shoreline0.mdx";

/// 从安装目录的 MPQ 级联里读一个文件（后压前：War3x 覆盖 War3）
fn read_asset(path: &str) -> Option<Vec<u8>> {
    for pack in ["War3xLocal.mpq", "War3x.mpq", "War3Patch.mpq", "War3.mpq"] {
        let p = std::path::Path::new(GAME).join(pack);
        let Ok(a) = w3mpq::Archive::open(&p) else {
            continue;
        };
        if let Ok(b) = a.read(path) {
            return Some(b);
        }
    }
    None
}

/// 模型自带贴图表逐张解码（岸浪用的是普通贴图，不涉及队伍色）
fn textures(mdx: &w3assets::mdx::Mdx) -> Vec<Option<ModelTexture>> {
    mdx.textures
        .iter()
        .map(|t| {
            let raw = read_asset(&t.path)?;
            let blp = w3formats::blp::Blp::parse(&raw).ok()?;
            let img = blp.decode(0).ok()?;
            Some(ModelTexture::new(img.width, img.height, img.rgba))
        })
        .collect()
}

fn shoreline() -> Option<(w3assets::mdx::Mdx, Vec<Option<ModelTexture>>)> {
    let raw = read_asset(SHORE)?;
    let mdx = w3assets::mdx::Mdx::parse(&raw).ok()?;
    let tex = textures(&mdx);
    Some((mdx, tex))
}

/// 固定屏幕映射，便于比较"挪了多远"（自适应取景会把位移吃掉）
fn fixed_screen() -> Screen {
    Screen {
        scale: 0.4,
        ox: 320.0,
        oy: 320.0,
    }
}

fn bg() -> crate::color::Rgba {
    crate::color::Rgba::rgba(0, 0, 0, 255)
}

fn canvas() -> Target {
    Target::new(640, 640, bg())
}

/// 画出落在背景之上的像素数与它们的 x 质心
fn painted(t: &Target) -> (usize, f32) {
    let (mut n, mut sx) = (0usize, 0.0f64);
    for y in 0..t.height {
        for x in 0..t.width {
            if t.pixel(x, y) != bg() {
                n += 1;
                sx += x as f64;
            }
        }
    }
    (n, if n == 0 { 0.0 } else { (sx / n as f64) as f32 })
}

#[test]
fn shoreline_is_a_particle_only_model() {
    // 这条断言是后面三条的前提：如果哪天 Blizzard 的模型换了，本文件的说服力
    // 就没了，应该立刻发现
    let Some((mdx, _)) = shoreline() else {
        eprintln!("跳过：无岸浪语料");
        return;
    };
    assert!(
        mdx.geosets.is_empty() && mdx.materials.is_empty(),
        "岸浪模型不该有网格：geoset {} 材质 {}",
        mdx.geosets.len(),
        mdx.materials.len()
    );
    assert!(
        !mdx.particles.is_empty(),
        "岸浪模型必须带 PRE2 发射器，否则这条链路没有可画的东西"
    );
}

#[test]
fn particles_are_drawn_even_without_any_geometry() {
    let Some((mdx, tex)) = shoreline() else {
        eprintln!("跳过：无岸浪语料");
        return;
    };
    let view = View::new(90.0, 45.0);
    let mut t = canvas();
    let place = Placement {
        at: [0.0, 0.0, 0.0],
        yaw: 0.0,
        scale: 1.0,
    };
    // Stand 2 起点 3633ms + 100ms：序列里确实有帧，粒子在稳态环上
    let time = mdx
        .sequences
        .first()
        .map(|s| s.start as f32 + 100.0)
        .unwrap_or(100.0);
    let (stats, _) = draw(
        &mut t,
        &view,
        Some(fixed_screen()),
        &mdx,
        &tex,
        place,
        Some(time),
        false,
    );
    assert!(stats.fx_particles > 0, "零网格模型没有画出任何粒子");
    let (n, _) = painted(&t);
    assert!(n > 0, "粒子数 {} 但画面全空", stats.fx_particles);
}

#[test]
fn particles_follow_the_placement() {
    let Some((mdx, tex)) = shoreline() else {
        eprintln!("跳过：无岸浪语料");
        return;
    };
    let view = View::new(90.0, 45.0);
    let time = mdx
        .sequences
        .first()
        .map(|s| s.start as f32 + 100.0)
        .unwrap_or(100.0);

    let stamp = |x: f32| {
        let mut t = canvas();
        let place = Placement {
            at: [x, 0.0, 0.0],
            yaw: 0.0,
            scale: 1.0,
        };
        draw(
            &mut t,
            &view,
            Some(fixed_screen()),
            &mdx,
            &tex,
            place,
            Some(time),
            false,
        );
        painted(&t)
    };
    let (n0, cx0) = stamp(0.0);
    // yaw 90 的视角下 +X 朝屏幕右；挪 400 世界单位 × 缩放 0.4 ≈ 160 像素
    let (n1, cx1) = stamp(400.0);
    assert!(n0 > 0 && n1 > 0, "两次都要画得出东西（{n0}/{n1}）");
    assert!(
        cx1 > cx0 + 100.0,
        "粒子没跟着摆放走：质心 {cx0} → {cx1}（预期右移 ~160 像素）"
    );
}

#[test]
fn binding_pose_does_not_self_play_particles() {
    let Some((mdx, tex)) = shoreline() else {
        eprintln!("跳过：无岸浪语料");
        return;
    };
    let view = View::new(90.0, 45.0);
    let mut t = canvas();
    let (stats, _) = draw(
        &mut t,
        &view,
        Some(fixed_screen()),
        &mdx,
        &tex,
        Placement::default(),
        None,
        false,
    );
    assert_eq!(stats.fx_particles, 0, "没有动画时钟就不该自播");
    assert_eq!(painted(&t).0, 0, "绑定姿势不该留下任何像素");
}

#[test]
fn pure_particle_model_frames_itself() {
    let Some((mdx, tex)) = shoreline() else {
        eprintln!("跳过：无岸浪语料");
        return;
    };
    let view = View::new(90.0, 45.0);
    let time = mdx
        .sequences
        .first()
        .map(|s| s.start as f32 + 100.0)
        .unwrap_or(100.0);
    let mut t = canvas();
    // screen: None = 自适应取景；零网格模型只能靠粒子包围盒，这条断言就是
    // "岸浪这种模型不会被判成空图"的直接证据
    let (stats, screen) = draw(
        &mut t,
        &view,
        None,
        &mdx,
        &tex,
        Placement::default(),
        Some(time),
        false,
    );
    assert!(stats.fx_particles > 0);
    assert!(screen.scale > 0.0);
    assert!(painted(&t).0 > 0, "自适应取景后画面仍是空的");
}

#[test]
fn two_draws_of_one_frame_are_pixel_identical() {
    let Some((mdx, tex)) = shoreline() else {
        eprintln!("跳过：无岸浪语料");
        return;
    };
    let view = View::new(90.0, 45.0);
    let time = mdx
        .sequences
        .first()
        .map(|s| s.start as f32 + 100.0)
        .unwrap_or(100.0);
    let once = || {
        let mut t = canvas();
        draw(
            &mut t,
            &view,
            Some(fixed_screen()),
            &mdx,
            &tex,
            Placement::default(),
            Some(time),
            false,
        );
        t.rgba
    };
    assert_eq!(once(), once(), "同一帧两次绘制必须逐位相同（§5.5 精神）");
}
