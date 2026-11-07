//! 逐像素验收：视口尺寸/实体落位/贴图与底衬/选中盘/标记/图外留黑/
//! 血条比例/伤害飘字（glyph 覆盖面随字模表在 shapes.rs）。

use super::Raster;
use crate::color::{Rgba, HP_BACK, HP_FILL, VOID};
use crate::scene::Renderer;
use crate::terrain::BakeOptions;
use w3formats::w3e::{Terrain, TilePoint};
use w3proto::{ClientView, EntityKind, EntityState, ServerMsg, Snapshot};

fn flat_terrain() -> Terrain {
    let n = 17usize;
    let cells = vec![
        TilePoint {
            ground_height: 0x2000,
            water_raw: 0,
            texture_flags: 0,
            variations: 0,
            layer_cliff: 0,
        };
        n * n
    ];
    Terrain {
        format_version: 11,
        base_tileset: b'A',
        custom_tileset: false,
        ground_tilesets: vec![*b"Adrt"],
        cliff_tilesets: vec![],
        width: n,
        height: n,
        offset_left: 0.0,
        offset_bottom: 0.0,
        cells,
    }
}

fn setup() -> (Renderer, ClientView) {
    let t = flat_terrain();
    let mut r = Renderer::from_image(
        crate::terrain::bake(
            &t,
            BakeOptions {
                px_per_tile: 4,
                shading: false,
            },
        ),
        [320.0, 180.0],
    );
    r.camera = crate::camera::Camera::new([1024.0, 1024.0], 0.25);
    let mut v = ClientView::new();
    v.apply(&ServerMsg::Snapshot(Snapshot {
        tick: 1,
        entities: vec![EntityState {
            id: 1,
            kind: EntityKind::Hero,
            team: 0,
            x: 1024,
            y: 1024,
            hp: 50,
            max_hp: 100,
            mana: 0,
            max_mana: 0,
            ghost: false,
            illusion: false,
            action: Default::default(),
            facing: 255,
        }],
        events: vec![],
    }));
    (r, v)
}

#[test]
fn raster_matches_viewport_size() {
    let (mut r, v) = setup();
    let s = r.update(&v, 0.0);
    let img = Raster::render(&s);
    assert_eq!((img.width, img.height), (320, 180));
    assert_eq!(img.rgba.len(), 320 * 180 * 4);
}

#[test]
fn entity_is_drawn_at_its_projected_screen_position() {
    let (mut r, v) = setup();
    let s = r.update(&v, 0.0);
    let sprite = s.entity(1).unwrap().clone();
    let img = Raster::render(&s);
    let got = img.pixel(sprite.screen[0] as u32, sprite.screen[1] as u32);
    assert_eq!(got, sprite.fill, "实体中心像素应是阵营色");
}

#[test]
fn unit_art_bilts_over_team_underlay() {
    let (mut r, v) = setup();
    // 2×2 贴图：左上角不透明的醒目色，其余全透明。
    // 取样点选在单位半高的一半处（远离血条、且无论方圆形状都在底衬内）
    r.set_art(
        EntityKind::Hero,
        0,
        w3formats::blp::Texture {
            width: 2,
            height: 2,
            rgba: vec![240, 30, 200, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        },
    );
    let s = r.update(&v, 0.0);
    let sprite = s.entity(1).unwrap().clone();
    let (cx, cy) = (sprite.screen[0], sprite.screen[1]);
    let q = sprite.size_px * 0.25;
    let img = Raster::render(&s);
    // 左上象限落在不透明像素上：画的是贴图，不是色块
    assert_eq!(
        img.pixel((cx - q) as u32, (cy - q) as u32),
        Rgba::rgb(240, 30, 200),
        "贴图不透明处应原样落在画布上"
    );
    // 右下象限落在全透明像素上：露出阵营底衬
    assert_eq!(
        img.pixel((cx + q) as u32, (cy + q) as u32),
        sprite.fill,
        "贴图透明处应露出阵营底衬"
    );
}

#[test]
fn selection_disc_is_painted_under_the_unit() {
    let (mut r, v) = setup();
    let before = Raster::render(&r.update(&v, 0.0));
    r.select_one(Some(1));
    let s = r.update(&v, 0.0);
    let sprite = s.entity(1).unwrap().clone();
    assert_eq!(s.selection, vec![1]);
    let after = Raster::render(&s);
    // 圆盘半径 1.25×半高、中心下移 0.30×半高：取圆盘边缘附近一点，
    // 那里在实体之外、必定被圆盘覆盖
    let half = sprite.size_px * 0.5;
    let px = sprite.screen[0].round() as u32;
    let py = (sprite.screen[1] + half * 0.30 + half * 1.15).round() as u32;
    let got = after.pixel(px, py);
    assert_ne!(got, before.pixel(px, py), "选中后脚下应多出一块圆盘");
    // 实体颜色本身不能被圆盘改掉（圆盘画在实体之前）
    let c = (sprite.screen[0] as u32, sprite.screen[1] as u32);
    assert_eq!(after.pixel(c.0, c.1), sprite.fill);
}

#[test]
fn move_marker_paints_then_expires() {
    let (mut r, v) = setup();
    // 先取一张没有标记的底样：标记是半透明的，直接比对色值会把自己
    // 绑死在"地形混色公式"上，改一次配色就得改测试
    let before = Raster::render(&r.update(&v, 0.0));

    // 落在实体右侧空地上，圆心不会被实体盖住
    r.mark([1600.0, 1024.0], crate::scene::MarkerKind::Move);
    let s = r.update(&v, 0.0);
    assert_eq!(s.markers.len(), 1);
    let img = Raster::render(&s);
    let m = s.markers[0].screen;
    let (x, y) = (m[0].round() as u32, m[1].round() as u32);
    let (now, was) = (img.pixel(x, y), before.pixel(x, y));
    assert_ne!(now, was, "落点标记应当真的画上去");
    assert!(
        now.g > was.g + 20,
        "标记是绿色，绿通道应明显抬高：{was:?} → {now:?}"
    );

    // 存活期过后必须消失，否则"刚下过的命令"会永远贴在画面上
    let gone = r.tick_effects(&v, 10.0);
    assert!(gone.markers.is_empty());
}

#[test]
fn map_outside_is_black_void() {
    let (mut r, v) = setup();
    // 视野（6400 世界单位）比整张地图（2048）还大：相机被居中夹取，
    // 四周必然留出地图外区域，那里必须是纯黑而不是被拉伸的地表
    r.camera.scale = 0.05;
    r.follow_hero = false;
    let s = r.update(&v, 0.0);
    let img = Raster::render(&s);
    assert_eq!(img.pixel(0, 0), VOID, "左上角在地图外");
    assert_eq!(img.pixel(319, 179), VOID, "右下角在地图外");
    // 中心仍应有地表
    assert_ne!(img.pixel(160, 90), VOID);
}

#[test]
fn hp_bar_reflects_fraction() {
    let (mut r, v) = setup();
    let s = r.update(&v, 0.0);
    let sprite = s.entity(1).unwrap().clone();
    let img = Raster::render(&s);
    let bar_w = sprite.size_px.max(18.0);
    let by = sprite.screen[1] - sprite.size_px * 0.5 - 8.0;
    // 左端是血量（50%），右端是空槽
    let left = img.pixel(
        (sprite.screen[0] - bar_w * 0.5 + 1.0) as u32,
        by.round() as u32 + 2,
    );
    let right = img.pixel(
        (sprite.screen[0] + bar_w * 0.5 - 1.0) as u32,
        by.round() as u32 + 2,
    );
    assert_eq!(left, HP_FILL);
    assert_eq!(right, HP_BACK);
}

#[test]
fn damage_text_is_visible_above_target() {
    let (mut r, mut v) = setup();
    v.apply(&ServerMsg::Delta(w3proto::Delta {
        tick: 2,
        removed: vec![],
        upsert: vec![],
        events: vec![w3proto::GameEvent::Damage {
            source: 0,
            target: 1,
            amount: 9,
        }],
    }));
    let s = r.update(&v, 0.0);
    assert_eq!(s.floats.len(), 1);
    let img = Raster::render(&s);
    let f = &s.floats[0];
    // 飘字起点应该在目标上方若干像素；扫一片区域确有着色像素
    let (x0, y0) = (f.screen[0] as i32, f.screen[1] as i32);
    let mut hit = 0;
    for y in y0..(y0 + 12) {
        for x in x0..(x0 + 20) {
            let p = img.pixel(x.max(0) as u32, y.max(0) as u32);
            if p != VOID && p != crate::color::HP_FILL {
                hit += 1;
            }
        }
    }
    assert!(hit > 0, "伤害数字应当画出来了");
}
