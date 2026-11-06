//! R5.7 层旗标的单测：四个位各守一条，全部用合成三角形（不依赖真资产）。
//!
//! 每个测试只回答一个问题——**这一位到底有没有改变输出像素**。
//! 用单色贴图 + 恒定顶点光照，像素值可以手算，断言因此是精确值不是范围。

use super::*;

/// 边长 `n` 的单色贴图
fn solid(n: u32, c: Rgba) -> ModelTexture {
    let mut px = Vec::with_capacity((n * n * 4) as usize);
    for _ in 0..n * n {
        px.extend_from_slice(&c.to_array());
    }
    ModelTexture::new(n, n, px)
}

/// 在 8×8 画布上铺一个盖满全屏的三角形，`shade` 是顶点光照，`z` 是视空间深度
fn tri(t: &mut Target, tex: &ModelTexture, st: LayerState, shade: f32, z: f32) {
    let v = |x: f32, y: f32| Vertex {
        x,
        y,
        z,
        u: 0.5,
        v: 0.5,
        shade,
        a: 1.0,
    };
    // two_sided 由调用方经 `st` 控制；这里顶点顺序取顺时针，正面朝屏幕
    t.triangle([v(0.0, 0.0), v(8.0, 0.0), v(8.0, 8.0)], tex, st);
}

/// `UNSHADED`：顶点光照 0.25 时，普通层被压暗、发光层保持原色
#[test]
fn unshaded_skips_vertex_lighting() {
    let tex = solid(4, Rgba::rgb(200, 200, 200));
    let mut plain = Target::new(8, 8, Rgba::rgb(0, 0, 0));
    let mut unshaded = Target::new(8, 8, Rgba::rgb(0, 0, 0));
    tri(
        &mut plain,
        &tex,
        LayerState {
            two_sided: true,
            ..LayerState::default()
        },
        0.25,
        1.0,
    );
    tri(
        &mut unshaded,
        &tex,
        LayerState {
            two_sided: true,
            unshaded: true,
            ..LayerState::default()
        },
        0.25,
        1.0,
    );
    assert_eq!(plain.pixel(4, 4).r, 50, "普通层应被 0.25 压暗");
    assert_eq!(unshaded.pixel(4, 4).r, 200, "Unshaded 层不该吃光照");
}

/// `UNFOGGED`：全雾下普通层变成雾色、不吃雾的层保持原色
#[test]
fn unfogged_skips_fog_blend() {
    // `end <= start` → factor 恒 1.0，等价于「整片全雾」
    let fog = Fog {
        color: Rgba::rgb(0, 0, 255),
        style: FogStyle::Linear,
        start: 0.0,
        end: 0.0,
        density: 0.0,
    };
    let tex = solid(4, Rgba::rgb(200, 200, 200));
    let mut fogged = Target::new(8, 8, Rgba::rgb(0, 0, 0));
    let mut clear = Target::new(8, 8, Rgba::rgb(0, 0, 0));
    fogged.fog = Some(fog);
    clear.fog = Some(fog);
    let base = LayerState {
        two_sided: true,
        ..LayerState::default()
    };
    tri(&mut fogged, &tex, base, 1.0, 1.0);
    tri(
        &mut clear,
        &tex,
        LayerState {
            unfogged: true,
            ..base
        },
        1.0,
        1.0,
    );
    assert_eq!(fogged.pixel(4, 4), Rgba::rgb(0, 0, 255), "普通层应被雾吃掉");
    assert_eq!(
        clear.pixel(4, 4),
        Rgba::rgb(200, 200, 200),
        "Unfogged 层不受雾影响"
    );
}

/// `NO_DEPTH_TEST`：关掉比较后，远处的层能盖住已经写进深度的近处几何
#[test]
fn no_depth_test_draws_over_nearer_geometry() {
    let near = solid(4, Rgba::rgb(200, 0, 0));
    let far = solid(4, Rgba::rgb(0, 200, 0));
    let base = LayerState {
        two_sided: true,
        ..LayerState::default()
    };

    let mut tested = Target::new(8, 8, Rgba::rgb(0, 0, 0));
    tri(&mut tested, &near, base, 1.0, 1.0); // 近，写深度
    tri(&mut tested, &far, base, 1.0, 2.0); // 远，被挡
    assert_eq!(tested.pixel(4, 4).r, 200, "默认应保留近处几何");

    let mut ignored = Target::new(8, 8, Rgba::rgb(0, 0, 0));
    tri(&mut ignored, &near, base, 1.0, 1.0);
    tri(
        &mut ignored,
        &far,
        LayerState {
            depth_test: false,
            ..base
        },
        1.0,
        2.0,
    );
    assert_eq!(ignored.pixel(4, 4).g, 200, "NoDepthTest 层应无视已有深度");
}

/// `NO_DEPTH_WRITE`：不写深度的层挡不住后来的远处几何
#[test]
fn no_depth_write_leaves_buffer_untouched() {
    let sheet = solid(4, Rgba::rgb(200, 0, 0));
    let behind = solid(4, Rgba::rgb(0, 200, 0));
    let base = LayerState {
        two_sided: true,
        ..LayerState::default()
    };

    let mut writing = Target::new(8, 8, Rgba::rgb(0, 0, 0));
    tri(&mut writing, &sheet, base, 1.0, 1.0); // 写深度
    tri(&mut writing, &behind, base, 1.0, 2.0); // 被挡
    assert_eq!(writing.pixel(4, 4).r, 200, "写了深度就该挡住后面");

    let mut ghost = Target::new(8, 8, Rgba::rgb(0, 0, 0));
    tri(
        &mut ghost,
        &sheet,
        LayerState {
            depth_write: false,
            ..base
        },
        1.0,
        1.0,
    );
    tri(&mut ghost, &behind, base, 1.0, 2.0); // 深度仍是 INFINITY → 画上去
    assert_eq!(
        ghost.pixel(4, 4).g,
        200,
        "NoDepthWrite 层不该留下深度，后面的几何要能盖上来"
    );
}
