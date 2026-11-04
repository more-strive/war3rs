//! 单位碰撞层（3.7 v1）：档位化碰撞半径 + 重叠分离 + 移动占用检查。
//!
//! 原版机制（2026-11-03 社区调研，实证分级见 ROADMAP 3.7）：碰撞尺寸原值
//! 在 `UnitUI.slk`（collisionSize/ucol），寻路侧按**方形四档**量化——
//! 0-15.99/16-31.99/32-47.99/48+ → 边长 32/64/96/128，**16≡31 游戏内等价**
//! 是最铁实证；移动单位软上限 48；建筑无寻路碰撞（靠路径纹理阻挡）。
//! **分离/避让速度无任何公开数值**——[`SEP_TICK`] 为待校准假设档。
//! v2 起为**方形 AABB**（半边长 = 档位值，边长 32/64/96/128 对齐社区铁证）。
//! (16,16) 左下偏移在单位↔单位判定中双方等量而抵消（记档：对世界物/
//! 射程的偏移效应留 v3）；盟友让位差异化、转身速率留 v3。

use crate::{Entity, World};

/// 分离推挤的每 tick 上限（世界单位）。**假设档待校准**：社区无公开数值。
/// 8/tick = 160 u/s，低于多数步行速度（220+），重度堆叠约 1s 清开
pub(crate) const SEP_TICK: f32 = 8.0;

/// 碰撞尺寸原值 → 档位**半边长**（边长 = 值×2，社区方形四档铁证）。
/// 0-15.99→16、16-31.99→32、32-47.99→48、≥48→48（移动单位软上限）
pub(crate) fn tiered(collision: f32) -> f32 {
    if collision <= 0.0 {
        0.0
    } else if collision < 16.0 {
        16.0
    } else if collision < 32.0 {
        32.0
    } else {
        48.0
    }
}

/// 实体的有效碰撞半边长（定义缺省走内建表）
fn half_extent(e: &Entity) -> f32 {
    tiered(e.definition().collision)
}

/// 落点 (nx,ny) 是否撞上其他单位的碰撞圈。与移动者**当前已重叠**的他者
/// 豁免——堆叠里的单位必须能走出来（解叠归分离相位），否则永困。
/// 零碰撞单位（radius 0）谁也不挡
pub(crate) fn blocked(world: &World, mover: usize, nx: f32, ny: f32) -> bool {
    let m = &world.entities[mover];
    let rm = half_extent(m);
    if rm <= 0.0 {
        return false;
    }
    let (mx, my) = (m.x, m.y);
    for (i, o) in world.entities.iter().enumerate() {
        if i == mover || !o.is_alive() {
            continue;
        }
        let ro = half_extent(o);
        if ro <= 0.0 {
            continue;
        }
        let sum = rm + ro;
        let (ox, oy) = (o.x, o.y);
        // AABB（|dx|、|dy| 双轴判据——方形档位，v2）
        if (o.x - mx).abs() < sum && (o.y - my).abs() < sum {
            continue; // 已重叠：豁免，允许脱身
        }
        if (ox - nx).abs() < sum && (oy - ny).abs() < sum {
            return true;
        }
    }
    false
}

/// 直步被挡后的滑移探针：p = 行进方向的左垂直单位向量，依序试
/// 斜前左/斜前右（≈45°）、正左/正右（90°）——全代数无三角函数（§5.5），
/// 取首个地形可走且不占用的落点。全失败 → None（调用方原地等待）
pub(crate) fn slide_step(
    world: &World,
    mover: usize,
    dx: f32,
    dy: f32,
    d: f32,
    step_len: f32,
) -> Option<(f32, f32)> {
    let ex = world.entities[mover].x;
    let ey = world.entities[mover].y;
    let (ux, uy) = (dx / d, dy / d);
    let (px, py) = (-uy, ux);
    let diag = (2.0f32).sqrt();
    let probes = [
        ((ux + px) / diag, (uy + py) / diag),
        ((ux - px) / diag, (uy - py) / diag),
        (px, py),
        (-px, -py),
    ];
    for (qx, qy) in probes {
        let (nx, ny) = (ex + qx * step_len, ey + qy * step_len);
        if world.arena.walkable_at(nx, ny) && !blocked(world, mover, nx, ny) {
            return Some((nx, ny));
        }
    }
    None
}

/// 重叠分离：id 序单遍两两解叠，沿连线各推 `overlap/2`（上限 [`SEP_TICK`]）。
/// 推挤落点必须地形可走（不能推进墙）——不可走的一侧不推，另一侧照常
/// （总分离量可能减半，方向仍正确）。同点退化按 id 序的确定方向拆开。
/// 相位：移动拍之后、战斗拍之前（出手判定消费分离后的位置）
pub(crate) fn resolve(world: &mut World) {
    let n = world.entities.len();
    for i in 0..n {
        if !world.entities[i].is_alive() || half_extent(&world.entities[i]) <= 0.0 {
            continue;
        }
        for j in (i + 1)..n {
            if !world.entities[j].is_alive() || half_extent(&world.entities[j]) <= 0.0 {
                continue;
            }
            let ri = half_extent(&world.entities[i]);
            let rj = half_extent(&world.entities[j]);
            let sum = ri + rj;
            let (xi, yi) = (world.entities[i].x, world.entities[i].y);
            let (xj, yj) = (world.entities[j].x, world.entities[j].y);
            let (dx, dy) = (xj - xi, yj - yi);
            let (ax, ay) = (dx.abs(), dy.abs());
            if ax >= sum || ay >= sum {
                continue; // AABB 不重叠（双轴判据）
            }
            // 盟友让位差异（v3，假设档记源码——社区无公开数值）：同队
            // 对**每 tick 解叠两遍**（「友军更易让位」的确定性编码：并排
            // 行走时友方重叠收敛快一倍）。单遍位移仍 ≤ SEP_TICK——若改用
            // 位移放大系数，窄走廊里落点越墙会令双方永困（测试抓出）
            let passes = if world.entities[i].team == world.entities[j].team {
                2
            } else {
                1
            };
            for _ in 0..passes {
                let (xi, yi) = (world.entities[i].x, world.entities[i].y);
                let (xj, yj) = (world.entities[j].x, world.entities[j].y);
                let (dx, dy) = (xj - xi, yj - yi);
                let (ax, ay) = (dx.abs(), dy.abs());
                if ax >= sum || ay >= sum {
                    break; // 上一遍已清开
                }
                let (ux, uy, pen) = if ax == 0.0 && ay == 0.0 {
                    (-1.0, 0.0, sum)
                } else if ax >= ay {
                    (dx.signum(), 0.0, sum - ax)
                } else {
                    (0.0, dy.signum(), sum - ay)
                };
                let push = (pen / 2.0).min(SEP_TICK);
                let (nx_i, ny_i) = (xi - ux * push, yi - uy * push);
                let (nx_j, ny_j) = (xj + ux * push, yj + uy * push);
                if world.arena.walkable_at(nx_i, ny_i) {
                    world.entities[i].x = nx_i;
                    world.entities[i].y = ny_i;
                }
                if world.arena.walkable_at(nx_j, ny_j) {
                    world.entities[j].x = nx_j;
                    world.entities[j].y = ny_j;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
