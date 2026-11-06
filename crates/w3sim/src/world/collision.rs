//! 单位碰撞层（3.7 v1）：档位化碰撞半径 + 重叠分离 + 移动占用检查。
//!
//! 原版机制（2026-11-03 社区调研，实证分级见 ROADMAP 3.7）：碰撞尺寸原值
//! 在 `UnitUI.slk`（collisionSize/ucol），寻路侧按**方形四档**量化——
//! 0-15.99/16-31.99/32-47.99/48+ → 边长 32/64/96/128，**16≡31 游戏内等价**
//! 是最铁实证；移动单位软上限 48；建筑无寻路碰撞（靠路径纹理阻挡）。
//! **分离/避让速度无任何公开数值**——[`SEP_TICK`] 为待校准假设档。
//! v2 起为**方形 AABB**（半边长 = 档位值，边长 32/64/96/128 对齐社区铁证）。
//! (16,16) 左下偏移在单位↔单位判定中双方等量而抵消（记档：对世界物/
//! 射程的偏移效应、转身速率留 v4+）。
//! v4 增**推挤让路**（[`push_through`]，原版 unit pushing——挡路的静止
//! 盟友被推开让路、移动者保持行进；泉水堵死 realpush 链级事实一的解方）。

use crate::{Entity, World};

/// 分离推挤的每 tick 上限（世界单位）。**假设档待校准**：社区无公开数值。
/// 8/tick = 160 u/s，低于多数步行速度（220+），重度堆叠约 1s 清开
pub(crate) const SEP_TICK: f32 = 8.0;

/// 推挤让路的每 tick 上限（世界单位）。**假设档待校准**：社区无公开
/// 数值，取与 [`SEP_TICK`] 同源——让路是单侧推（无对半），8/tick 令
/// 密集围堵在数拍内逐个清开
pub(crate) const PUSH_TICK: f32 = 8.0;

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

/// 推挤让路（3.7 v4，原版 unit pushing）：直步落点被挡时，把挡路的
/// **静止盟友**推开让路、移动者保持行进。调用点在滑移探针**之前**
/// （推得开就推，推不动才绕）——纯侧移滑移只会沿撞区边缘来回蹭
/// （90° 探针恒有落点、却永不前移），先推挤才解得开「围而不叠」的
/// 死锁三态（泉水堵死/窄走廊——80 刀对称解叠只处理「已重叠」，对
/// 围而不叠的包围圈零触发）。
/// 语义边界：
/// - 只推**同队**且无 windup/cast 的单位（敌方照旧阻挡+绕行；出手/
///   施法中者位置不动，不打断动作）；有无 goal/attack 不拦——友军让
///   路与自身行进不矛盾（被推离射程者下一拍自会追回）
/// - 推移三候选（定序确定）：行进向左垂/右垂（开阔侧移让路）→ 沿
///   行进向前（窄走廊推着走——垂直出界在走廊里被墙封死，前推是唯一
///   出路）；候选落点须地形可走且不撞第三方（复用 [`blocked`]，不递
///   归——链式堆叠多拍清开，限速语义）
/// - 每挡路者每 tick ≤ [`PUSH_TICK`]，推移量 = 沿候选向离开撞区的
///   最小代数距离（[`exit_t`]，全代数无三角函数）
/// - 副作用保留：推不开的挡路者可能已被部分推移（下拍续推有益）；
///   返回值只表示撞区是否已清空（调用方据此直步，否则原地等待）
pub(crate) fn push_through(
    world: &mut World,
    mover: usize,
    nx: f32,
    ny: f32,
    ux: f32,
    uy: f32,
) -> bool {
    let rm = half_extent(&world.entities[mover]);
    if rm <= 0.0 {
        return false; // 零碰撞不挡路，走不到这（保险）
    }
    let team = world.entities[mover].team;
    let (px, py) = (-uy, ux); // 行进向的左垂直
    for b in placed(world, mover, nx, ny, mover, true) {
        let (pushable, sum, ox, oy) = {
            let o = &world.entities[b];
            (
                o.team == team && o.windup.is_none() && o.cast.is_none(),
                rm + half_extent(o),
                o.x,
                o.y,
            )
        };
        if !pushable {
            continue;
        }
        // 三候选定序：**前向优先**（推着走——窄走廊里垂直出界被墙封
        // 死，前推是唯一出路；开阔地前推 2-3 拍即放行，也快于垂直侧移
        // 的整撞区翻越），左垂/右垂作后备（多挡路者错位时侧移让位）；
        // 首个 shove 成功（可走 + 链式清开第三方）的候选生效
        for (vx, vy) in [(ux, uy), (px, py), (-px, -py)] {
            let t = exit_t(ox, oy, nx, ny, vx, vy, sum).min(PUSH_TICK);
            if t <= 0.0 {
                continue; // 该向无正向出口（已在外/反向）
            }
            let (lx, ly) = (ox + vx * t, oy + vy * t);
            if shove(world, b, team, (vx, vy), (lx, ly), SHOVE_DEPTH) {
                break; // 本挡路者已让位（限速内的最大推移），处理下一个
            }
        }
    }
    !blocked(world, mover, nx, ny)
}

/// (nx,ny) 撞区内的占位单位。`overlap_exempt`：豁免与 e 当前已重叠
/// 者（mover 脱身语义——堆叠里的单位必须能走出来，判据与 [`blocked`]
/// 全同，解叠归 [`resolve`]）；被推者的**落点**检查必须关掉豁免——
/// 推移不得制造/加深重叠（b1/b2 本就重叠时把 b1 推向 b2 是加深，
/// 链式场景会退化成推叠）。id 序确定
fn placed(
    world: &World,
    e: usize,
    nx: f32,
    ny: f32,
    skip: usize,
    overlap_exempt: bool,
) -> Vec<usize> {
    let re = half_extent(&world.entities[e]);
    let (ex, ey) = (world.entities[e].x, world.entities[e].y);
    world
        .entities
        .iter()
        .enumerate()
        .filter(|&(i, o)| {
            if i == e || i == skip || !o.is_alive() {
                return false;
            }
            let ro = half_extent(o);
            if ro <= 0.0 {
                return false;
            }
            let sum = re + ro;
            if overlap_exempt && (o.x - ex).abs() < sum && (o.y - ey).abs() < sum {
                return false; // 已重叠豁免（mover 脱身语义）
            }
            (o.x - nx).abs() < sum && (o.y - ny).abs() < sum
        })
        .map(|(i, _)| i)
        .collect()
}

/// 链式推移深度限界：泉水围堵实证 4 个 AFK 队友（realpush 链级事实一）
/// + 深一层 mover；超界的长链如实失败（限速多拍清，不递归爆炸）
const SHOVE_DEPTH: u8 = 5;

/// 沿方向 `dir` 把 b 推到落点 `to`：落点须地形可走；撞区内第三方若也
/// 是可推的静止盟友则**先推第三方**（链式推着走——一列堵路单位被依次
/// 推开，原版 unit pushing 链式语义；推移量同按 [`exit_t`] 限
/// [`PUSH_TICK`]）。第三方推不动（敌方/动作中/深度超界/墙角）则整体
/// 失败。已推部分保留（限速中间态，下拍续推）。可推判据与
/// [`push_through`] 同源：同队（team = mover 的队）+ 无 windup/cast
fn shove(
    world: &mut World,
    b: usize,
    team: u8,
    dir: (f32, f32),
    to: (f32, f32),
    depth: u8,
) -> bool {
    let ((vx, vy), (lx, ly)) = (dir, to);
    if !world.arena.walkable_at(lx, ly) {
        return false;
    }
    let rb = half_extent(&world.entities[b]);
    let mut ok = true;
    for d in placed(world, b, lx, ly, usize::MAX, false) {
        let (pushable, rd, dx0, dy0) = {
            let o = &world.entities[d];
            (
                o.team == team && o.windup.is_none() && o.cast.is_none(),
                half_extent(o),
                o.x,
                o.y,
            )
        };
        if depth == 0 || !pushable {
            ok = false;
            break;
        }
        let t = exit_t(dx0, dy0, lx, ly, vx, vy, rb + rd).min(PUSH_TICK);
        if t <= 0.0
            || !shove(
                world,
                d,
                team,
                (vx, vy),
                (dx0 + vx * t, dy0 + vy * t),
                depth - 1,
            )
        {
            ok = false;
            break;
        }
    }
    if ok {
        world.entities[b].x = lx;
        world.entities[b].y = ly;
    }
    ok
}

/// 沿单位向量 (vx,vy) 从 (ox,oy) 离开以 (nx,ny) 为心、半边 sum 的 AABB
/// 撞区的最小代数距离（双轴判据与 [`blocked`] 同构：一轴出界即出区，
/// 故取两轴出口时刻的 min）。轴向分量为 0 时该轴无出口（INF）；出口在
/// 反向（负时刻）截为 0——调用方按 `t<=0` 跳过该候选。（单位向量保证
/// 至少一轴分量非零，min 不会是 INF）
fn exit_t(ox: f32, oy: f32, nx: f32, ny: f32, vx: f32, vy: f32, sum: f32) -> f32 {
    let tx = if vx > 0.0 {
        (nx + sum - ox) / vx
    } else if vx < 0.0 {
        (nx - sum - ox) / vx
    } else {
        f32::INFINITY
    };
    let ty = if vy > 0.0 {
        (ny + sum - oy) / vy
    } else if vy < 0.0 {
        (ny - sum - oy) / vy
    } else {
        f32::INFINITY
    };
    tx.min(ty).max(0.0)
}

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
