//! 软件光栅化：把 [`Scene`] 画进一块 RGBA 缓冲区。
//!
//! 这条路径的用途不是替代 GPU，而是**让渲染逻辑可被机器检查**：
//! CI 里没有窗口、没有显示服务器，但可以出 PNG 并断言像素。
//! 与 Bevy 路径共享同一个 `Scene`，所以这里的几何错了，窗口里也一样错。
//!
//! 只做必需品：底图、实体块、描边、血条、点阵飘字。
//! 没有抗锯齿、没有混合模式、没有粒子——那些属于表现层打磨，
//! 而当前要证明的是"客户端只画它该看见的东西"。

use crate::color::{Rgba, ATTACK_MARK, HP_BACK, HP_FILL, MOVE_MARK, SELECT_RING, VOID};
use crate::scene::{MarkerKind, Scene, Shape};

/// 一块 CPU 侧位图（行主序 RGBA，可直接写 PNG 或上传 GPU）
#[derive(Debug, Clone, PartialEq)]
pub struct Raster {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Raster {
    pub fn new(width: u32, height: u32, fill: Rgba) -> Self {
        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        for _ in 0..(width * height) {
            rgba.extend_from_slice(&fill.to_array());
        }
        Self {
            width,
            height,
            rgba,
        }
    }

    pub fn pixel(&self, x: u32, y: u32) -> Rgba {
        let i = ((y as usize * self.width as usize) + x as usize) * 4;
        Rgba::rgba(
            self.rgba[i],
            self.rgba[i + 1],
            self.rgba[i + 2],
            self.rgba[i + 3],
        )
    }

    fn put(&mut self, x: i32, y: i32, c: Rgba) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let i = ((y as usize * self.width as usize) + x as usize) * 4;
        self.rgba[i] = c.r;
        self.rgba[i + 1] = c.g;
        self.rgba[i + 2] = c.b;
        self.rgba[i + 3] = c.a;
    }

    /// 半透明混合（alpha = 0 全透，255 全盖）
    fn blend(&mut self, x: i32, y: i32, c: Rgba, alpha: f32) {
        if alpha <= 0.0 {
            return;
        }
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let a = alpha.clamp(0.0, 1.0);
        let i = ((y as usize * self.width as usize) + x as usize) * 4;
        let dst = Rgba::rgba(
            self.rgba[i],
            self.rgba[i + 1],
            self.rgba[i + 2],
            self.rgba[i + 3],
        );
        let out = Rgba::lerp(dst, c, a);
        self.rgba[i..i + 4].copy_from_slice(&out.to_array());
    }

    fn fill_rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: Rgba, alpha: f32) {
        let (lx, hx) = (x0.min(x1).round() as i32, x0.max(x1).round() as i32);
        let (ly, hy) = (y0.min(y1).round() as i32, y0.max(y1).round() as i32);
        for y in ly..=hy {
            for x in lx..=hx {
                if alpha >= 1.0 {
                    self.put(x, y, c);
                } else {
                    self.blend(x, y, c, alpha);
                }
            }
        }
    }

    fn stroke_rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: Rgba, width: i32) {
        let (lx, hx) = (x0.min(x1).round() as i32, x0.max(x1).round() as i32);
        let (ly, hy) = (y0.min(y1).round() as i32, y0.max(y1).round() as i32);
        for w in 0..width {
            for x in (lx - w)..=(hx + w) {
                self.put(x, ly - w, c);
                self.put(x, hy + w, c);
            }
            for y in (ly - w)..=(hy + w) {
                self.put(lx - w, y, c);
                self.put(hx + w, y, c);
            }
        }
    }

    /// 实心圆。用半径平方判定，不调三角函数——
    /// 视觉上没有区别，但少一处能在确定性检查里惹麻烦的调用。
    fn fill_circle(&mut self, cx: f32, cy: f32, r: f32, c: Rgba, alpha: f32) {
        let (cx, cy) = (cx.round() as i32, cy.round() as i32);
        let ri = r.round() as i32;
        let r2 = (r * r).max(0.0);
        for y in (cy - ri)..=(cy + ri) {
            for x in (cx - ri)..=(cx + ri) {
                let dx = (x - cx) as f32;
                let dy = (y - cy) as f32;
                if dx * dx + dy * dy <= r2 {
                    if alpha >= 1.0 {
                        self.put(x, y, c);
                    } else {
                        self.blend(x, y, c, alpha);
                    }
                }
            }
        }
    }

    fn stroke_circle(&mut self, cx: f32, cy: f32, r: f32, c: Rgba, width: i32) {
        let (cxr, cyr) = (cx.round() as i32, cy.round() as i32);
        let ri = r.round() as i32 + width;
        let inner = (r - width as f32).max(0.0);
        let (r2, in2) = (r * r, inner * inner);
        for y in (cyr - ri)..=(cyr + ri) {
            for x in (cxr - ri)..=(cxr + ri) {
                let dx = (x - cxr) as f32;
                let dy = (y - cyr) as f32;
                let d2 = dx * dx + dy * dy;
                if d2 <= r2 && d2 >= in2 {
                    self.put(x, y, c);
                }
            }
        }
    }

    /// 最近邻采样把一张贴图铺到屏幕方块上（单位美术）。
    ///
    /// 不做双线性：图标本身 64px，画到几十像素的 sprite 上，
    /// 最近邻保住图标的"形"，双线性只会糊成一团；也不做旋转——
    /// 俯视图 billboard 没有朝向
    fn blit(&mut self, tex: &w3formats::blp::Texture, cx: f32, cy: f32, side: f32, alpha: f32) {
        let n = side.round().max(1.0) as i32;
        let (x0, y0) = (
            (cx - side * 0.5).round() as i32,
            (cy - side * 0.5).round() as i32,
        );
        let (tw, th) = (tex.width.max(1) as i32, tex.height.max(1) as i32);
        for dy in 0..n {
            let v = ((dy as f32 + 0.5) / n as f32 * th as f32) as i32;
            for dx in 0..n {
                let u = ((dx as f32 + 0.5) / n as f32 * tw as f32) as i32;
                let i = ((v.clamp(0, th - 1) * tw + u.clamp(0, tw - 1)) * 4) as usize;
                let c = Rgba::rgba(
                    tex.rgba[i],
                    tex.rgba[i + 1],
                    tex.rgba[i + 2],
                    tex.rgba[i + 3],
                );
                self.blend(x0 + dx, y0 + dy, c, alpha * c.a as f32 / 255.0);
            }
        }
    }

    fn draw_text(&mut self, x: f32, y: f32, text: &str, c: Rgba, alpha: f32) {
        const SCALE: i32 = 2;
        const ADVANCE: i32 = 4 * SCALE; // 3 列字模 + 1 列间距
        let mut cx = x.round() as i32;
        let cy = y.round() as i32;
        for ch in text.chars() {
            let Some(glyph) = glyph_of(ch) else {
                cx += ADVANCE;
                continue;
            };
            for (row, bits) in glyph.iter().enumerate() {
                for col in 0..3 {
                    if bits & (0b100 >> col) == 0 {
                        continue;
                    }
                    for dy in 0..SCALE {
                        for dx in 0..SCALE {
                            self.blend(
                                cx + col * SCALE + dx,
                                cy + row as i32 * SCALE + dy,
                                c,
                                alpha,
                            );
                        }
                    }
                }
            }
            cx += ADVANCE;
        }
    }

    /// 按场景绘制一帧
    pub fn render(scene: &Scene) -> Self {
        let (w, h) = (
            scene.viewport[0].max(1.0) as u32,
            scene.viewport[1].max(1.0) as u32,
        );
        let mut r = Self::new(w, h, VOID);
        r.draw_terrain(scene);

        // 实体按 y 从北到南（屏幕从后到前）绘制，重叠时南边的压住北边的
        let mut order: Vec<&crate::scene::Sprite> = scene.entities.iter().collect();
        order.sort_by(|a, b| {
            b.world[1]
                .partial_cmp(&a.world[1])
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.id.cmp(&b.id))
        });
        for s in &order {
            let half = s.size_px * 0.5;
            let (cx, cy) = (s.screen[0], s.screen[1]);
            // 选中：脚下一块半透明圆盘，压在实体**下面**。
            // 用填充而不是描边环，是因为窗口侧只有 sprite（没有线条管线），
            // 两边要画成同一个东西才能拿截图做逐像素验收。
            if scene.selection == Some(s.id) {
                r.fill_circle(cx, cy + half * 0.30, half * 1.25, SELECT_RING, 0.30);
            }
            // 单位美术：有贴图画贴图，色块退成阵营底衬（外扩 2 px 的一圈）。
            // 底衬继续用 s.fill——残影压灰、受击闪白这些语义在底衬上照常成立
            if let Some(tex) = s.art.and_then(|i| scene.arts.get(i as usize)) {
                match s.shape {
                    Shape::Square => r.fill_rect(
                        cx - half - 2.0,
                        cy - half - 2.0,
                        cx + half + 2.0,
                        cy + half + 2.0,
                        s.fill,
                        1.0,
                    ),
                    Shape::Circle => r.fill_circle(cx, cy, half + 2.0, s.fill, 1.0),
                }
                if let Some(oc) = s.outline {
                    match s.shape {
                        Shape::Square => r.stroke_rect(
                            cx - half - 2.0,
                            cy - half - 2.0,
                            cx + half + 2.0,
                            cy + half + 2.0,
                            oc,
                            2,
                        ),
                        Shape::Circle => r.stroke_circle(cx, cy, half + 2.0, oc, 2),
                    }
                }
                // 残影半透：它在雾里"不在场"，画成记忆的浓度
                r.blit(tex, cx, cy, s.size_px, if s.ghost { 0.55 } else { 1.0 });
            } else {
                match s.shape {
                    Shape::Square => {
                        r.fill_rect(cx - half, cy - half, cx + half, cy + half, s.fill, 1.0);
                        if let Some(oc) = s.outline {
                            r.stroke_rect(cx - half, cy - half, cx + half, cy + half, oc, 2);
                        }
                    }
                    Shape::Circle => {
                        r.fill_circle(cx, cy, half, s.fill, 1.0);
                        if let Some(oc) = s.outline {
                            r.stroke_circle(cx, cy, half, oc, 2);
                        }
                    }
                }
            }

            if !s.show_hp_bar {
                continue;
            }
            // 血条：实体正上方。宽度跟随实体尺寸，太小的实体兜个底，
            // 否则 8 px 的血条看不出比例
            let bar_w = s.size_px.clamp(16.0, 96.0);
            let bar_h = 4.0;
            let by = cy - half - bar_h - 4.0;
            r.fill_rect(
                cx - bar_w * 0.5,
                by,
                cx + bar_w * 0.5,
                by + bar_h,
                HP_BACK,
                1.0,
            );
            r.fill_rect(
                cx - bar_w * 0.5,
                by,
                cx - bar_w * 0.5 + bar_w * s.hp_frac,
                by + bar_h,
                HP_FILL,
                1.0,
            );
        }

        // 命令落点：环从小涨大并淡出。静态圈会被读成"那儿有个东西"，
        // 涟漪才读得出"刚刚发生过一个动作"
        for m in &scene.markers {
            let c = match m.kind {
                MarkerKind::Move => MOVE_MARK,
                MarkerKind::Attack => ATTACK_MARK,
            };
            let t = m.progress.clamp(0.0, 1.0);
            r.fill_circle(
                m.screen[0],
                m.screen[1],
                7.0 + 11.0 * t,
                c,
                0.75 * (1.0 - t),
            );
        }

        for f in &scene.floats {
            // 后半程淡出
            let alpha = (1.0 - f.progress).clamp(0.0, 1.0);
            r.draw_text(f.screen[0], f.screen[1], &f.text, f.color, alpha);
        }
        r
    }

    fn draw_terrain(&mut self, scene: &Scene) {
        let t = &scene.terrain;
        if t.width == 0 || t.height == 0 {
            return;
        }
        // 正交相机下世界坐标与屏幕线性相关：先按列/行把世界坐标算好，
        // 内层循环就只剩 UV 换算，省掉每像素两次除法
        let mut col_x = Vec::with_capacity(self.width as usize);
        for px in 0..self.width {
            col_x.push(
                scene
                    .camera
                    .screen_to_world([px as f32 + 0.5, 0.0], scene.viewport)[0],
            );
        }
        let mut row_y = Vec::with_capacity(self.height as usize);
        for py in 0..self.height {
            row_y.push(
                scene
                    .camera
                    .screen_to_world([0.0, py as f32 + 0.5], scene.viewport)[1],
            );
        }

        for py in 0..self.height {
            let wy = row_y[py as usize];
            // 底图行 0 在北；world_to_uv 已经做过这次翻转，别在这里再翻一次
            let ty =
                (t.world_to_uv([t.bounds.min[0], wy])[1] * (t.height - 1) as f32).round() as u32;
            let ty = ty.min(t.height - 1);
            for px in 0..self.width {
                let wx = col_x[px as usize];
                if wx < t.bounds.min[0] || wx > t.bounds.max[0] {
                    continue; // 地图外留黑
                }
                let tx = (t.world_to_uv([wx, wy])[0] * (t.width - 1) as f32).round() as u32;
                let c = t.pixel(tx.min(t.width - 1), ty);
                self.put(px as i32, py as i32, c);
            }
        }
    }
}

/// 3×5 点阵字模（每行用低 3 位表示左→右）。
/// 只覆盖伤害飘字真正用到的字符：数字、减号、阵亡标记。
fn glyph_of(c: char) -> Option<[u8; 5]> {
    Some(match c {
        '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        '3' => [0b111, 0b001, 0b111, 0b001, 0b111],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '5' => [0b111, 0b100, 0b111, 0b001, 0b111],
        '6' => [0b111, 0b100, 0b111, 0b101, 0b111],
        '7' => [0b111, 0b001, 0b001, 0b001, 0b001],
        '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        '9' => [0b111, 0b101, 0b111, 0b001, 0b111],
        '-' => [0b000, 0b000, 0b111, 0b000, 0b000],
        // 阵亡用十字符号（点阵里画成实心十字）
        '✝' | '+' => [0b010, 0b010, 0b111, 0b010, 0b010],
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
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
                ghost: false,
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
        r.select(Some(1));
        let s = r.update(&v, 0.0);
        let sprite = s.entity(1).unwrap().clone();
        assert_eq!(s.selection, Some(1));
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

    #[test]
    fn glyphs_cover_all_digits_and_signs() {
        for c in "0123456789-✝".chars() {
            assert!(glyph_of(c).is_some(), "缺字模: {c}");
        }
        assert!(glyph_of('x').is_none());
    }
}
