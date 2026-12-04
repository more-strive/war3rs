// ===== 步进合成（FUN_6f11ff20 全式） =====

use super::*;

/// 步进输出三槽（p4=comp+0x38 OUT_A 两输出式、p5=comp+0x50 OUT_B 速度向量、
/// p6=OUT_C）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StepOutputs {
    /// OUT_A（comp+0x38/+0x3c）：{t·speed·inv, dz·inv−t·speed}。
    pub out_a: [f32; 2],
    /// OUT_B（comp+0x50/+0x54）：速度向量 {dx·inv, dy·inv}。
    pub out_b: [f32; 2],
    /// OUT_C：dist/speed。
    pub out_c: f32,
    /// 零臂（门 1 `zero_cell ≥ speed` 或门 2 `speed²·D6a48 > dist2`）。
    pub zero_arm: bool,
}

/// 步进合成（FUN_6f11ff20；asm 栈槽复用面已按语义展开）。
///
/// 序：`dist2=dx²+dy²`→门 1→门 2→`dist=√dist2`→`OUT_C=dist/speed`→
/// `inv=rcp(OUT_C)`→`OUT_B={dx·inv,dy·inv}`→`t=D6a4c·p5`→
/// `OUT_A={t·speed·inv, dz·inv−t·speed}`。零臂=三槽全写零元运行期值。
/// NaN 门语义=COMISS 正向式（门 1 `zero_cell ≥ speed`、门 2 `g2 > dist2`，
/// NaN 均不入零臂照算）。
pub fn step_compose(delta: [f32; 3], speed: f32, p5: f32, cells: &MotionCells) -> StepOutputs {
    let dist2 = soft_add(soft_mul(delta[0], delta[0]), soft_mul(delta[1], delta[1]));
    let zero_arm_out = StepOutputs {
        out_a: [cells.zero_cell; 2],
        out_b: [cells.zero_cell; 2],
        out_c: cells.zero_cell,
        zero_arm: true,
    };
    if cells.zero_cell >= speed {
        return zero_arm_out;
    }
    let g2 = soft_mul(soft_mul(speed, speed), cells.step_gate);
    if g2 > dist2 {
        return zero_arm_out;
    }
    let dist = soft_sqrt(dist2);
    let out_c = soft_div(dist, speed);
    let inv = soft_rcp(out_c);
    let out_b = [soft_mul(delta[0], inv), soft_mul(delta[1], inv)];
    let t = soft_mul(cells.tail_window, p5);
    let t_speed = soft_mul(t, speed);
    StepOutputs {
        out_a: [
            soft_mul(t_speed, inv),
            soft_sub(soft_mul(delta[2], inv), t_speed),
        ],
        out_b,
        out_c,
        zero_arm: false,
    }
}

/// 夹取（FUN_6f11fba0 0x6f11fca1..0x6f11fcc3）：`t=min(min(OUT_C,
/// [queue+0x48]−D81d8), *p4)`（cap=软减；CMOVA/JBE 正向式=两段 `t>x 则取
/// x`，NaN 不夹取第一段/夹取第二段照 asm）。
pub fn clamp_step(out_c: f32, queue_next_due: f32, cells: &MotionCells, p4: f32) -> f32 {
    let cap = soft_sub(queue_next_due, cells.cap_subtrahend);
    let mut t = out_c;
    if t > cap {
        t = cap;
    }
    if t > p4 {
        t = p4;
    }
    t
}
