//! 场景合成：`Scene` → 像素的绘制序——地形底图 → 按 y 序实体（选中盘/
//! 贴图与底衬/血条）→ 命令涟漪 → 飘字。逐像素验收以这里的顺序为准
//! （窗口侧画成同一个东西，截图才能对得上）。

use super::Raster;
use crate::color::{ATTACK_MARK, GROUND_ITEM, HP_BACK, HP_FILL, MOVE_MARK, SELECT_RING, VOID};
use crate::scene::{MarkerKind, Scene, Shape};

impl Raster {
    /// 按场景绘制一帧
    pub fn render(scene: &Scene) -> Self {
        let (w, h) = (
            scene.viewport[0].max(1.0) as u32,
            scene.viewport[1].max(1.0) as u32,
        );
        let mut r = Self::new(w, h, VOID);
        r.draw_terrain(scene);

        // 实体按 y 从北到南（屏幕从后到前）绘制，重叠时南边的压住北边的
        // 地面物品（G4 交互腿）：金色小方块压单位层之下（先画——后画者
        // 覆盖前者；v1 无真图标，4CC→BLP 归美术链余量）
        for g in &scene.ground_items {
            r.fill_rect(
                g.screen[0] - 4.0,
                g.screen[1] - 4.0,
                g.screen[0] + 4.0,
                g.screen[1] + 4.0,
                GROUND_ITEM,
                1.0,
            );
        }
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
            if scene.selection.contains(&s.id) {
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
                // 幻象半透明（切片④）：ghost 优先（冻结观感），幻象 0.60
                r.blit(
                    tex,
                    cx,
                    cy,
                    s.size_px,
                    if s.ghost {
                        0.55
                    } else if s.illusion {
                        0.60
                    } else {
                        1.0
                    },
                );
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
