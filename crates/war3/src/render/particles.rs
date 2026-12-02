//! 粒子发射器 1（PREM）求值域——E-0235 增补 aq..au 消费刀（w38）。
//!
//! 证据源（体级直读，详 `docs/evidence/e0235.md` 增补·aq..au 与
//! `evidence/summaries/e0235-particle-light-eval.txt`）：
//!
//! - 更新核 `FUN_6f19c520`（唯一 caller=kind 分派 db20 case6）：GetTickCount
//!   帧差 dt（ms→s，负值钳 0）+生命界整环重置+尾端超龄回收（`age ≥
//!   lifetime − dt` 判死——年龄自**负出生偏移**起数）+发射率累积溢流
//!   （`acc += rate·dt`，≥1 逐整数发射，余数保留）+末粒（t=1 年龄 0 不
//!   推进 head）+步进环（重力抛物线 `Δz = g·2·age·dt + g·dt²` 施加于两
//!   发射点 z；`age += dt`；标量域 `age·speed_scale·speed + base` 写
//!   +0xc/+0x20 对、常量 +0x64/+0x6c 写 +0x10/+0x24 对）。
//! - 发射体 `FUN_6f19b430`：两发射点按锥域六公式插值（**x/y 轴对换细节
//!   照抄**——pos_b.x 走 y 轴域、pos_b.y 走 x 轴域；pos_a.x 的 E 侧=
//!   +0x64 域）；年龄写出生偏移；`param_3`=head 推进步数（末粒 0）。
//! - 锥端点构造 `FUN_6f19ae90`：`d = node_pos − target`；`dist = √Σd²`；
//!   四端点 `node_pos/target ∓ axis1·w_near / + axis1·w_far` 两对 +
//!   速度轴 `axis2/axis3 × dist`。
//! - 环推进 `FUN_6f19ad00`：`*p += n; if (cap ≤ *p) { *p −= cap; }`。
//! - 绘制门 `FUN_6f198c00`：逐发射器 0x28 步记录首 float 非零门；
//!   绘制体 `FUN_6f19bc20`（立即数组 API——GPU 接线归呈现刀）。
//!
//! **边界声明（未证不实现）**：发射器对象域（+0x64/+0x68/+0x74..+0xa0/
//! +0xf0/+0xf4/+0x144..+0x15c）到 PREM 文件域（floats4/floats2/KPE* 轨）的
//! 装载映射未证——本模块按**显式输入**承载（[`PremInputs`]），轨道采样由
//! 调用方经 [`crate::render::anima::sample_track`] 完成后传入；静态缺省值
//! 不在本模块猜设。PRE2（发射器 2）逐帧更新体未锚（aq..au 未决②）——
//! 不在本模块。

use crate::render::anima::Xform;

/// 环推进（FUN_6f19ad00 体级）：`*p += n`，越过容量单次回绕
/// （`cap ≤ *p → *p −= cap`；原版无循环回绕，调用点 n∈{0,1} 自洽）。
pub fn advance_cursor(p: &mut u32, n: u32, cap: u32) {
    *p += n;
    if cap <= *p {
        *p -= cap;
    }
}

/// 锥几何（FUN_6f19ae90 输出域；命名=机械域序）。
///
/// - `h_a`(+0xbc)/`e_a`(+0xc8)/`h_b`(+0xd4)/`e_b`(+0xe0)：四端点三元组
///   ——`h = node_pos ∓ axis1·w`、`e = target ∓ axis2_off·w`（近宽减、
///   远宽加）。
/// - `axis_v`(+0xa4)/`axis_w`(+0xb0)：速度轴 = `axis2/axis3 × dist`。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConeGeometry {
    pub h_a: [f32; 3],
    pub e_a: [f32; 3],
    pub h_b: [f32; 3],
    pub e_b: [f32; 3],
    pub axis_v: [f32; 3],
    pub axis_w: [f32; 3],
}

/// 锥端点构造（FUN_6f19ae90 体级转录）。
///
/// 输入：发射节点世界平移 `node_pos`、目标点 `target`（域 +0x144..+0x14c）、
/// 端点偏移轴 `axis1`（+0x74..+0x7c）与 `axis2_off`（+0x80..+0x88）、速度
/// 基轴 `axis2`（+0x8c..+0x94）/`axis3`（+0x98..+0xa0）、近/远半宽
/// `w_near`（+0x15c）/`w_far`（+0x158）。
pub fn cone_endpoints(
    node_pos: [f32; 3],
    target: [f32; 3],
    axis1: [f32; 3],
    axis2_off: [f32; 3],
    axis2: [f32; 3],
    axis3: [f32; 3],
    w_near: f32,
    w_far: f32,
) -> ConeGeometry {
    let d = [
        node_pos[0] - target[0],
        node_pos[1] - target[1],
        node_pos[2] - target[2],
    ];
    let sum = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
    let dist = (sum as f64).sqrt() as f32;
    let sub =
        |a: [f32; 3], b: [f32; 3], w: f32| [a[0] - b[0] * w, a[1] - b[1] * w, a[2] - b[2] * w];
    let add =
        |a: [f32; 3], b: [f32; 3], w: f32| [a[0] + b[0] * w, a[1] + b[1] * w, a[2] + b[2] * w];
    ConeGeometry {
        h_a: sub(node_pos, axis1, w_near),
        e_a: sub(target, axis2_off, w_near),
        h_b: add(node_pos, axis1, w_far),
        e_b: add(target, axis2_off, w_far),
        axis_v: [axis2[0] * dist, axis2[1] * dist, axis2[2] * dist],
        axis_w: [axis3[0] * dist, axis3[1] * dist, axis3[2] * dist],
    }
}

/// 单粒子记录（0x28 步 8 f32 的结构化承载；写方=b430/c520）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticleRecord {
    /// 发射点 A（域 +0/+4/+8；z 承接重力步进）。
    pub pos_a: [f32; 3],
    /// 标量域 u（+0xc；步进环写 `age·speed_scale·speed + base`）。
    pub u: f32,
    /// 常量域（+0x10；+0x64 域拷贝）。
    pub const_a: f32,
    /// 发射点 B（域 +0x14/+0x18/+0x1c）。
    pub pos_b: [f32; 3],
    /// 标量域 u 对（+0x20；与 u 同式）。
    pub u_b: f32,
    /// 常量域对（+0x24；+0x6c 域拷贝）。
    pub const_b: f32,
}

impl Default for ParticleRecord {
    fn default() -> Self {
        Self {
            pos_a: [0.0; 3],
            u: 0.0,
            const_a: 0.0,
            pos_b: [0.0; 3],
            u_b: 0.0,
            const_b: 0.0,
        }
    }
}

/// PREM 更新显式输入（文件域→对象域装载映射未证=调用方供值）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PremInputs {
    /// 发射率（+0xf0；KPEE 采样或静态——来源由调用方负责）。
    pub rate: f32,
    /// 粒子生命界（+0xf4；`≤ dt` 触发整环重置）。
    pub lifetime: f32,
    /// 重力（+0x160；抛物线步进系数）。
    pub gravity: f32,
    /// 速度（+0x50）与速度缩放（+0x54）。
    pub speed: f32,
    pub speed_scale: f32,
    /// 标量基（+0x68）。
    pub base: f32,
    /// +0x64 域（常量 A 源+pos_a.x 的 E 侧域）。
    pub domain64: f32,
    /// +0x6c 域（常量 B 源）。
    pub domain6c: f32,
    /// 发射门（+0x150 旗标 bit0∧bit1 与 +0x20 非零的合取）。
    pub emit_enabled: bool,
    /// 本帧锥几何（原版溢流支先重建 ae90——由调用方采样后传入）。
    pub cone: ConeGeometry,
}

/// 单帧更新报告（审计面）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PremUpdateReport {
    pub spawned: u32,
    pub died: u32,
    pub alive: u32,
    pub rate_acc: f32,
    pub reset: bool,
}

/// PREM 发射器环状态（c520 对象域的求值承载）。
#[derive(Debug, Clone, PartialEq)]
pub struct PremRing {
    pub head: u32,
    pub tail: u32,
    pub capacity: u32,
    pub rate_acc: f32,
    pub ages: Vec<f32>,
    pub particles: Vec<ParticleRecord>,
}

impl PremRing {
    pub fn new(capacity: u32) -> Self {
        Self {
            head: 0,
            tail: 0,
            capacity,
            rate_acc: 0.0,
            ages: vec![0.0; capacity as usize],
            particles: vec![ParticleRecord::default(); capacity as usize],
        }
    }

    fn alive_count(&self) -> u32 {
        (self.head + self.capacity - self.tail) % self.capacity
    }

    /// 发射单粒（FUN_6f19b430 体级转录）。
    ///
    /// `age0`=出生年龄（溢流支负偏移 `−(t·dt)`；末粒 0）；`t`=发射插值
    /// 参数（溢流支 `(k − acc_old)/(rate·dt)`；末粒 1.0）；`advance`=
    /// head 推进步数（原版 param_3：溢流粒 1、末粒 0）。
    ///
    /// 六插值公式域序（E/H/W/V 四域×三分量；**x/y 轴对换细节照抄**：
    /// pos_b.x 走 y 轴域、pos_b.y 走 x 轴域）：
    ///
    /// | 分量 | E | H | W | V |
    /// |---|---|---|---|---|
    /// | pos_a.x | +0x64 | +0xbc | +0xb0 | +0xa4 |
    /// | pos_a.y | +0xcc | +0xc0 | +0xb4 | +0xa8 |
    /// | pos_a.z | +0xd0 | +0xc4 | +0xb8 | +0xac |
    /// | pos_b.x | +0xe4 | +0xd8 | +0xb4 | +0xa8 |
    /// | pos_b.y | +0xe0 | +0xd4 | +0xb0 | +0xa4 |
    /// | pos_b.z | +0xe8 | +0xdc | +0xb8 | +0xac |
    ///
    /// 通式：`(E − W·(1−t))·t + (H + V·t)·(1−t)`。
    pub fn emit(&mut self, cone: &ConeGeometry, domain64: f32, age0: f32, t: f32, advance: u32) {
        let s = 1.0 - t;
        let v = cone.axis_v;
        let w = cone.axis_w;
        let mix = |e: f32, h: f32, w_ax: f32, v_ax: f32| (e - w_ax * s) * t + (h + v_ax * t) * s;
        let pos_a = [
            mix(domain64, cone.h_a[0], w[0], v[0]),
            mix(cone.e_a[1], cone.h_a[1], w[1], v[1]),
            mix(cone.e_a[2], cone.h_a[2], w[2], v[2]),
        ];
        let pos_b = [
            mix(cone.e_b[1], cone.h_b[1], w[1], v[1]),
            mix(cone.e_b[0], cone.h_b[0], w[0], v[0]),
            mix(cone.e_b[2], cone.h_b[2], w[2], v[2]),
        ];
        let h = self.head as usize;
        self.particles[h].pos_a = pos_a;
        self.particles[h].pos_b = pos_b;
        self.ages[h] = age0;
        if advance > 0 {
            advance_cursor(&mut self.head, advance, self.capacity);
        }
    }

    /// 单帧更新（FUN_6f19c520 体级转录；默认 `density_scale = 1.0f` 保持既有调用零漂移）。
    pub fn update(&mut self, inp: &PremInputs, dt_ms: i64) -> PremUpdateReport {
        self.update_with_density(inp, dt_ms, crate::prefs::PARTICLE_DENSITY_UNAPPLIED_INIT)
    }

    /// 带全局粒子密度系数 `0x6f199e10`（`PREM` 唯一读点 `0x6f1991d8`，E-0326 增补一 事实⑦）的单帧更新。
    pub fn update_with_density(
        &mut self,
        inp: &PremInputs,
        dt_ms: i64,
        density_scale: f32,
    ) -> PremUpdateReport {
        let mut rep = PremUpdateReport::default();
        let eff_scale = density_scale.clamp(0.0, 1.0);
        // dt=帧差/1000，负值钳 0（int→double 修正表域=负差支语料零样本，
        // 按 i64 直译承载）。
        let mut dt = (dt_ms as f64 / 1000.0) as f32;
        if dt < 0.0 {
            dt = 0.0;
        }
        // 生命界整环重置（lifetime ≤ dt：三游标/累积器归零、dt 置 0）。
        if inp.lifetime <= dt {
            self.head = 0;
            self.tail = 0;
            self.rate_acc = 0.0;
            dt = 0.0;
            rep.reset = true;
        }
        // 尾端回收：kill while age ≥ lifetime − dt。
        while self.tail != self.head && self.ages[self.tail as usize] >= inp.lifetime - dt {
            advance_cursor(&mut self.tail, 1, self.capacity);
            rep.died += 1;
        }
        // 发射门+率累积溢流+末粒（PREM 0x6f1991d8 按 0x6f199e10 密度缩放发射率）。
        if inp.emit_enabled {
            let acc_new = (inp.rate * eff_scale) * dt + self.rate_acc;
            if 1.0 <= acc_new {
                let step = acc_new - self.rate_acc;
                let n = (acc_new - 1.0).floor() as i64;
                for k in 1..=n + 1 {
                    let t = ((k as f32) - self.rate_acc) * (1.0 / step);
                    self.emit(&inp.cone, inp.domain64, -(t * dt), t, 1);
                    rep.spawned += 1;
                }
            }
            self.rate_acc = acc_new - acc_new.floor();
            // 末粒：t=1 年龄 0 不推进 head；随写 +0xc/+0x20=base、
            // +0x10=domain64、+0x24=domain6c（c520 尾段）。
            self.emit(&inp.cone, inp.domain64, 0.0, 1.0, 0);
            rep.spawned += 1;
            let h = self.head as usize;
            self.particles[h].u = inp.base;
            self.particles[h].u_b = inp.base;
            self.particles[h].const_a = inp.domain64;
            self.particles[h].const_b = inp.domain6c;
        }
        // 步进环（自 tail 至 head 前一员）。
        let mut i = self.tail;
        while i != self.head {
            let idx = i as usize;
            let age = self.ages[idx];
            let g = inp.gravity;
            let dz = g * 2.0 * age * dt + g * dt * dt;
            self.particles[idx].pos_a[2] += dz;
            self.particles[idx].pos_b[2] += dz;
            let age = age + dt;
            self.ages[idx] = age;
            let u = age * inp.speed_scale * inp.speed + inp.base;
            self.particles[idx].u = u;
            self.particles[idx].u_b = u;
            self.particles[idx].const_a = inp.domain64;
            self.particles[idx].const_b = inp.domain6c;
            advance_cursor(&mut i, 1, self.capacity);
        }
        rep.alive = self.alive_count();
        rep.rate_acc = self.rate_acc;
        rep
    }
}

/// 世界变换平移列（ae90 消费的「+0x24..+0x2c 域」=节点世界平移；列主序
/// [f32;16] 平移在 12/13/14 槽）。
pub fn xform_translation(m: &Xform) -> [f32; 3] {
    [m[12], m[13], m[14]]
}
